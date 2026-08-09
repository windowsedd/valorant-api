//! Per-domain namespace structs, one file per `*Namespace` class in `src/core/api.ts`.

mod auth;
mod coregame;
mod customgame;
mod esport;
mod matches;
mod party;
mod player;
mod pregame;
mod premier;
mod qrcode;
mod restrictions;
mod store;

pub use auth::AuthNamespace;
pub use coregame::CoreGameNamespace;
pub use customgame::CustomGameNamespace;
pub use esport::EsportsNamespace;
pub use matches::MatchesNamespace;
pub use party::{PartyAccessibility, PartyNamespace};
pub use player::PlayerNamespace;
pub use pregame::PregameNamespace;
pub use premier::PremierNamespace;
pub use qrcode::QrCodeNamespace;
pub use restrictions::RestrictionsNamespace;
pub use store::StoreNamespace;
