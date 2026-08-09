//! Port of the shapes referenced by `PremierNamespace` in `src/core/api.ts` (`src/types/riot.ts`).
//! Casing is inconsistent in the source Riot API itself: most Premier endpoints are camelCase,
//! but `PremierSeasonsResponse`'s wrapper and its nested `PremierSeason` fields are PascalCase
//! (with a camelCase `Conferences[]` pocket inside) — each struct below is annotated per its own
//! observed convention rather than a single blanket rule.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierEligibilityResponse {
    pub subject: String,
    pub account_verification_status: bool,
    pub ranked_placement_completion_status: bool,
    pub match_limit_reached: bool,
    pub is_on_provided_roster: bool,
    #[serde(default)]
    pub player_restrictions: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierPlayerCrestsResponse {
    pub puuid: String,
    pub contender_eligibility_expiry: String,
    #[serde(default)]
    pub seasons: HashMap<String, PremierPlayerCrestSeason>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierPlayerCrestSeason {
    pub season_id: String,
    pub roster_id: String,
    pub roster_name: String,
    pub roster_tag: String,
    pub conference: String,
    pub division: i32,
    pub points: i64,
    pub crest: String,
    pub championship_point_requirement: i64,
    #[serde(default)]
    pub games_played_by_event_type: HashMap<String, i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierPlayerResponse {
    pub puuid: String,
    pub roster_id: String,
    #[serde(default)]
    pub invites: Vec<serde_json::Value>,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRosterMatchHistoryResponse {
    pub id: String,
    #[serde(default)]
    pub league_match_history: Vec<LeagueMatchHistoryEntry>,
    #[serde(default)]
    pub tournament_match_history: Vec<TournamentMatchHistoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeagueMatchHistoryEntry {
    pub match_id: String,
    pub league_points_before: i64,
    pub league_points_after: i64,
    pub league_points_earned: i64,
    pub start_time: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TournamentMatchHistoryEntry {
    pub tournament_id: String,
    pub final_placement: i64,
    pub final_placement_league_points_bonus: i64,
    pub league_points_before: i64,
    pub league_points_after: i64,
    pub league_points_earned: i64,
    pub start_time: i64,
    #[serde(default)]
    pub match_entries: HashMap<String, i64>,
    #[serde(default)]
    pub tournament_match_data: HashMap<String, TournamentMatchData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TournamentMatchData {
    pub points: i64,
    pub round_number: i64,
    pub total_rounds: i64,
    pub bracket_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRosterCustomization {
    pub icon: String,
    pub primary_color: String,
    pub secondary_color: String,
    pub tertiary_color: String,
}

pub type SetPremierRosterCustomizationBody = PremierRosterCustomization;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRosterResponse {
    pub roster_id: String,
    pub affinity: String,
    pub name: String,
    pub tag: String,
    pub customization: PremierRosterCustomization,
    #[serde(default)]
    pub members: Vec<PremierRosterMember>,
    #[serde(default)]
    pub invites: Vec<serde_json::Value>,
    #[serde(default)]
    pub locks: Vec<serde_json::Value>,
    pub season: PremierRosterSeason,
    pub minimum_required_members_for_enrollment: i64,
    pub matches_since_reset: i64,
    pub tournaments_since_reset: i64,
    pub version: PremierRosterVersion,
    pub updated_at: i64,
    pub created_at: i64,
    #[serde(default)]
    pub seasonal_info_by_season_id: HashMap<String, PremierRosterSeason>,
    pub prestige: PremierRosterPrestige,
}

/// `PremierRosterPublicInfoResponse` is a type alias for `PremierRosterResponse` in TS.
pub type PremierRosterPublicInfoResponse = PremierRosterResponse;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRosterMember {
    pub puuid: String,
    pub role: String,
    pub role_id: i64,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRosterSeason {
    pub id: String,
    pub is_enrolled: bool,
    pub conference: String,
    pub division: i32,
    pub is_provisional_division: bool,
    pub promotion_applied: bool,
    pub points: i64,
    pub wins: i64,
    pub games_played: i64,
    pub season_match_round_wins: i64,
    pub season_match_rounds_played: i64,
    pub crest: String,
    pub has_earned_promotion_for_next_season: bool,
    pub has_earned_prestige: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRosterVersion {
    pub social_version: i64,
    pub premier_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRosterPrestige {
    pub earned_prestige: bool,
    pub plating: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierConferenceEntry {
    pub id: String,
    pub key: String,
    pub is_super: bool,
    #[serde(default)]
    pub game_pods: Vec<String>,
    pub timezone: String,
    #[serde(default)]
    pub super_conference: Option<String>,
    pub leaderboard_playoff_qualification_date_time: String,
    pub leaderboard_promotion_finalization_date_time: String,
}

/// `PremierConferencesResponse` — PascalCase wrapper key, camelCase entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct PremierConferencesResponse {
    pub PremierConferences: Vec<PremierConferenceEntry>,
}

/// `PremierSeasonsResponse` and its nested `PremierSeason` — PascalCase throughout, except for a
/// camelCase `Conferences[]` pocket. Deep fields with no fixed schema
/// (`EventPresets`/`DivisionThresholds`/`*Rewards`) are kept as raw JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct PremierSeasonsResponse {
    pub PremierSeasons: Vec<PremierSeason>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct PremierSeason {
    pub ID: String,
    pub Name: String,
    pub CompetitiveSeasonID: String,
    pub PreviousPremierSeasonID: Option<String>,
    pub NextPremierSeasonID: Option<String>,
    pub IsActive: bool,
    pub StartTime: String,
    pub EndTime: String,
    #[serde(default)]
    pub Events: Vec<PremierSeasonEvent>,
    #[serde(default)]
    pub ScheduledEvents: Vec<serde_json::Value>,
    #[serde(default)]
    pub Conferences: Vec<PremierConferenceEntry>,
    #[serde(default)]
    pub Divisions: Vec<PremierDivision>,
    #[serde(default)]
    pub DivisionThresholds: Vec<serde_json::Value>,
    #[serde(default)]
    pub EventPresets: HashMap<String, serde_json::Value>,
    pub FlawlessPointRequirement: i64,
    pub ChampionshipPointRequirement: i64,
    pub ChampionshipEventID: String,
    pub EnrollmentPhaseStartDateTime: String,
    pub EnrollmentPhaseEndDateTime: String,
    pub LeaderboardPlayoffQualificationDateTime: String,
    pub LeaderboardPromotionFinalizationDateTime: String,
    pub LeaderboardFinalizationDateTime: String,
    pub ContenderEligibilityExpiryDateTime: String,
    pub StageLockTime: String,
    #[serde(default)]
    pub ParticipationRewardsActIDs: Vec<String>,
    #[serde(default)]
    pub ParticipationRewards: Option<serde_json::Value>,
    #[serde(default)]
    pub TournamentWinnerRewards: Option<serde_json::Value>,
    #[serde(default)]
    pub DivisionWinnerRewards: Option<serde_json::Value>,
}

/// `PremierSeasonActiveResponse` is a type alias for `PremierSeason` in TS.
pub type PremierSeasonActiveResponse = PremierSeason;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct PremierSeasonEvent {
    pub ID: String,
    #[serde(rename = "Type")]
    pub kind: String,
    pub StartDateTime: String,
    pub EndDateTime: String,
    #[serde(default)]
    pub SchedulePerConference: Option<serde_json::Value>,
    pub MapSelectionStrategy: String,
    #[serde(default)]
    pub MapPoolMapIDs: Vec<String>,
    pub PointsRequiredToParticipate: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(non_snake_case)]
pub struct PremierDivision {
    pub Division: i32,
    pub DivisionName: String,
    pub DivisionGroup: String,
    pub EventPresetName: String,
}
