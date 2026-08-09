//! Riot XMPP social client — port of `src/xmpp/`. Covers friends, presence, match MUC chat, and
//! the auth strategies (token/cookie/QR/local) needed to obtain a chat session.

pub mod auth;
mod client;
mod content;
mod endpoints;
mod friends;
mod parsers;
mod presence;
mod transport;
mod xml_element;
mod xml_objects;

pub use client::{
    AccountInfo, MatchMessageOutput, MessageOutput, SendFriendRequestResponse, ValorantEvent,
    ValorantXmppClient, ValorantXmppConfig,
};
pub use content::{MapObject, Maps, QueueObject, Queues, Ranks};
pub use endpoints::{Endpoints, XmppRegionObject, XmppRegions};
pub use friends::Friend;
pub use parsers::{parse_jid, parse_last_online, Jid};
pub use presence::{
    format_presence, GamePresence, KeystonePresenceBuilder, PresenceBuilder, PresenceOutput,
    ValorantPresenceBuilder, ValorantPresenceObject, ValorantPresenceParsed,
};
pub use xml_element::XmlElement;
