//! Port of the shapes referenced by `PregameNamespace` in `src/core/api.ts` (`src/types/riot.ts`).
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PregamePlayerResponse {
    pub Subject: String,
    pub MatchID: String,
    pub Version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PregameMatchResponse {
    pub ID: String,
    pub Version: i64,
    pub Teams: Vec<PregameTeam>,
    #[serde(default)]
    pub AllyTeam: Option<PregameTeam>,
    #[serde(default)]
    pub EnemyTeam: Option<PregameTeam>,
    #[serde(default)]
    pub ObserverSubjects: Vec<serde_json::Value>,
    #[serde(default)]
    pub MatchCoaches: Vec<serde_json::Value>,
    pub EnemyTeamSize: i64,
    pub EnemyTeamLockCount: i64,
    pub PregameState: String,
    pub LastUpdated: String,
    pub MapID: String,
    #[serde(default)]
    pub MapSelectPool: Vec<serde_json::Value>,
    #[serde(default)]
    pub BannedMapIDs: Vec<serde_json::Value>,
    #[serde(default)]
    pub MapSelectSteps: Vec<serde_json::Value>,
    pub MapSelectStep: i64,
    pub Team1: String,
    pub GamePodID: String,
    pub Mode: String,
    pub VoiceSessionID: String,
    pub MUCName: String,
    pub TeamMatchToken: String,
    pub QueueID: String,
    pub ProvisioningFlowID: String,
    pub IsRanked: bool,
    pub PhaseTimeRemainingNS: i64,
    pub StepTimeRemainingNS: i64,
    #[serde(default)]
    pub altModesFlagADA: Option<bool>,
    #[serde(default)]
    pub TournamentMetadata: Option<serde_json::Value>,
    #[serde(default)]
    pub RosterMetadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PregameTeam {
    pub TeamID: String,
    pub Players: Vec<PregameMatchPlayer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PregameMatchPlayer {
    pub Subject: String,
    pub CharacterID: String,
    pub CharacterSelectionState: String,
    pub PregamePlayerState: String,
    pub CompetitiveTier: i32,
    #[serde(default)]
    pub PlayerIdentity: Option<serde_json::Value>,
    #[serde(default)]
    pub SeasonalBadgeInfo: Option<serde_json::Value>,
    pub IsCaptain: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadoutItemSocket {
    pub ID: String,
    pub Item: LoadoutItemRef,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadoutItemRef {
    pub ID: String,
    pub TypeID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadoutItem {
    pub ID: String,
    pub TypeID: String,
    #[serde(default)]
    pub Sockets: HashMap<String, LoadoutItemSocket>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpraySelections {
    #[serde(default)]
    pub SpraySelections: Vec<crate::typing::player::SpraySelection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AesSelection {
    pub TypeID: String,
    pub AssetID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpressionSelections {
    #[serde(default)]
    pub AESSelections: Vec<AesSelection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchLoadout {
    pub Subject: String,
    pub Sprays: SpraySelections,
    pub Expressions: ExpressionSelections,
    #[serde(default)]
    pub Items: HashMap<String, LoadoutItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PregameLoadoutsResponse {
    pub Loadouts: Vec<MatchLoadout>,
    pub LoadoutsValid: bool,
}
