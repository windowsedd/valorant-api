//! Port of `src/typing/bloomline/type.ts` — Bloomline (agent progression).
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BloomlinePlayerResponse {
    /// Player UUID.
    pub Subject: String,
    /// One entry per agent.
    #[serde(default)]
    pub Bonsais: Vec<BloomlineBonsai>,
    #[serde(default)]
    pub LongGroupVersion: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BloomlineBonsai {
    /// Same as the agent UUID.
    pub BonsaiID: String,
    #[serde(default)]
    pub HypeID: Option<String>,
    #[serde(default)]
    pub BackgroundID: Option<String>,
    #[serde(default)]
    pub ClipID: Option<String>,
    #[serde(default)]
    pub BorderID: Option<String>,
    /// Empty for agents without progress.
    #[serde(default)]
    pub Flourish: BloomlineFlourish,
    /// Agent stats — only returned when fetching a single bonsai.
    #[serde(default)]
    pub NumberModules: Option<Vec<BloomlineNumberModule>>,
    #[serde(default)]
    pub TrackProgressList: Option<Vec<BloomlineTrackProgress>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BloomlineFlourish {
    #[serde(default)]
    pub FlourishID: Option<String>,
    #[serde(default)]
    pub ShortLevel: Option<i64>,
    #[serde(default)]
    pub PreviousShortLevel: Option<i64>,
    #[serde(default)]
    pub LongLevel: Option<i64>,
    #[serde(default)]
    pub Points: Option<i64>,
    #[serde(default)]
    pub PointsVersion: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BloomlineNumberModule {
    /// Module slot the number is shown in.
    #[serde(default)]
    pub ModuleID: Option<String>,
    /// Stat ID — all zeros for an empty slot.
    pub NumberID: String,
    pub Value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BloomlineTrackProgress {
    pub TrackID: String,
    #[serde(default)]
    pub TrackLevel: Option<i64>,
}

/// Body for `bloomline().update_bonsai`. IDs may be passed as regular UUIDs; they are converted
/// to the uppercase, dash-less hex Riot expects. An all-zero ID clears a slot.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBloomlineBonsaiBody {
    pub bonsai_id: String,
    pub hype_id: String,
    pub background_id: String,
    pub clip_id: String,
    pub border_id: String,
    pub module_updates: Vec<BloomlineModuleUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BloomlineModuleUpdate {
    /// Module slot ID.
    #[serde(rename = "iD")]
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    /// Stat ID for the slot.
    pub item: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BloomlineValidQueuesResponse {
    /// Queues that progress Bloomline.
    #[serde(default)]
    pub ProcessedQueues: Vec<String>,
    /// Queues that track a performance score.
    #[serde(default)]
    pub PerformanceScoreQueues: Vec<String>,
}
