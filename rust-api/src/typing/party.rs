//! Port of the shapes referenced by `PartyNamespace` in `src/core/api.ts`
//! (`src/typing/party/type.ts` — the versions actually imported by `api.ts`, PascalCase).
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformInfo {
    pub platformType: String,
    pub platformOS: String,
    pub platformOSVersion: String,
    pub platformChipset: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartyPlayerResponse {
    pub Subject: String,
    pub Version: i64,
    pub CurrentPartyID: String,
    #[serde(default)]
    pub Invites: Option<serde_json::Value>,
    #[serde(default)]
    pub Requests: Vec<PartyRequest>,
    pub PlatformInfo: PlatformInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartyRequest {
    pub ID: String,
    pub PartyID: String,
    pub RequestedBySubject: String,
    pub Subjects: Vec<String>,
    pub CreatedAt: String,
    pub RefreshedAt: String,
    pub ExpiresIn: i64,
}

/// `PartyResponse`. `Members[].PlayerIdentity`/`SeasonalBadgeInfo`, `CustomGameData.Membership`,
/// and `ErrorNotification` are Riot-internal nested shapes with many optional/nullable fields —
/// kept as raw JSON where the exact shape doesn't matter for typical consumers; the
/// commonly-read fields (`Subject`, `State`, `Accessibility`, `CustomGameData.Settings`,
/// `MatchmakingData`) are fully typed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartyResponse {
    pub ID: String,
    pub MUCName: String,
    pub VoiceRoomID: String,
    pub ClientVersion: String,
    pub Version: i64,
    pub Members: Vec<PartyMember>,
    pub State: String,
    pub PreviousState: Option<String>,
    pub StateTransitionReason: Option<String>,
    pub Accessibility: String,
    pub CustomGameData: CustomGameData,
    pub MatchmakingData: MatchmakingData,
    #[serde(default)]
    pub Invites: Option<serde_json::Value>,
    #[serde(default)]
    pub Requests: Vec<serde_json::Value>,
    pub QueueEntryTime: String,
    #[serde(default)]
    pub ErrorNotification: Option<serde_json::Value>,
    pub RestrictedSeconds: i64,
    #[serde(default)]
    pub EligibleQueues: Vec<String>,
    #[serde(default)]
    pub QueueIneligibilities: Vec<String>,
    pub CheatData: CheatData,
    #[serde(default)]
    pub XPBonuses: Vec<serde_json::Value>,
    pub InviteCode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartyMember {
    pub Subject: String,
    #[serde(default)]
    pub CompetitiveTier: Option<i32>,
    #[serde(default)]
    pub PlayerIdentity: Option<serde_json::Value>,
    #[serde(default)]
    pub SeasonalBadgeInfo: Option<serde_json::Value>,
    #[serde(default)]
    pub IsOwner: Option<bool>,
    #[serde(default)]
    pub QueueEligibleRemainingAccountLevels: Option<i64>,
    #[serde(default)]
    pub Pings: Vec<serde_json::Value>,
    pub IsReady: bool,
    pub IsModerator: bool,
    pub UseBroadcastHUD: bool,
    pub PlatformType: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomGameData {
    pub Settings: CustomGameSettings,
    #[serde(default)]
    pub Membership: Option<serde_json::Value>,
    pub MaxPartySize: i64,
    pub AutobalanceEnabled: bool,
    pub AutobalanceMinPlayers: i64,
    pub HasRecoveryData: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomGameSettings {
    pub Map: String,
    pub Mode: String,
    pub UseBots: bool,
    pub GamePod: String,
    #[serde(default)]
    pub GameRules: Option<GameRules>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameRules {
    #[serde(default)]
    pub AllowGameModifiers: Option<String>,
    #[serde(default)]
    pub PlayOutAllRounds: Option<String>,
    #[serde(default)]
    pub SkipMatchHistory: Option<String>,
    #[serde(default)]
    pub TournamentMode: Option<String>,
    #[serde(default)]
    pub IsOvertimeWinByTwo: Option<String>,
}

/// Body for `party.set_custom_game_settings` / `customgame.set_settings`.
pub type SetCustomGameSettingsBody = CustomGameSettings;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchmakingData {
    pub QueueID: String,
    #[serde(default)]
    pub PreferredGamePods: Vec<String>,
    pub SkillDisparityRRPenalty: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheatData {
    pub GamePodOverride: String,
    pub ForcePostGameProcessing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartyTokenResponse {
    pub Token: String,
    pub Room: String,
}

/// `gameType` for `party().start_solo_experience`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoloExperienceGameType {
    BotTrainingMatch,
    ShootingRange,
    NewPlayerExperience,
    WatchReplay,
    ReplayNewPlayerExperience,
}

/// Team slot for `customgame().set_team`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CustomGameTeam {
    /// Attackers.
    TeamOne,
    /// Defenders.
    TeamTwo,
    TeamSpectate,
    TeamOneCoaches,
    TeamTwoCoaches,
}

impl CustomGameTeam {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TeamOne => "TeamOne",
            Self::TeamTwo => "TeamTwo",
            Self::TeamSpectate => "TeamSpectate",
            Self::TeamOneCoaches => "TeamOneCoaches",
            Self::TeamTwoCoaches => "TeamTwoCoaches",
        }
    }
}
