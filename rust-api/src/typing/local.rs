//! Port of `src/typing/local/type.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ChatUiState {
    pub changed_since_hidden: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatConversation {
    pub cid: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub muted: bool,
    pub unread_count: i64,
    #[serde(default)]
    pub direct_messages: Option<bool>,
    #[serde(default)]
    pub global_readership: Option<bool>,
    #[serde(default)]
    pub message_history: Option<bool>,
    #[serde(default)]
    pub mid: Option<String>,
    #[serde(default)]
    pub muted_restriction: Option<bool>,
    #[serde(rename = "uiState", default)]
    pub ui_state: Option<ChatUiState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatConversationsResponse {
    pub conversations: Vec<ChatConversation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatParticipant {
    pub active_platform: String,
    pub cid: String,
    pub game_name: String,
    pub game_tag: String,
    pub muted: bool,
    pub name: String,
    pub pid: String,
    pub puuid: String,
    pub region: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatParticipantsResponse {
    pub participants: Vec<ChatParticipant>,
}

/// `ChatMessageType` (src/typing/local/type.ts) — an open string union in TS (`"chat" |
/// "groupchat" | "system" | (string & {})`); modeled as a plain string to preserve that
/// openness rather than an enum that would reject unknown future variants.
pub type ChatMessageType = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub body: String,
    pub cid: String,
    pub game_name: String,
    pub game_tag: String,
    pub id: String,
    pub mid: String,
    pub name: String,
    pub pid: String,
    pub puuid: String,
    pub read: bool,
    pub region: String,
    pub time: i64,
    #[serde(rename = "type")]
    pub kind: ChatMessageType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatHistoryResponse {
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendChatBody {
    pub cid: String,
    pub message: String,
    #[serde(rename = "type")]
    pub kind: ChatMessageType,
}

/// `GET /entitlements/v1/token` response shape (undocumented in TS's typing/local, but the
/// AGENTS.md doc comment on `getEntitlementsToken` documents the field names).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalEntitlementsTokenResponse {
    pub access_token: String,
    pub token: String,
    pub subject: String,
}

/// `GET /product-session/v1/external-sessions` — keyed by session ID.
pub type SessionsResponse = std::collections::HashMap<String, ProductSession>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductSession {
    pub exit_code: i64,
    #[serde(default)]
    pub exit_reason: Option<serde_json::Value>,
    pub is_internal: bool,
    pub launch_configuration: LaunchConfiguration,
    pub patchline_full_name: String,
    pub patchline_id: String,
    pub phase: String,
    pub product_id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchConfiguration {
    /// Parse for shard, region and PUUID.
    #[serde(default)]
    pub arguments: Vec<String>,
    pub executable: String,
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default)]
    pub voice_locale: Option<String>,
    pub working_directory: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RsoUserInfoResponse {
    /// JSON-encoded user info.
    pub user_info: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientRegionResponse {
    pub locale: String,
    pub region: String,
    pub web_language: String,
    pub web_region: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountAliasResponse {
    pub active: bool,
    /// Epoch milliseconds.
    pub created_datetime: i64,
    pub game_name: String,
    pub summoner: bool,
    pub tag_line: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatSessionResponse {
    pub federated: bool,
    pub game_name: String,
    pub game_tag: String,
    pub loaded: bool,
    pub name: String,
    pub pid: String,
    pub puuid: String,
    pub region: String,
    pub resource: String,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresencesResponse {
    #[serde(default)]
    pub presences: Vec<LocalPresence>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalPresence {
    pub basic: String,
    pub game_name: String,
    pub game_tag: String,
    pub name: String,
    pub pid: String,
    /// Base64-encoded JSON (VALORANT only) — party, in-progress score, etc.
    #[serde(default)]
    pub private: Option<String>,
    pub product: String,
    pub puuid: String,
    pub region: String,
    pub resource: String,
    /// `mobile`, `dnd`, `away`, or `chat`.
    pub state: String,
    pub summary: String,
    /// Epoch milliseconds.
    pub time: i64,
}
