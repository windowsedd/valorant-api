//! Port of the shapes referenced by `PlayerNamespace` in `src/core/api.ts`.
//!
//! Field names intentionally match Riot's PascalCase wire format verbatim (including irregular
//! acronyms like `AFKPenalty`/`XPDelta`) rather than being renamed to snake_case + `#[serde(rename)]`
//! per field — with ~150 fields across this crate's typing modules, exact-name fidelity is less
//! error-prone than hand-writing renames for every acronym exception.
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// `PlayerMMRResponse` (src/types/riot.ts) — PascalCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerMmrResponse {
    pub Version: i64,
    pub Subject: String,
    pub NewPlayerExperienceFinished: bool,
    /// `QueueSkills`'s per-queue seasonal breakdown is deep and Riot-internal; kept as raw JSON
    /// rather than fully modeled (matches this crate's "don't invent structure" rule for
    /// passthrough-shaped TS fields).
    pub QueueSkills: serde_json::Value,
    pub LatestCompetitiveUpdate: CompetitiveUpdate,
    pub IsLeaderboardAnonymized: bool,
    pub IsActRankBadgeHidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompetitiveUpdate {
    pub MatchID: String,
    pub MapID: String,
    pub SeasonID: String,
    pub MatchStartTime: i64,
    pub TierAfterUpdate: i32,
    pub TierBeforeUpdate: i32,
    pub RankedRatingAfterUpdate: i64,
    pub RankedRatingBeforeUpdate: i64,
    pub RankedRatingEarned: i64,
    pub RankedRatingPerformanceBonus: i64,
    pub CompetitiveMovement: String,
    pub AFKPenalty: i64,
}

/// `CompetitiveUpdatesResponse` (src/types/riot.ts) — used by `matches.get_competitive_history`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompetitiveUpdatesResponse {
    pub Version: i64,
    pub Subject: String,
    pub Matches: Vec<CompetitiveUpdate>,
}

/// `PlayerLoadoutResponse` (src/types/riot.ts) — PascalCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerLoadoutResponse {
    pub Subject: String,
    pub Version: i64,
    pub Guns: Vec<GunLoadout>,
    pub ActiveExpressions: Vec<ActiveExpression>,
    pub DynamicOptions: serde_json::Value,
    pub Identity: LoadoutIdentity,
    pub Incognito: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GunLoadout {
    pub ID: String,
    #[serde(default)]
    pub CharmInstanceID: Option<String>,
    #[serde(default)]
    pub CharmID: Option<String>,
    #[serde(default)]
    pub CharmLevelID: Option<String>,
    pub SkinID: String,
    pub SkinLevelID: String,
    pub ChromaID: String,
    #[serde(default)]
    pub Attachments: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveExpression {
    pub TypeID: String,
    pub AssetID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadoutIdentity {
    pub PlayerCardID: String,
    pub PlayerTitleID: String,
    pub AccountLevel: i64,
    pub PreferredLevelBorderID: String,
    pub HideAccountLevel: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpraySelection {
    pub SocketID: String,
    pub SprayID: String,
    pub LevelID: Option<String>,
}

/// Body for `player.set_loadout` / `SetPlayerLoadoutBody` (src/types/riot.ts).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetPlayerLoadoutBody {
    pub Guns: Vec<GunLoadout>,
    pub Sprays: Vec<SetLoadoutSpray>,
    pub Identity: LoadoutIdentity,
    pub Incognito: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetLoadoutSpray {
    pub EquipSlotID: String,
    pub SprayID: String,
    pub SprayLevelID: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetPlayerLoadoutResponse {
    pub Subject: String,
    pub Version: i64,
    pub Guns: Vec<GunLoadout>,
    pub Sprays: Vec<SetLoadoutSpray>,
    pub Identity: LoadoutIdentity,
    pub Incognito: bool,
}

/// `getPlayerSettings` (src/types/riot.ts) — camelCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetPlayerSettings {
    #[serde(rename = "type")]
    pub kind: String,
    pub data: String,
    pub modified: i64,
}

/// `AccountXPResponse` (src/types/riot.ts) — PascalCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountXpResponse {
    pub Version: i64,
    pub Subject: String,
    pub Progress: XpProgress,
    pub History: Vec<XpHistoryEntry>,
    pub LastTimeGrantedFirstWin: String,
    pub NextTimeFirstWinAvailable: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XpProgress {
    pub Level: i64,
    pub XP: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XpHistoryEntry {
    pub ID: String,
    pub MatchStart: String,
    pub StartProgress: XpProgress,
    pub EndProgress: XpProgress,
    pub XPDelta: i64,
    pub XPSources: Vec<XpSource>,
    #[serde(default)]
    pub XPMultipliers: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XpSource {
    pub ID: String,
    pub Amount: i64,
}

/// `getSessionResponse` (src/types/riot.ts) — camelCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetSessionResponse {
    pub subject: String,
    pub cxn_state: String,
    pub cxn_close_reason: Option<String>,
    pub client_id: String,
    pub client_version: String,
    pub loop_state: String,
    pub loop_state_metadata: Option<String>,
    pub version: i64,
    pub last_heartbeat_time: String,
    pub expired_time: Option<String>,
    pub heartbeat_interval_millis: i64,
    pub playtime_notification: Option<String>,
    pub playtime_minutes: Option<i64>,
    pub is_restricted: bool,
    pub userinfo_valid_time: Option<String>,
    pub restriction_type: Option<String>,
    pub client_platform_info: ClientPlatformInfo,
    pub connection_time: String,
    pub should_force_invalidate: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientPlatformInfo {
    pub platform_type: String,
    pub platform_os: String,
    pub platform_os_version: String,
    pub platform_chipset: String,
    #[serde(default)]
    pub platform_device: Option<String>,
}

/// `getPlayersNameResponse` (src/types/riot.ts) — PascalCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPlayersNameResponse {
    pub DisplayName: String,
    pub Subject: String,
    pub GameName: String,
    pub TagLine: String,
}

/// `GetAliasResponse` (src/types/riot.ts) — the response is a JSON array of these.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAliasResponse {
    pub puuid: String,
    pub alias: Alias,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alias {
    pub game_name: String,
    pub tag_line: String,
}

/// `ContractsResponse` (src/types/riot.ts) — PascalCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractsResponse {
    pub Version: i64,
    pub Subject: String,
    pub Contracts: Vec<Contract>,
    /// Deep, Riot-internal nested structure (XPGrants/RewardGrants/MissionDeltas/ContractDeltas) —
    /// kept as raw JSON rather than fully modeled.
    pub ProcessedMatches: serde_json::Value,
    pub ActiveSpecialContract: String,
    pub Missions: Vec<Mission>,
    pub MissionMetadata: MissionMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contract {
    pub ContractDefinitionID: String,
    pub ContractProgression: ContractProgression,
    pub ProgressionLevelReached: i64,
    pub ProgressionTowardsNextLevel: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractProgression {
    pub TotalProgressionEarned: i64,
    pub TotalProgressionEarnedVersion: i64,
    #[serde(default)]
    pub HighestRewardedLevel: HashMap<String, RewardedLevel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardedLevel {
    pub Amount: i64,
    pub Version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mission {
    pub ID: String,
    #[serde(default)]
    pub Objectives: HashMap<String, i64>,
    pub Complete: bool,
    pub ExpirationTime: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionMetadata {
    pub NPECompleted: bool,
    pub WeeklyCheckpoint: String,
    pub WeeklyRefillTime: String,
}
