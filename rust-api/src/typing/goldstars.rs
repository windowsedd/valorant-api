//! Port of `src/typing/goldstars/type.ts`. Riot obfuscates the response keys (`tempX`), so the
//! Rust fields use readable names with `#[serde(rename)]` to the wire keys.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goldstar {
    /// Goldstar UUID.
    pub id: String,
    /// Internal name, e.g. `TopFrag`, `MVP`, `Kills`.
    #[serde(rename = "tempT")]
    pub name: String,
}

pub type GoldstarsResponse = Vec<Goldstar>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerGoldstarsResponse {
    pub puuid: String,
    /// Response format version (31: some values per-round, 32: match totals).
    pub version: i64,
    /// Keyed by act ID (the all-zero ID is the all-time summary).
    #[serde(rename = "tempS", default)]
    pub acts: HashMap<String, PlayerGoldstarActSummary>,
    /// Recent matches.
    #[serde(rename = "tempM", default)]
    pub matches: Vec<PlayerGoldstarMatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerGoldstarActSummary {
    /// Act ID.
    #[serde(rename = "tempS")]
    pub act_id: String,
    /// Keyed by goldstar UUID.
    #[serde(rename = "tempA", default)]
    pub goldstars: HashMap<String, PlayerGoldstarActStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerGoldstarActStat {
    pub id: String,
    /// Times earned in this act.
    #[serde(rename = "tempC")]
    pub count: i64,
    /// Best value in this act.
    #[serde(rename = "tempB")]
    pub best: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerGoldstarMatch {
    /// Always empty — link to match history via `start_time`.
    pub id: String,
    /// Match start time, epoch milliseconds.
    #[serde(rename = "tempG")]
    pub start_time: i64,
    /// Keyed by player UUID.
    #[serde(rename = "tempP", default)]
    pub players: HashMap<String, PlayerGoldstarMatchPlayer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerGoldstarMatchPlayer {
    /// Keyed by goldstar UUID.
    #[serde(rename = "tempA", default)]
    pub goldstars: HashMap<String, PlayerGoldstarMatchStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerGoldstarMatchStat {
    pub id: String,
    /// Value in that match (float32 on the wire — round for display).
    #[serde(rename = "tempV")]
    pub value: f64,
    /// Whether this value is an act record.
    #[serde(rename = "tempB")]
    pub is_act_record: bool,
}
