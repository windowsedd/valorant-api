//! Port of the shapes referenced by `CustomGameNamespace` in `src/core/api.ts` (`src/types/riot.ts`).
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomGameConfigsResponse {
    pub Enabled: bool,
    #[serde(default)]
    pub EnabledMaps: Vec<String>,
    #[serde(default)]
    pub EnabledModes: Vec<String>,
    pub Queues: Vec<CustomGameQueue>,
    #[serde(default)]
    pub GamePodPingServiceInfo: HashMap<String, GamePodPingInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomGameQueue {
    pub QueueID: String,
    pub Enabled: bool,
    pub TeamSize: i64,
    pub NumTeams: i64,
    pub MaxPartySize: i64,
    pub MinPartySize: i64,
    #[serde(default)]
    pub InvalidPartySizes: Vec<i64>,
    pub Mode: String,
    pub IsRanked: bool,
    pub IsTournament: bool,
    pub IsPatient: bool,
    pub Priority: i64,
    #[serde(default)]
    pub MapWeights: Vec<String>,
    #[serde(default)]
    pub MapPool: Vec<String>,
    #[serde(default)]
    pub GameRules: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GamePodPingInfo {
    pub SecurityHash: i64,
    pub ObfuscatedIP: i64,
    pub PingProxyAddress: String,
    #[serde(default)]
    pub PingProxyAddresses: Vec<String>,
}
