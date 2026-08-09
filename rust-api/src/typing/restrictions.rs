//! Port of `src/typing/restrictions/type.ts` — the fuller shapes actually imported by
//! `api.ts` for `RestrictionsNamespace`/`player.get_penalties` (PascalCase throughout). Note:
//! `src/types/riot.ts` also defines a stripped-down duplicate `PenaltiesResponse` that `api.ts`
//! does NOT use — this module models the one that is actually used.
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PenaltiesResponse {
    pub Subject: String,
    pub Penalties: Vec<Penalty>,
    pub Infractions: Vec<PenaltyInfraction>,
    pub Version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Penalty {
    pub ID: String,
    pub IssuingGameStartUnixMillis: i64,
    pub IssuingMatchID: String,
    pub Expiry: String,
    pub GamesRemaining: i64,
    pub ApplyToAllPlatforms: bool,
    #[serde(default)]
    pub ApplyToPlatforms: Vec<String>,
    #[serde(default)]
    pub ApplyToPlatformGroups: Vec<String>,
    pub InfractionID: String,
    pub Origin: String,
    pub ForgivenessIneligible: bool,
    pub IsAutomatedDetection: bool,
    #[serde(default)]
    pub WarningEffect: Option<WarningEffect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarningEffect {
    pub WarningType: String,
    pub WarningTier: i32,
    pub ParentCentralRecordID: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PenaltyInfraction {
    pub ID: String,
    pub Name: String,
    pub RatingName: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerAvoidListResponse {
    pub Subject: String,
    #[serde(default)]
    pub AvoidList: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerInterventionsResponse {
    pub Subject: String,
    #[serde(default)]
    pub InterventionsByCategory: Vec<InterventionCategory>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterventionCategory {
    pub BehaviorCategory: String,
    pub BehaviorRatingName: String,
    pub LastRatingReduction: String,
    #[serde(default)]
    pub ActiveInterventions: Vec<ActiveIntervention>,
    #[serde(default)]
    pub NextInterventionNames: Vec<String>,
    #[serde(default)]
    pub AppliedInfractions: HashMap<String, AppliedInfractionEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveIntervention {
    pub InterventionName: String,
    pub Expiry: String,
    pub IssuingTime: String,
    pub OriginInfraction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedInfractionEntry {
    pub InfractionName: String,
    pub Severity: String,
    #[serde(default)]
    pub AppliedInterventions: Vec<ActiveIntervention>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerReportTokenResponse {
    pub Token: String,
}
