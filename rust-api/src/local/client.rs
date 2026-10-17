//! Port of `LocalRiotClientAPI` (src/core/local.ts:29-173) — talks to the local
//! `RiotClientServices.exe` loopback HTTPS API (self-signed cert, HTTP Basic auth from
//! `riot:<lockfile password>`).

use crate::error::ValError;
use crate::typing::local::{
    AccountAliasResponse, ChatConversationsResponse, ChatHistoryResponse, ChatMessageType,
    ChatParticipantsResponse, ChatSessionResponse, ClientRegionResponse,
    LocalEntitlementsTokenResponse, PresencesResponse, RsoUserInfoResponse, SendChatBody,
    SessionsResponse,
};
use base64::Engine;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use reqwest::Client;
use serde::Serialize;
use serde_json::Value;

/// Client for the local `RiotClientServices.exe` HTTP API. Construct directly with
/// [`LocalRiotClientApi::new`], or (Windows-only) via [`crate::local::from_lockfile`].
///
/// Some endpoints take a few seconds to become available after login — expect HTTP 503 until
/// then (surfaced as [`ValError::UnexpectedStatus`]).
pub struct LocalRiotClientApi {
    base_url: String,
    client: Client,
}

impl LocalRiotClientApi {
    pub fn new(ip: &str, port: &str, username: &str, password: &str) -> Result<Self, ValError> {
        let authorization =
            base64::engine::general_purpose::STANDARD.encode(format!("{username}:{password}"));

        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Basic {authorization}"))?,
        );
        headers.insert("rchat-blocking", HeaderValue::from_static("true"));

        let client = Client::builder()
            .default_headers(headers)
            .danger_accept_invalid_certs(true)
            .build()?;

        Ok(Self {
            base_url: format!("https://{ip}:{port}"),
            client,
        })
    }

    async fn get(&self, path: &str) -> Result<crate::http::RawResponse, ValError> {
        self.send(reqwest::Method::GET, path, None::<&()>).await
    }

    async fn send(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<&impl Serialize>,
    ) -> Result<crate::http::RawResponse, ValError> {
        let url = format!("{}{path}", self.base_url);
        let mut req = self.client.request(method, url);
        if let Some(body) = body {
            req = req.json(body);
        }
        let resp = req.send().await?;
        let status = resp.status().as_u16();
        let headers = resp.headers().clone();
        let body = resp.bytes().await?;
        Ok(crate::http::RawResponse {
            status,
            headers,
            body,
        })
    }

    /// Log in to `RiotClientServices.exe` with Riot credentials.
    pub async fn login(
        &self,
        username: &str,
        password: &str,
        persist_login: bool,
    ) -> Result<Value, ValError> {
        #[derive(Serialize)]
        struct Body<'a> {
            username: &'a str,
            password: &'a str,
            #[serde(rename = "persistLogin")]
            persist_login: bool,
        }
        let resp = self
            .send(
                reqwest::Method::PUT,
                "/rso-auth/v1/session/credentials",
                Some(&Body {
                    username,
                    password,
                    persist_login,
                }),
            )
            .await?;
        resp.json("local.login")
    }

    pub async fn logout(&self) -> Result<(), ValError> {
        self.send(reqwest::Method::DELETE, "/rso-auth/v1/session", None::<&()>)
            .await?;
        Ok(())
    }

    pub async fn get_friends(&self) -> Result<Value, ValError> {
        self.get("/chat/v4/friends").await?.json("local.getFriends")
    }

    pub async fn get_friend_requests(&self) -> Result<Value, ValError> {
        self.get("/chat/v4/friendrequests")
            .await?
            .json("local.getFriendRequests")
    }

    pub async fn add_friend(&self, game_name: &str, game_tag: &str) -> Result<Value, ValError> {
        #[derive(Serialize)]
        struct Body<'a> {
            game_name: &'a str,
            game_tag: &'a str,
        }
        self.send(
            reqwest::Method::POST,
            "/chat/v4/friendrequests",
            Some(&Body {
                game_name,
                game_tag,
            }),
        )
        .await?
        .json("local.addFriend")
    }

    pub async fn send_message(&self, message: &str, cid: &str) -> Result<Value, ValError> {
        #[derive(Serialize)]
        struct Body<'a> {
            message: &'a str,
            cid: &'a str,
        }
        self.send(
            reqwest::Method::POST,
            "/chat/v5/messages",
            Some(&Body { message, cid }),
        )
        .await?
        .json("local.sendMessage")
    }

    pub async fn remove_friend(&self, puuid: &str) -> Result<Value, ValError> {
        #[derive(Serialize)]
        struct Body<'a> {
            puuid: &'a str,
        }
        self.send(
            reqwest::Method::DELETE,
            "/chat/v4/friends",
            Some(&Body { puuid }),
        )
        .await?
        .json("local.removeFriend")
    }

    /// Fetch the current access token and entitlements token from the running Riot Client.
    pub async fn get_entitlements_token(&self) -> Result<LocalEntitlementsTokenResponse, ValError> {
        self.get("/entitlements/v1/token")
            .await?
            .json("local.getEntitlementsToken")
    }

    pub async fn get_party_chat_info(&self) -> Result<ChatConversationsResponse, ValError> {
        self.get("/chat/v6/conversations/ares-parties")
            .await?
            .json("local.getPartyChatInfo")
    }

    pub async fn get_pregame_chat_info(&self) -> Result<ChatConversationsResponse, ValError> {
        self.get("/chat/v6/conversations/ares-pregame")
            .await?
            .json("local.getPreGameChatInfo")
    }

    pub async fn get_current_game_chat_info(&self) -> Result<ChatConversationsResponse, ValError> {
        self.get("/chat/v6/conversations/ares-coregame")
            .await?
            .json("local.getCurrentGameChatInfo")
    }

    pub async fn get_all_chat_info(&self) -> Result<ChatConversationsResponse, ValError> {
        self.get("/chat/v6/conversations")
            .await?
            .json("local.getAllChatInfo")
    }

    pub async fn get_chat_participants(
        &self,
        cid: Option<&str>,
    ) -> Result<ChatParticipantsResponse, ValError> {
        let path = match cid {
            Some(cid) => format!("/chat/v5/participants?cid={}", urlencoding::encode(cid)),
            None => "/chat/v5/participants".to_string(),
        };
        self.get(&path).await?.json("local.getChatParticipants")
    }

    pub async fn send_chat(
        &self,
        cid: &str,
        message: &str,
        kind: ChatMessageType,
    ) -> Result<ChatHistoryResponse, ValError> {
        let body = SendChatBody {
            cid: cid.to_string(),
            message: message.to_string(),
            kind,
        };
        self.send(reqwest::Method::POST, "/chat/v6/messages", Some(&body))
            .await?
            .json("local.sendChat")
    }

    pub async fn get_chat_history(
        &self,
        cid: Option<&str>,
    ) -> Result<ChatHistoryResponse, ValError> {
        let path = match cid {
            Some(cid) => format!("/chat/v6/messages?cid={}", urlencoding::encode(cid)),
            None => "/chat/v6/messages".to_string(),
        };
        self.get(&path).await?.json("local.getChatHistory")
    }

    pub async fn get_help(&self) -> Result<Value, ValError> {
        self.send(reqwest::Method::POST, "/help", None::<&()>)
            .await?
            .json("local.getHelp")
    }

    /// Running product sessions, keyed by session ID. Shard/region/PUUID can be parsed from
    /// `launch_configuration.arguments`.
    pub async fn get_sessions(&self) -> Result<SessionsResponse, ValError> {
        self.get("/product-session/v1/external-sessions")
            .await?
            .json("local.getSessions")
    }

    /// `user_info` is a JSON-encoded string.
    pub async fn get_rso_user_info(&self) -> Result<RsoUserInfoResponse, ValError> {
        self.get("/rso-auth/v1/authorization/userinfo")
            .await?
            .json("local.getRSOUserInfo")
    }

    pub async fn get_client_region(&self) -> Result<ClientRegionResponse, ValError> {
        self.get("/riotclient/region-locale")
            .await?
            .json("local.getClientRegion")
    }

    pub async fn get_account_alias(&self) -> Result<AccountAliasResponse, ValError> {
        self.get("/player-account/aliases/v1/active")
            .await?
            .json("local.getAccountAlias")
    }

    pub async fn get_chat_session(&self) -> Result<ChatSessionResponse, ValError> {
        self.get("/chat/v1/session")
            .await?
            .json("local.getChatSession")
    }

    /// Friend presences. For VALORANT, `private` is base64-encoded JSON.
    pub async fn get_presences(&self) -> Result<PresencesResponse, ValError> {
        self.get("/chat/v4/presences")
            .await?
            .json("local.getPresences")
    }

    /// OpenAPI document describing every local endpoint.
    pub async fn get_swagger_docs(&self) -> Result<Value, ValError> {
        self.get("/swagger/v3/openapi.json")
            .await?
            .json("local.getSwaggerDocs")
    }
}
