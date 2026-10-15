//! Port of `src/typing/activities/type.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityLookupBody {
    /// Always `"valorant"`.
    pub product: String,
    /// Party ID to look up the activity for.
    pub party: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityLookupResponse {
    pub activity_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedJoinLinkResponse {
    /// e.g. `0000-0000-0000`.
    pub join_code: String,
    /// e.g. `https://gg.riotgames.com/VAL?joinCode=0000-0000-0000`.
    pub smart_url: String,
    /// ISO 8601.
    pub expires_at: String,
    pub is_active: bool,
}
