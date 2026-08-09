//! Port of `FetchContentResponse`/`ConfigResponse` (src/types/riot.ts), used by top-level
//! `Api::get_content`/`Api::get_config`.
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FetchContentResponse {
    #[serde(default)]
    pub DisabledIDs: Vec<serde_json::Value>,
    pub Seasons: Vec<ContentSeason>,
    pub Events: Vec<ContentEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentSeason {
    pub ID: String,
    pub Name: String,
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub StartTime: String,
    pub EndTime: String,
    pub IsActive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentEvent {
    pub ID: String,
    pub Name: String,
    pub StartTime: String,
    pub EndTime: String,
    pub IsActive: bool,
}

/// `ConfigResponse`. `Collapsed` has ~100 fixed keys in TS (a mix of SCREAMING_SNAKE,
/// dotted.lower.case, and PascalCase) all mapping to string values — modeled as an open map
/// rather than a rigid struct since Riot adds/removes keys across patches and every value is a
/// plain string regardless of key shape.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigResponse {
    pub LastApplication: String,
    #[serde(default)]
    pub Collapsed: HashMap<String, String>,
}
