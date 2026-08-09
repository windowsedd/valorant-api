//! Port of the shapes referenced by `CoreGameNamespace` in `src/core/api.ts` (`src/types/riot.ts`).
#![allow(non_snake_case)]

use crate::typing::pregame::{ExpressionSelections, LoadoutItem, SpraySelections};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreGamePlayerResponse {
    pub Subject: String,
    pub MatchID: String,
    pub Version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreGameMatchResponse {
    pub MatchID: String,
    pub Version: i64,
    pub State: String,
    pub MapID: String,
    pub ModeID: String,
    pub ProvisioningFlow: String,
    pub GamePodID: String,
    pub AllMUCName: String,
    pub TeamMUCName: String,
    pub TeamVoiceID: String,
    pub TeamMatchToken: String,
    pub IsReconnectable: bool,
    pub ConnectionDetails: ConnectionDetails,
    #[serde(default)]
    pub PostGameDetails: Option<serde_json::Value>,
    pub Players: Vec<CoreGameMatchPlayer>,
    #[serde(default)]
    pub MatchmakingData: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionDetails {
    pub GameServerHosts: Vec<String>,
    pub GameServerHost: String,
    pub GameServerPort: i32,
    pub GameServerObfuscatedIP: i64,
    pub GameClientHash: i64,
    pub PlayerKey: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreGameMatchPlayer {
    pub Subject: String,
    pub TeamID: String,
    pub CharacterID: String,
    #[serde(default)]
    pub PlayerIdentity: Option<serde_json::Value>,
    #[serde(default)]
    pub SeasonalBadgeInfo: Option<serde_json::Value>,
    pub IsCoach: bool,
    pub IsAssociated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreGameLoadout {
    pub CharacterID: String,
    pub Loadout: CoreGameLoadoutDetail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreGameLoadoutDetail {
    pub Subject: String,
    pub Sprays: SpraySelections,
    pub Expressions: ExpressionSelections,
    #[serde(default)]
    pub Items: HashMap<String, LoadoutItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreGameLoadoutsResponse {
    pub Loadouts: Vec<CoreGameLoadout>,
}
