//! Port of `src/xmpp/client/valorant-xmpp.ts`'s `ValorantXmppClient`.
//!
//! TS's `EventEmitter`-based API (`on("ready", cb)`, etc.) is deliberately **not** ported as a
//! literal `EventEmitter` — Rust has no ambient dynamic-dispatch event-emitter primitive, and
//! idiomatic async Rust uses channels instead. [`ValorantXmppClient::events`] returns a
//! `tokio::sync::broadcast::Receiver<ValorantEvent>`; match on the exhaustive [`ValorantEvent`]
//! enum where TS code would have used `on("presence", ...)`/`on("message", ...)`/etc.
//!
//! Concurrency model: after the initial handshake, the TLS stream is split into a read half
//! (owned exclusively by a background task that loops `read_stanza()` and dispatches events) and
//! a write half (behind a `tokio::sync::Mutex`, used by the handful of public write methods —
//! writes are infrequent enough that lock contention is a non-issue). This avoids the deadlock
//! risk of a single shared lock guarding both a long-blocking read and periodic writes.

use crate::error::ValError;
use crate::xmpp::auth::{TokenStorage, ValorantAuth, ValorantAuthOptions};
use crate::xmpp::endpoints::XmppRegionObject;
use crate::xmpp::friends::{format_roster, Friend};
use crate::xmpp::parsers::{parse_jid, Jid};
use crate::xmpp::presence::{
    format_presence, KeystonePresenceBuilder, PresenceBuilder, PresenceOutput,
};
use crate::xmpp::transport::{XmppReader, XmppTransport, XmppWriter};
use crate::xmpp::xml_element::XmlElement;
use crate::xmpp::xml_objects;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{broadcast, Mutex, RwLock};

#[derive(Debug, Clone)]
pub struct ValorantXmppConfig {
    pub auto_reconnect: bool,
    pub max_reconnect_attempts: u32,
    pub reconnect_attempts_timeframe: Duration,
    pub update_presence_interval: Duration,
    pub auto_accept_incoming_requests: bool,
    /// Overrides region auto-detection from the PAS token affinity (mirrors `ValorantAuthConfig.region`).
    pub region_override: Option<XmppRegionObject>,
}

impl Default for ValorantXmppConfig {
    fn default() -> Self {
        Self {
            auto_reconnect: true,
            max_reconnect_attempts: 5,
            reconnect_attempts_timeframe: Duration::from_millis(15000),
            update_presence_interval: Duration::from_millis(120000),
            auto_accept_incoming_requests: false,
            region_override: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MessageOutput {
    pub body: String,
    pub from: Option<Jid>,
    pub to: Option<Jid>,
    pub id: Option<String>,
    pub kind: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MatchMessageOutput {
    pub body: String,
    /// Full bare MUC JID, e.g. `"matchId-blue@ares-coregame.jp1.pvp.net"`.
    pub room: String,
    /// Sender nick (PUUID) within the MUC.
    pub sender_nick: String,
    pub id: String,
}

#[derive(Debug, Clone)]
pub struct SendFriendRequestResponse {
    pub name: Option<String>,
    pub tagline: Option<String>,
    pub jid: Option<String>,
    pub subscription: Option<String>,
    pub puuid: Option<String>,
}

/// Every event [`ValorantXmppClient::events`] can deliver. Replaces TS's string-keyed
/// `on(event, cb)` API with an exhaustive enum.
#[derive(Debug, Clone)]
pub enum ValorantEvent {
    Ready,
    Roster(Vec<Friend>),
    Presence(PresenceOutput),
    Message(MessageOutput),
    MatchMessage(MatchMessageOutput),
    Iq(XmlElement),
    IncomingRequest(XmlElement),
    Error(String),
}

/// The logged-in account's JID and Riot ID, as learned during the login handshake (from the
/// `<iq><bind>` and `<iq><session>` responses). Port of TS's `account` getter.
#[derive(Debug, Clone, Default)]
pub struct AccountInfo {
    pub jid: Option<Jid>,
    pub name: Option<String>,
    pub tagline: Option<String>,
}

type AccountState = AccountInfo;

struct ClientShared {
    config: ValorantXmppConfig,
    events_tx: broadcast::Sender<ValorantEvent>,
    writer: Mutex<Option<XmppWriter>>,
    friends: RwLock<Vec<Friend>>,
    account: RwLock<AccountState>,
    token_storage: RwLock<TokenStorage>,
    presence_builder: Mutex<PresenceBuilder>,
    is_ready: AtomicBool,
    is_close_requested: AtomicBool,
}

impl ClientShared {
    async fn send_element(&self, el: &XmlElement) -> Result<(), ValError> {
        let mut guard = self.writer.lock().await;
        let transport = guard
            .as_mut()
            .ok_or_else(|| ValError::Xmpp("not connected".to_string()))?;
        transport.send_element(el).await
    }

    async fn nick(&self) -> String {
        if let Some(puuid) = self.token_storage.read().await.puuid.clone() {
            return puuid;
        }
        if let Some(local) = self
            .account
            .read()
            .await
            .jid
            .as_ref()
            .and_then(|j| j.local.clone())
        {
            return local;
        }
        "player".to_string()
    }
}

/// Rust port of `ValorantXmppClient`. Construct with [`ValorantXmppClient::new`], call
/// [`ValorantXmppClient::login`], then use [`ValorantXmppClient::events`] to receive
/// friends/presence/chat events and the various `send_*`/`fetch_*` methods to act.
pub struct ValorantXmppClient {
    shared: Arc<ClientShared>,
    run_handle: Option<tokio::task::JoinHandle<()>>,
}

impl ValorantXmppClient {
    pub fn new(config: ValorantXmppConfig) -> Self {
        let (events_tx, _) = broadcast::channel(256);
        let shared = Arc::new(ClientShared {
            config,
            events_tx,
            writer: Mutex::new(None),
            friends: RwLock::new(Vec::new()),
            account: RwLock::new(AccountState::default()),
            token_storage: RwLock::new(TokenStorage::default()),
            presence_builder: Mutex::new(
                PresenceBuilder::new().add_keystone_presence(KeystonePresenceBuilder::new()),
            ),
            is_ready: AtomicBool::new(false),
            is_close_requested: AtomicBool::new(false),
        });
        Self {
            shared,
            run_handle: None,
        }
    }

    pub fn events(&self) -> broadcast::Receiver<ValorantEvent> {
        self.shared.events_tx.subscribe()
    }

    pub async fn is_ready(&self) -> bool {
        self.shared.is_ready.load(Ordering::SeqCst)
    }

    pub async fn token_storage(&self) -> TokenStorage {
        self.shared.token_storage.read().await.clone()
    }

    /// The logged-in account's JID and Riot ID (name/tagline). Populated once the `ready` event
    /// fires; fields are `None` before then.
    pub async fn account(&self) -> AccountInfo {
        self.shared.account.read().await.clone()
    }

    /// Authenticate (if `options` is `Some`) and connect. Passing `None` reconnects using
    /// whatever tokens are already stored — mirrors TS's `login()` called with no arguments,
    /// which reuses `this.tokenStorage` instead of re-authenticating.
    pub async fn login(&mut self, options: Option<ValorantAuthOptions>) -> Result<(), ValError> {
        if let Some(options) = options {
            let mut auth = ValorantAuth::new(self.shared.config.region_override)?;
            auth.login(options).await?;
            *self.shared.token_storage.write().await = auth.token_storage;
        }

        let shared = self.shared.clone();
        self.run_handle = Some(tokio::spawn(async move {
            run_client(shared).await;
        }));
        Ok(())
    }

    pub async fn send_presence(&self) -> Result<(), ValError> {
        let element = self.shared.presence_builder.lock().await.to_xml_element();
        self.shared.send_element(&element).await
    }

    pub async fn fetch_friends(&self) -> Result<Vec<Friend>, ValError> {
        self.shared
            .send_element(&xml_objects::fetch_friends())
            .await?;
        Ok(self.shared.friends.read().await.clone())
    }

    pub async fn accept_friend_request(&self, puuid: &str) -> Result<(), ValError> {
        self.shared
            .send_element(&xml_objects::accept_friend_request(puuid))
            .await
    }

    pub async fn accept_all_friend_requests(&self) -> Result<(), ValError> {
        let incoming: Vec<Friend> = self
            .shared
            .friends
            .read()
            .await
            .iter()
            .filter(|f| f.is_incoming)
            .cloned()
            .collect();
        for friend in incoming {
            if let (Some(name), Some(tagline)) = (&friend.name, &friend.tagline) {
                self.shared
                    .send_element(&xml_objects::send_friend_request(name, tagline))
                    .await?;
            }
        }
        Ok(())
    }

    pub async fn remove_all_sent_requests(&self) -> Result<(), ValError> {
        let outgoing: Vec<Friend> = self
            .shared
            .friends
            .read()
            .await
            .iter()
            .filter(|f| f.is_outgoing)
            .cloned()
            .collect();
        for friend in outgoing {
            if let Some(jid) = friend.jid.as_ref() {
                let jid_str = format!(
                    "{}{}",
                    jid.local
                        .as_deref()
                        .map(|l| format!("{l}@"))
                        .unwrap_or_default(),
                    jid.domain.as_deref().unwrap_or_default()
                );
                self.shared
                    .send_element(&xml_objects::remove_outgoing_friend_request(&jid_str))
                    .await?;
            }
        }
        Ok(())
    }

    /// Sends a friend request and waits (up to 10s) for the corresponding roster `<iq>` echo.
    /// Port of `sendFriendRequest` (valorant-xmpp.ts:316-340).
    pub async fn send_friend_request(
        &self,
        username: &str,
        tagline: &str,
    ) -> Result<SendFriendRequestResponse, ValError> {
        let mut rx = self.shared.events_tx.subscribe();
        self.shared
            .send_element(&xml_objects::send_friend_request(username, tagline))
            .await?;

        let username = username.to_string();
        let tagline = tagline.to_string();
        let wait = async move {
            loop {
                match rx.recv().await {
                    Ok(ValorantEvent::Iq(iq)) => {
                        if let Some(query) = iq.get_child("query") {
                            for item in query.get_children("item") {
                                if let Some(id) = item.get_child("id") {
                                    if id.get_attr("name") == Some(username.as_str())
                                        && id.get_attr("tagline") == Some(tagline.as_str())
                                    {
                                        return Ok(SendFriendRequestResponse {
                                            name: Some(username),
                                            tagline: Some(tagline),
                                            jid: item.get_attr("jid").map(str::to_string),
                                            subscription: item
                                                .get_attr("subscription")
                                                .map(str::to_string),
                                            puuid: item.get_attr("puuid").map(str::to_string),
                                        });
                                    }
                                }
                            }
                        }
                    }
                    Ok(_) => continue,
                    Err(_) => return Err(ValError::Xmpp("event channel closed".to_string())),
                }
            }
        };

        match tokio::time::timeout(Duration::from_secs(10), wait).await {
            Ok(result) => result,
            Err(_) => Err(ValError::Xmpp("sendFriendRequest timed out".to_string())),
        }
    }

    pub async fn remove_friend_outgoing(&self, jid: &str) -> Result<(), ValError> {
        self.shared
            .send_element(&xml_objects::remove_outgoing_friend_request(jid))
            .await
    }

    pub async fn send_message(&self, jid: &str, content: &str) -> Result<(), ValError> {
        let domain = self
            .shared
            .token_storage
            .read()
            .await
            .region
            .map(|r| r.domain.to_string())
            .ok_or_else(|| ValError::Xmpp("region not set; login first".to_string()))?;
        self.shared
            .send_element(&xml_objects::send_message(content, jid, &domain))
            .await
    }

    pub async fn join_match_muc(
        &self,
        muc_jid: &str,
        match_token: Option<&str>,
    ) -> Result<(), ValError> {
        let nick = self.shared.nick().await;
        self.shared
            .send_element(&xml_objects::join_muc(muc_jid, &nick, match_token))
            .await
    }

    pub async fn leave_match_muc(&self, muc_jid: &str) -> Result<(), ValError> {
        let nick = self.shared.nick().await;
        self.shared
            .send_element(&xml_objects::leave_muc(muc_jid, &nick))
            .await
    }

    pub async fn send_muc_message(&self, muc_jid: &str, content: &str) -> Result<(), ValError> {
        self.shared
            .send_element(&xml_objects::send_muc_message(content, muc_jid))
            .await
    }

    pub async fn end(mut self) {
        self.shared.is_close_requested.store(true, Ordering::SeqCst);
        if let Some(mut transport) = self.shared.writer.lock().await.take() {
            transport.end().await;
        }
        if let Some(handle) = self.run_handle.take() {
            handle.abort();
        }
    }
}

/// Port of `_mainLoop` + the connect/handshake portion of `login()`. Runs for the lifetime of the
/// client, reconnecting (reusing already-stored tokens, matching TS calling `login()` with no
/// arguments) on transport errors when `auto_reconnect` is enabled and the reconnect budget for
/// `reconnect_attempts_timeframe` hasn't been exceeded.
async fn run_client(shared: Arc<ClientShared>) {
    let mut reconnects: Vec<Instant> = Vec::new();

    loop {
        match connect_and_handshake(&shared).await {
            Ok(reader) => {
                shared.is_ready.store(true, Ordering::SeqCst);
                let _ = shared.events_tx.send(ValorantEvent::Ready);

                let presence_handle = spawn_presence_interval(shared.clone());
                let result = read_loop(&shared, reader).await;
                presence_handle.abort();
                shared.is_ready.store(false, Ordering::SeqCst);

                if shared.is_close_requested.load(Ordering::SeqCst) {
                    return;
                }

                reconnects.push(Instant::now());
                let timeframe = shared.config.reconnect_attempts_timeframe;
                reconnects.retain(|t| t.elapsed() < timeframe);

                if reconnects.len() as u32 > shared.config.max_reconnect_attempts {
                    let _ = shared.events_tx.send(ValorantEvent::Error(
                        "There have been too many reconnects within specified timeframe."
                            .to_string(),
                    ));
                    return;
                }

                if !shared.config.auto_reconnect {
                    if let Err(e) = result {
                        let _ = shared.events_tx.send(ValorantEvent::Error(e.to_string()));
                    }
                    return;
                }
                // loop again: reconnect and re-run the handshake with the tokens already stored.
            }
            Err(e) => {
                let _ = shared.events_tx.send(ValorantEvent::Error(e.to_string()));
                return;
            }
        }
    }
}

fn spawn_presence_interval(shared: Arc<ClientShared>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(shared.config.update_presence_interval);
        interval.tick().await; // first tick fires immediately; skip it (TS uses setInterval, not setImmediate+interval)
        loop {
            interval.tick().await;
            let element = shared.presence_builder.lock().await.to_xml_element();
            let _ = shared.send_element(&element).await;
        }
    })
}

/// Port of the connect/handshake sequence in `login()` (valorant-xmpp.ts:228-276), from opening
/// the TLS socket through sending the initial presence + friends fetch. Installs the write half
/// into `shared.writer` and returns the read half for the caller to hand to [`read_loop`].
async fn connect_and_handshake(shared: &Arc<ClientShared>) -> Result<XmppReader, ValError> {
    let (region, access_token, pas_token) = {
        let state = shared.token_storage.read().await;
        (
            state.region.ok_or_else(|| {
                ValError::Xmpp("no tokens set; call login(Some(options)) first".to_string())
            })?,
            state
                .access_token
                .clone()
                .ok_or_else(|| ValError::Xmpp("no access token set".to_string()))?,
            state
                .pas_token
                .clone()
                .ok_or_else(|| ValError::Xmpp("no PAS token set".to_string()))?,
        )
    };

    let host = format!("{}.chat.si.riotgames.com", region.affinity);
    let transport = XmppTransport::connect(&host, 5223).await?;
    let (mut reader, mut writer) = transport.into_split();

    let declaration = xml_objects::xml_declaration(&region);
    writer.send_raw(declaration.as_bytes()).await?;

    // read stream:features (or an extra frame first, matching TS's double-read fallback)
    let first = reader.read_raw().await?;
    if !first.windows(16).any(|w| w == b"stream:features") {
        reader.read_raw().await?;
    }

    writer
        .send_element(&xml_objects::mechanism(&access_token, &pas_token))
        .await?;
    let auth_result = reader.read_stanza().await?;
    if auth_result.name != "success" {
        return Err(ValError::Xmpp("xmpp auth error".to_string()));
    }

    writer.send_raw(declaration.as_bytes()).await?;
    let first = reader.read_raw().await?;
    if !first.windows(16).any(|w| w == b"stream:features") {
        reader.read_raw().await?;
    }

    writer.send_element(&xml_objects::client_name()).await?;
    let bind_iq = reader.read_stanza().await?;
    let jid_str = bind_iq
        .get_child("bind")
        .and_then(|b| b.get_child("jid"))
        .map(|j| j.text_content())
        .ok_or_else(|| ValError::Xmpp("bind response missing jid".to_string()))?;
    shared.account.write().await.jid = parse_jid(&jid_str);

    writer.send_element(&xml_objects::rxep()).await?;
    reader.read_raw().await?;

    writer.send_element(&xml_objects::setup_session()).await?;
    let session_iq = reader.read_stanza().await?;
    if let Some(id) = session_iq
        .get_child("session")
        .and_then(|s| s.get_child("id"))
    {
        let mut account = shared.account.write().await;
        account.name = id.get_attr("name").map(str::to_string);
        account.tagline = id.get_attr("tagline").map(str::to_string);
    }

    let presence_element = shared.presence_builder.lock().await.to_xml_element();
    writer.send_element(&presence_element).await?;
    writer.send_element(&xml_objects::fetch_friends()).await?;

    *shared.writer.lock().await = Some(writer);
    Ok(reader)
}

/// Reads and dispatches stanzas until the connection errors or closes. Port of `_mainLoop`'s
/// `while (true) { ...await readXml()... }` body plus `_handleData`.
async fn read_loop(shared: &Arc<ClientShared>, mut reader: XmppReader) -> Result<(), ValError> {
    loop {
        let stanza = reader.read_stanza().await?;
        handle_stanza(shared, stanza).await;
    }
}

async fn handle_stanza(shared: &Arc<ClientShared>, stanza: XmlElement) {
    match stanza.name.as_str() {
        "presence" => {
            let presence = format_presence(&stanza);
            let _ = shared.events_tx.send(ValorantEvent::Presence(presence));
        }
        "message" => {
            let body = stanza
                .get_child("body")
                .map(|b| b.text_content())
                .unwrap_or_default();
            let kind = stanza.get_attr("type").map(str::to_string);
            if kind.as_deref() == Some("groupchat") {
                let from = stanza.get_attr("from").unwrap_or_default();
                let (room, sender_nick) = match from.split_once('/') {
                    Some((room, nick)) => (room.to_string(), nick.to_string()),
                    None => (from.to_string(), String::new()),
                };
                let _ = shared
                    .events_tx
                    .send(ValorantEvent::MatchMessage(MatchMessageOutput {
                        body,
                        room,
                        sender_nick,
                        id: stanza.get_attr("id").unwrap_or_default().to_string(),
                    }));
            } else {
                let _ = shared.events_tx.send(ValorantEvent::Message(MessageOutput {
                    body,
                    from: stanza.get_attr("from").and_then(parse_jid),
                    to: stanza.get_attr("to").and_then(parse_jid),
                    id: stanza.get_attr("id").map(str::to_string),
                    kind,
                }));
            }
        }
        "iq" => {
            let _ = shared.events_tx.send(ValorantEvent::Iq(stanza.clone()));
            let query_xmlns = stanza
                .get_child("query")
                .and_then(|q| q.get_attr("xmlns"))
                .unwrap_or("jabber:iq:riotgames:roster");
            if query_xmlns == "jabber:iq:riotgames:roster" {
                let iq_type = stanza.get_attr("type").unwrap_or_default();
                if iq_type == "result" {
                    let roster = format_roster(&stanza);
                    *shared.friends.write().await = roster.clone();
                    if shared.config.auto_accept_incoming_requests {
                        let incoming: Vec<Friend> =
                            roster.iter().filter(|f| f.is_incoming).cloned().collect();
                        for friend in incoming {
                            if let Some(puuid) = &friend.puuid {
                                let _ = shared
                                    .send_element(&xml_objects::accept_friend_request(puuid))
                                    .await;
                            }
                        }
                    }
                    let _ = shared.events_tx.send(ValorantEvent::Roster(roster));
                } else if iq_type == "set" {
                    if let Some(item) = stanza.get_child("query").and_then(|q| q.get_child("item"))
                    {
                        if item.get_attr("subscription") == Some("pending_in") {
                            if shared.config.auto_accept_incoming_requests {
                                if let Some(id) = item.get_child("id") {
                                    if let (Some(name), Some(tagline)) =
                                        (id.get_attr("name"), id.get_attr("tagline"))
                                    {
                                        let _ = shared
                                            .send_element(&xml_objects::send_friend_request(
                                                name, tagline,
                                            ))
                                            .await;
                                    }
                                }
                            }
                            let _ = shared
                                .events_tx
                                .send(ValorantEvent::IncomingRequest(stanza.clone()));
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
