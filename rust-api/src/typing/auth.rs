//! Port of the auth-related shapes referenced by `AuthNamespace` in `src/core/api.ts`
//! (from `src/types/api.ts` and `src/types/riot.ts`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// `AuthRequestResponse` (src/types/riot.ts). Mixed casing: outer `type`/`country`/`platform`
/// snake_case-ish, matches Riot's `auth.riotgames.com` login endpoint shape verbatim.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRequestResponse {
    #[serde(rename = "type")]
    pub kind: String, // "success" | "multifactor"
    pub success: Option<AuthSuccess>,
    pub multifactor: Option<AuthMultifactor>,
    pub country: Option<String>,
    pub platform: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthSuccess {
    pub login_token: String,
    pub redirect_url: String,
    pub is_console_link_session: Option<bool>,
    pub auth_method: Option<String>,
    pub puuid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthMultifactor {
    pub method: String,
    pub methods: Vec<String>,
    pub email: String,
    pub mode: String,
    pub auth_method: Option<String>,
}

/// `EntitlementTokenResponse` (src/types/riot.ts) — snake_case.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntitlementTokenResponse {
    pub entitlements_token: String,
}

/// `PlayerInfoResponse` (src/types/riot.ts) — the RSO `userinfo` JWT payload, snake_case.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerInfoResponse {
    pub country: Option<String>,
    pub sub: String,
    pub email_verified: bool,
    #[serde(default)]
    pub player_plocale: Option<serde_json::Value>,
    #[serde(default)]
    pub country_at: Option<i64>,
    #[serde(default)]
    pub pw: Option<PasswordInfo>,
    #[serde(default)]
    pub phone_number_verified: Option<bool>,
    #[serde(default)]
    pub account_verified: Option<bool>,
    #[serde(default)]
    pub ppid: Option<serde_json::Value>,
    #[serde(default)]
    pub federated_identity_providers: Vec<String>,
    #[serde(default)]
    pub player_locale: Option<String>,
    pub acct: AccountInfo,
    pub age: i64,
    pub jti: String,
    #[serde(default)]
    pub affinity: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordInfo {
    pub cng_at: i64,
    pub reset: bool,
    pub must_reset: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountInfo {
    #[serde(rename = "type")]
    pub kind: i64,
    pub state: String,
    pub adm: bool,
    pub game_name: String,
    pub tag_line: String,
    pub created_at: i64,
}

/// `RiotGeoResponse` (src/types/riot.ts) — camelCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiotGeoResponse {
    pub token: String,
    pub affinities: RiotGeoAffinities,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiotGeoAffinities {
    pub pbe: String,
    pub live: String,
}

/// `RiotClientConfigResponse` (src/types/riot.ts) — dotted-lowercase known keys plus an arbitrary
/// passthrough map of extra keys Riot may add.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiotClientConfigResponse {
    #[serde(rename = "chat.affinities", default)]
    pub chat_affinities: HashMap<String, String>,
    #[serde(rename = "chat.affinity_domains", default)]
    pub chat_affinity_domains: HashMap<String, String>,
    #[serde(rename = "chat.port", default)]
    pub chat_port: Option<u16>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Snapshot of `Api`'s session state, returned by `auth.cookie_reauth`. Port of
/// `types/api.ts`'s `Data`/`CookiesAuthResponse`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionSnapshot {
    pub access_token: Option<String>,
    pub id_token: Option<String>,
    pub entitlements_token: Option<String>,
    pub puuid: Option<String>,
    pub userinfo: Option<PlayerInfoResponse>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookiesAuthResponse {
    pub success: bool,
    pub data: SessionSnapshot,
}
