//! Port of the shapes referenced by `MatchesNamespace` in `src/core/api.ts`
//! (`src/typing/match/type.ts`, camelCase; and the PascalCase `LeaderboardResponse` from
//! `src/types/riot.ts`, whose fields mix PascalCase and camelCase verbatim on the wire).
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchReplayInfoType {
    #[serde(rename = "SUMMARY")]
    Summary,
    #[serde(rename = "REPLAY")]
    Replay,
}

impl MatchReplayInfoType {
    pub fn as_str(self) -> &'static str {
        match self {
            MatchReplayInfoType::Summary => "SUMMARY",
            MatchReplayInfoType::Replay => "REPLAY",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchReplayInfoResponse {
    pub total: i64,
    pub match_file_urls_map: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailsResponse {
    pub match_info: MatchInfo,
    pub players: Vec<MatchDetailsPlayer>,
    pub coaches: Vec<MatchCoach>,
    pub teams: Vec<MatchDetailsTeam>,
    pub round_results: Vec<MatchDetailsRoundResult>,
    pub kills: Vec<MatchDetailsKill>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchInfo {
    pub match_id: String,
    pub map_id: String,
    pub game_pod_id: String,
    pub game_loop_zone: Option<String>,
    pub game_server_address: Option<String>,
    pub game_version: String,
    pub game_length_millis: i64,
    pub game_start_millis: i64,
    pub provisioning_flow_id: String,
    pub is_completed: bool,
    pub custom_game_name: Option<String>,
    pub force_post_processing: Option<bool>,
    pub queue_id: String,
    pub game_mode: String,
    pub is_ranked: bool,
    pub is_match_sampled: Option<bool>,
    pub season_id: String,
    pub completion_state: Option<String>,
    pub platform_type: Option<String>,
    #[serde(default)]
    pub party_rr_penalties: HashMap<String, f64>,
    pub should_match_disable_penalties: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchCoach {
    pub subject: String,
    pub team_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailsTeam {
    pub team_id: String,
    pub won: bool,
    pub rounds_played: i64,
    pub rounds_won: i64,
    #[serde(default)]
    pub num_points: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailsPlayer {
    pub subject: String,
    pub game_name: Option<String>,
    pub tag_line: Option<String>,
    pub platform_info: PlatformInfo,
    pub team_id: String,
    pub party_id: String,
    pub character_id: String,
    pub stats: MatchDetailsPlayerStats,
    #[serde(default)]
    pub round_damage: Option<Vec<RoundDamage>>,
    pub competitive_tier: i64,
    pub is_observer: bool,
    pub player_card: String,
    pub player_title: String,
    pub preferred_level_border: Option<String>,
    pub account_level: i64,
    pub session_playtime_minutes: Option<i64>,
    pub behavior_factors: Option<BehaviorFactors>,
    #[serde(default)]
    pub new_player_experience_details: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInfo {
    pub platform_type: String,
    pub platform_os: String,
    pub platform_os_version: String,
    pub platform_chipset: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailsPlayerStats {
    pub subject: String,
    pub kills: i64,
    pub deaths: i64,
    pub assists: i64,
    pub rounds_played: i64,
    pub score: i64,
    pub playtime_millis: i64,
    pub ability_casts: Option<AbilityCasts>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilityCasts {
    pub grenade_casts: i64,
    pub ability1_casts: i64,
    pub ability2_casts: i64,
    pub ultimate_casts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundDamage {
    pub round: i64,
    pub receiver: String,
    pub damage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BehaviorFactors {
    #[serde(default)]
    pub afk_rounds: Option<f64>,
    #[serde(default)]
    pub collisions: Option<f64>,
    #[serde(default)]
    pub damage_participation_outgoing: Option<f64>,
    #[serde(default)]
    pub friendly_fire_incoming: Option<f64>,
    #[serde(default)]
    pub friendly_fire_outgoing: Option<f64>,
    #[serde(default)]
    pub mouse_movement: Option<f64>,
    #[serde(default)]
    pub stayed_in_spawn_rounds: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailsKill {
    pub time_since_game_start_millis: i64,
    pub time_since_round_start_millis: i64,
    pub killer: String,
    pub victim: String,
    pub victim_location: Location,
    pub assistants: Vec<String>,
    pub player_locations: Vec<PlayerLocation>,
    pub finishing_damage: FinishingDamage,
    pub round: i64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Location {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerLocation {
    pub subject: String,
    pub view_radians: f64,
    pub location: Location,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinishingDamage {
    pub damage_type: String,
    pub damage_item: String,
    pub is_secondary_fire_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailsRoundResult {
    pub round_num: i64,
    pub round_result: String,
    pub round_ceremony: String,
    pub winning_team: String,
    pub bomb_planter: Option<String>,
    pub bomb_defuser: Option<String>,
    pub plant_round_time: i64,
    #[serde(default)]
    pub plant_player_locations: Option<serde_json::Value>,
    pub plant_location: Option<Location>,
    pub plant_site: Option<String>,
    pub defuse_round_time: i64,
    #[serde(default)]
    pub defuse_player_locations: Option<serde_json::Value>,
    pub defuse_location: Option<Location>,
    pub player_stats: Vec<RoundPlayerStats>,
    pub round_result_code: String,
    #[serde(default)]
    pub player_economies: Option<serde_json::Value>,
    #[serde(default)]
    pub player_scores: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundPlayerStats {
    pub subject: String,
    pub kills: Vec<MatchDetailsKill>,
    pub damage: Vec<RoundPlayerDamage>,
    pub score: i64,
    pub economy: RoundEconomy,
    pub ability: RoundAbility,
    pub was_afk: bool,
    pub was_penalized: bool,
    pub stayed_in_spawn: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundPlayerDamage {
    pub receiver: String,
    pub damage: f64,
    pub legshots: i64,
    pub bodyshots: i64,
    pub headshots: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundEconomy {
    pub loadout_value: i64,
    pub weapon: Option<String>,
    pub armor: Option<String>,
    pub remaining: i64,
    pub spent: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundAbility {
    #[serde(default)]
    pub grenade_effects: Option<serde_json::Value>,
    #[serde(default)]
    pub ability1_effects: Option<serde_json::Value>,
    #[serde(default)]
    pub ability2_effects: Option<serde_json::Value>,
    #[serde(default)]
    pub ultimate_effects: Option<serde_json::Value>,
}

/// `LeaderboardResponse` (src/types/riot.ts) — mixed casing: outer keys PascalCase, `Players[]`
/// entries camelCase.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardResponse {
    pub Deployment: String,
    pub QueueID: String,
    pub SeasonID: String,
    pub Players: Vec<LeaderboardPlayer>,
    pub totalPlayers: i64,
    pub immortalStartingPage: i64,
    pub immortalStartingIndex: i64,
    pub topTierRRThreshold: i64,
    #[serde(default)]
    pub tierDetails: HashMap<String, TierDetail>,
    pub startIndex: i64,
    pub query: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardPlayer {
    pub PlayerCardID: String,
    pub TitleID: String,
    pub IsBanned: bool,
    pub IsAnonymized: bool,
    pub puuid: String,
    pub gameName: String,
    pub tagLine: String,
    pub leaderboardRank: i64,
    pub rankedRating: i64,
    pub numberOfWins: i64,
    pub competitiveTier: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierDetail {
    pub rankedRatingThreshold: i64,
    pub startingPage: i64,
    pub startingIndex: i64,
}
