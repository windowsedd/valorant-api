//! Session/auth state kept on [`crate::rest::Api`], mirroring TS's `api.data`/`api.region`/
//! `api.client_version` mutable fields — implemented via interior mutability
//! (`tokio::sync::RwLock`) instead of `pub` fields, keeping the "log in once, call many methods"
//! ergonomics idiomatic in async Rust.

use crate::region::Region;
use crate::typing::auth::PlayerInfoResponse;
use serde::Serialize;

#[derive(Debug, Clone, Default)]
pub(crate) struct SessionState {
    pub access_token: Option<String>,
    pub id_token: Option<String>,
    pub entitlements_token: Option<String>,
    pub puuid: Option<String>,
    pub userinfo: Option<PlayerInfoResponse>,
    pub region: Option<Region>,
    pub client_version: Option<String>,
}

/// Pre-fetched tokens for [`crate::rest::Api::init`], the documented preferred manual setup.
#[derive(Debug, Clone)]
pub struct InitTokens {
    pub access_token: String,
    pub entitlements_token: String,
    pub puuid: String,
    pub region: Region,
}

/// `ClientPlatform` (src/types/api.ts) — base64-JSON-encoded into the `X-Riot-ClientPlatform`
/// header. Field names use the exact camelCase Riot expects on the wire.
#[derive(Debug, Clone, Serialize)]
pub struct ClientPlatform {
    #[serde(rename = "platformType")]
    pub platform_type: String,
    #[serde(rename = "platformOS")]
    pub platform_os: String,
    #[serde(rename = "platformOSVersion")]
    pub platform_os_version: String,
    #[serde(rename = "platformChipset")]
    pub platform_chipset: String,
}

impl Default for ClientPlatform {
    fn default() -> Self {
        Self {
            platform_type: "PC".to_string(),
            platform_os: "Windows".to_string(),
            platform_os_version: "10.0.22000.1.256.64bit".to_string(),
            platform_chipset: "Unknown".to_string(),
        }
    }
}

/// Default user agent (src/core/api.ts:910).
pub(crate) const DEFAULT_USER_AGENT: &str =
    "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/114.0.0.0 Mobile Safari/537.36";
