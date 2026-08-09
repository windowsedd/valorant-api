//! Port of `src/xmpp/builders/{builders,keystone,valorant}.ts` (outgoing presence builders) and
//! `src/xmpp/client/presence/{presence,valorant}.ts` (incoming presence parsing).

use crate::xmpp::content::Ranks;
use crate::xmpp::parsers::{parse_jid, Jid};
use crate::xmpp::xml_element::XmlElement;
use base64::Engine;
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

// ---- Keystone (outgoing) --------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct KeystonePresenceBuilder {
    pub status: String,
    pub timestamp: i64,
    pub status_message: String,
    pub presence_type: String,
}

impl Default for KeystonePresenceBuilder {
    fn default() -> Self {
        Self {
            status: "chat".to_string(),
            timestamp: now_millis(),
            status_message: String::new(),
            presence_type: "keystone".to_string(),
        }
    }
}

impl KeystonePresenceBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn to_xml_element(&self) -> XmlElement {
        XmlElement::new("keystone")
            .child(XmlElement::text_child("st", &self.status))
            .child(XmlElement::text_child("s.t", self.timestamp.to_string()))
            .child(XmlElement::text_child("m", &self.status_message))
            .child(XmlElement::text_child("s.p", &self.presence_type))
    }
}

// ---- Valorant (outgoing) ---------------------------------------------------------------------

/// The base64-JSON-embedded Valorant presence payload (`p` field). Port of
/// `ValorantPresenceObject`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValorantPresenceObject {
    pub is_valid: bool,
    pub session_loop_state: String,
    pub party_owner_session_loop_state: String,
    pub custom_game_name: String,
    pub custom_game_team: String,
    pub party_owner_match_map: String,
    pub party_owner_match_current_team: String,
    pub party_owner_match_score_ally_team: i64,
    pub party_owner_match_score_enemy_team: i64,
    pub party_owner_provisioning_flow: String,
    pub provisioning_flow: String,
    pub match_map: String,
    pub party_id: String,
    pub is_party_owner: bool,
    pub party_state: String,
    pub party_accessibility: String,
    pub max_party_size: i64,
    pub queue_id: String,
    #[serde(rename = "partyLFM")]
    pub party_lfm: bool,
    pub party_client_version: String,
    pub party_size: i64,
    pub tournament_id: String,
    pub roster_id: String,
    pub party_version: i64,
    pub queue_entry_time: String,
    pub player_card_id: String,
    pub player_title_id: String,
    pub preferred_level_border_id: String,
    pub account_level: i64,
    pub competitive_tier: i64,
    pub leaderboard_position: i64,
    pub is_idle: bool,
}

impl Default for ValorantPresenceObject {
    fn default() -> Self {
        Self {
            is_valid: true,
            session_loop_state: "MENUS".to_string(),
            party_owner_session_loop_state: "MENUS".to_string(),
            custom_game_name: String::new(),
            custom_game_team: String::new(),
            party_owner_match_map: String::new(),
            party_owner_match_current_team: String::new(),
            party_owner_match_score_ally_team: 0,
            party_owner_match_score_enemy_team: 0,
            party_owner_provisioning_flow: "Invalid".to_string(),
            provisioning_flow: "Invalid".to_string(),
            match_map: String::new(),
            // party id is required so that you appear in the online group
            party_id: "00000000-0000-0000-0000-000000000000".to_string(),
            is_party_owner: true,
            party_state: "DEFAULT".to_string(),
            party_accessibility: "CLOSED".to_string(),
            max_party_size: 5,
            queue_id: "unrated".to_string(),
            party_lfm: false,
            party_client_version: "release-04.03-shipping-6-671292".to_string(),
            party_size: 1,
            tournament_id: String::new(),
            roster_id: String::new(),
            party_version: now_millis(),
            queue_entry_time: "0001.01.01-00.00.00".to_string(),
            player_card_id: "9fb348bc-41a0-91ad-8a3e-818035c4e561".to_string(),
            player_title_id: String::new(),
            preferred_level_border_id: String::new(),
            account_level: 1,
            competitive_tier: Ranks::Iron1 as i64,
            leaderboard_position: 0,
            is_idle: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ValorantPresenceBuilder {
    pub status: String,
    pub timestamp: i64,
    pub status_message: String,
    pub presence_type: String,
    pub presence: ValorantPresenceObject,
}

impl Default for ValorantPresenceBuilder {
    fn default() -> Self {
        Self {
            status: "chat".to_string(),
            timestamp: now_millis(),
            status_message: String::new(),
            presence_type: "valorant".to_string(),
            presence: ValorantPresenceObject::default(),
        }
    }
}

impl ValorantPresenceBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_presence(mut self, presence: ValorantPresenceObject) -> Self {
        self.presence = presence;
        self
    }

    fn to_base64(&self) -> String {
        let json = serde_json::to_vec(&self.presence).unwrap_or_default();
        base64::engine::general_purpose::STANDARD.encode(json)
    }

    pub fn to_xml_element(&self) -> XmlElement {
        XmlElement::new("valorant")
            .child(XmlElement::text_child("st", &self.status))
            .child(XmlElement::text_child("s.t", self.timestamp.to_string()))
            .child(XmlElement::text_child("s.d", ""))
            .child(XmlElement::text_child("s.l", ""))
            .child(XmlElement::text_child("m", &self.status_message))
            .child(XmlElement::text_child("s.a", ""))
            .child(XmlElement::text_child("s.p", &self.presence_type))
            .child(XmlElement::text_child("s.r", "PC"))
            .child(XmlElement::text_child("p", self.to_base64()))
    }
}

// ---- Combined builder (outgoing) --------------------------------------------------------------

/// Port of `PresenceBuilder` — combines Keystone + Valorant game presence into one `<presence>`
/// stanza.
#[derive(Debug, Clone, Default)]
pub struct PresenceBuilder {
    presence_count: u32,
    pub show: String,
    pub status: String,
    keystone: Option<KeystonePresenceBuilder>,
    valorant: Option<ValorantPresenceBuilder>,
}

impl PresenceBuilder {
    pub fn new() -> Self {
        Self {
            show: "chat".to_string(),
            ..Default::default()
        }
    }

    pub fn add_keystone_presence(mut self, presence: KeystonePresenceBuilder) -> Self {
        self.keystone = Some(presence);
        self
    }

    pub fn add_valorant_presence(mut self, presence: ValorantPresenceBuilder) -> Self {
        self.valorant = Some(presence);
        self
    }

    pub fn to_xml_element(&mut self) -> XmlElement {
        self.presence_count += 1;
        let mut games = XmlElement::new("games");
        if let Some(keystone) = &self.keystone {
            games = games.child(keystone.to_xml_element());
        }
        if let Some(valorant) = &self.valorant {
            games = games.child(valorant.to_xml_element());
        }
        XmlElement::new("presence")
            .attr("id", format!("presence_{}", self.presence_count))
            .child(XmlElement::text_child("show", &self.show))
            .child(XmlElement::text_child("status", &self.status))
            .child(games)
    }
}

// ---- Incoming presence parsing -----------------------------------------------------------------

/// Port of `PresenceOutput` / `formatPresence` (src/xmpp/client/presence/presence.ts).
#[derive(Debug, Clone)]
pub struct PresenceOutput {
    pub sender: Option<Jid>,
    pub recipient: Option<Jid>,
    pub status: Option<String>,
    pub status_message: Option<String>,
    pub game_presence: Vec<GamePresence>,
    pub last_online_millis: Option<i64>,
    pub presence_type: Option<String>,
    pub id: Option<String>,
    pub platform: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GamePresence {
    pub game: String,
    /// Decoded fields for the `valorant` game entry; `None` for other games (`keystone`,
    /// `league_of_legends`, etc.) where TS keeps the raw sub-object without dedicated parsing.
    pub valorant: Option<ValorantPresenceParsed>,
    pub raw: XmlElement,
}

/// Port of `formatValorantPresence` (src/xmpp/client/presence/valorant.ts) — only the fields TS
/// gives dedicated names to; the base64 `p` payload is decoded into raw JSON since its schema
/// mirrors [`ValorantPresenceObject`] but isn't guaranteed to have every field.
#[derive(Debug, Clone)]
pub struct ValorantPresenceParsed {
    pub status: Option<String>,
    pub status_message: Option<String>,
    pub timestamp: Option<String>,
    pub presence: Option<serde_json::Value>,
    pub presence_type: Option<String>,
    pub platform: Option<String>,
}

pub fn parse_valorant_presence(el: &XmlElement) -> ValorantPresenceParsed {
    let p_text = el.get_child("p").map(|c| c.text_content());
    let presence = p_text.and_then(|t| {
        base64::engine::general_purpose::STANDARD
            .decode(t)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
    });
    ValorantPresenceParsed {
        status: el.get_child("st").map(|c| c.text_content()),
        status_message: el.get_child("m").map(|c| c.text_content()),
        timestamp: el.get_child("s.t").map(|c| c.text_content()),
        presence,
        presence_type: el.get_child("s.p").map(|c| c.text_content()),
        platform: el.get_child("s.r").map(|c| c.text_content()),
    }
}

/// Parses a `<presence>` stanza (from [`crate::xmpp::transport::XmppTransport::read_stanza`])
/// into a [`PresenceOutput`].
pub fn format_presence(el: &XmlElement) -> PresenceOutput {
    let sender = el.get_attr("from").and_then(parse_jid);
    let recipient = el.get_attr("to").and_then(parse_jid);
    let status = el
        .get_child("show")
        .map(|c| c.text_content())
        .filter(|s| !s.is_empty());
    let status_message = el
        .get_child("status")
        .map(|c| c.text_content())
        .filter(|s| !s.is_empty());
    let last_online_millis = el
        .get_child("last_online")
        .map(|c| c.text_content())
        .and_then(|s| crate::xmpp::parsers::parse_last_online(&s));
    let presence_type = el.get_attr("type").map(str::to_string);
    let id = el.get_attr("id").map(str::to_string);
    let platform = el.get_child("platform").map(|c| c.text_content());

    let game_presence = el
        .get_child("games")
        .map(|games| {
            games
                .children
                .iter()
                .filter_map(|node| match node {
                    crate::xmpp::xml_element::XmlNode::Element(e) => Some(e),
                    _ => None,
                })
                .map(|game_el| GamePresence {
                    game: game_el.name.clone(),
                    valorant: (game_el.name == "valorant")
                        .then(|| parse_valorant_presence(game_el)),
                    raw: game_el.clone(),
                })
                .collect()
        })
        .unwrap_or_default();

    PresenceOutput {
        sender,
        recipient,
        status,
        status_message,
        game_presence,
        last_online_millis,
        presence_type,
        id,
        platform,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keystone_presence_serializes_expected_children() {
        let builder = KeystonePresenceBuilder::new();
        let xml = builder.to_xml_element().to_xml_string();
        assert!(xml.starts_with("<keystone>"));
        assert!(xml.contains("<st>chat</st>"));
        assert!(xml.contains("<s.p>keystone</s.p>"));
    }

    #[test]
    fn combined_presence_builder_increments_id() {
        let mut builder =
            PresenceBuilder::new().add_keystone_presence(KeystonePresenceBuilder::new());
        let first = builder.to_xml_element().to_xml_string();
        let second = builder.to_xml_element().to_xml_string();
        assert!(first.contains(r#"id="presence_1""#));
        assert!(second.contains(r#"id="presence_2""#));
    }

    #[test]
    fn valorant_default_presence_has_expected_defaults() {
        let default = ValorantPresenceObject::default();
        assert_eq!(default.party_id, "00000000-0000-0000-0000-000000000000");
        assert_eq!(default.competitive_tier, 3); // Ranks::Iron1
    }
}
