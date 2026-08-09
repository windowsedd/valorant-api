//! Response/body types, ported per-domain from `src/types/riot.ts`, `src/types/api.ts`,
//! `src/types/valorant-api.ts`, and `src/typing/*/type.ts`.

pub mod auth;
pub mod config;
pub mod coregame;
pub mod customgame;
pub mod esport;
#[cfg(feature = "local")]
pub mod local;
pub mod matches;
pub mod party;
pub mod player;
pub mod pregame;
pub mod premier;
pub mod restrictions;
pub mod store;
pub mod version;
