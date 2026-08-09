//! Unofficial Rust client for the VALORANT in-game APIs, the Riot XMPP social layer, local Riot
//! Client access, and vlr.gg esports data. Rust port of `@windowsed1225/valorant-api`.

pub mod error;
pub mod http;
pub mod item_type;
pub mod region;
pub mod typing;

#[cfg(feature = "rest")]
pub mod rest;

#[cfg(feature = "local")]
pub mod local;

#[cfg(feature = "xmpp")]
pub mod xmpp;

#[cfg(feature = "vlr")]
pub mod vlr;

pub use error::ValError;
pub use item_type::ItemType;
pub use region::Region;

#[cfg(feature = "rest")]
pub use rest::Api;

#[cfg(feature = "local")]
pub use local::LocalRiotClientApi;

#[cfg(feature = "xmpp")]
pub use xmpp::ValorantXmppClient;

#[cfg(feature = "vlr")]
pub use vlr::Vlr;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
