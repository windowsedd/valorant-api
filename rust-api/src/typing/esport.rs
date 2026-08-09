//! Port of the shapes referenced by `EsportsNamespace` in `src/core/api.ts` (`src/types/riot.ts`).
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsMatchesBody {
    pub MATCHIDS: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsMatchesResponse {
    pub Matches: Vec<EsportsMatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsMatch {
    pub ID: String,
    pub LeagueID: String,
    pub TournamentID: String,
    pub StageID: String,
    pub StageName: String,
    pub StructuralID: String,
    pub StartTime: String,
    pub State: String,
    #[serde(default)]
    pub Destinations: HashMap<String, EsportsDestination>,
    #[serde(default)]
    pub MatchTeams: Vec<EsportsMatchTeam>,
    #[serde(default)]
    pub Streams: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsDestination {
    pub StructuralID: String,
    #[serde(rename = "Type")]
    pub kind: String,
    pub Slot: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsMatchTeam {
    pub TeamID: String,
    pub OriginStructuralID: String,
    pub OriginType: String,
    pub OriginSlot: i64,
    pub Result: String,
    pub GameWins: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsUpcomingMatchesResponse {
    #[serde(default)]
    pub Leagues: Vec<EsportsLeague>,
    #[serde(default)]
    pub Tournaments: Vec<EsportsTournament>,
    #[serde(default)]
    pub Teams: Vec<EsportsTeam>,
    #[serde(default)]
    pub Seasons: Option<serde_json::Value>,
    #[serde(default)]
    pub Splits: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsLeague {
    pub ID: String,
    pub Name: String,
    pub ImageURL: String,
    #[serde(default)]
    pub TournamentIDs: Vec<String>,
    #[serde(default)]
    pub TeamIDs: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsTournament {
    pub ID: String,
    pub Name: String,
    pub LeagueID: String,
    pub LeagueName: String,
    pub StartTime: String,
    pub EndTime: String,
    #[serde(default)]
    pub StageIDs: Vec<String>,
    #[serde(default)]
    pub TeamIDs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EsportsTeam {
    pub ID: String,
    pub Name: String,
    pub Code: String,
    pub BaseImageURL: String,
    pub HighResImageURL: String,
    pub LowResImageURL: String,
    pub HomeLeagueID: String,
    #[serde(default)]
    pub TeamMemberIDs: Option<Vec<String>>,
    #[serde(default)]
    pub BundleID: Option<String>,
    #[serde(default)]
    pub BundleDataAssetID: Option<String>,
    #[serde(default)]
    pub DataAssetID: Option<String>,
}
