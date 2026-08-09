//! Port of `src/xmpp/client/xml-objects.ts` — stanza builders, one function per TS export,
//! returning [`XmlElement`] instead of a plain-object-with-`@_attr` literal.

use crate::xmpp::endpoints::XmppRegionObject;
use crate::xmpp::xml_element::XmlElement;
use std::time::{SystemTime, UNIX_EPOCH};

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// The raw stream-open declaration. Kept as a template string in TS too (its comment notes the
/// XML builder can't produce it due to how it handles non-empty unpaired nodes); collapse
/// whitespace runs to a single space to match TS's `.replace(/\s\s+/gi, '')` cleanup at the call
/// site.
pub fn xml_declaration(region: &XmppRegionObject) -> String {
    format!(
        r#"<?xml version="1.0"?><stream:stream to="{}.pvp.net" version="1.0" xmlns:stream="http://etherx.jabber.org/streams">"#,
        region.domain
    )
}

pub fn mechanism(auth_token: &str, pas_token: &str) -> XmlElement {
    XmlElement::new("auth")
        .attr("mechanism", "X-Riot-RSO-PAS")
        .attr("xmlns", "urn:ietf:params:xml:ns:xmpp-sasl")
        .child(XmlElement::text_child("rso_token", auth_token))
        .child(XmlElement::text_child("pas_token", pas_token))
}

pub fn client_name() -> XmlElement {
    XmlElement::new("iq")
        .attr("id", "_xmpp_bind1")
        .attr("type", "set")
        .child(
            XmlElement::new("bind")
                .attr("xmlns", "urn:ietf:params:xml:ns:xmpp-bind")
                .child(XmlElement::new("puuid-mode").attr("enabled", "true"))
                .child(XmlElement::text_child("resource", "RC-VALORANT-NODE")),
        )
}

/// Not called from the login handshake in either TS or this port (TS exports it unused too) —
/// kept for API completeness since it's a documented stanza builder.
#[allow(dead_code)]
pub fn set_entitlements(entitlements_token: &str) -> XmlElement {
    XmlElement::new("iq")
        .attr("id", "xmpp_entitlements_0")
        .attr("type", "set")
        .child(
            XmlElement::new("entitlements")
                .attr("xmlns", "urn:riotgames:entitlements")
                .child(XmlElement::text_child("token", entitlements_token)),
        )
}

pub fn rxep() -> XmlElement {
    XmlElement::new("iq")
        .attr("id", "set_rxep_1")
        .attr("type", "set")
        .child(
            XmlElement::new("rxcep")
                .attr("xmlns", "urn:riotgames:rxep")
                .child(XmlElement::new("last-online-state").attr("enabled", "true")),
        )
}

pub fn setup_session() -> XmlElement {
    XmlElement::new("iq")
        .attr("id", "_xmpp_session1")
        .attr("type", "set")
        .child(XmlElement::new("session").attr("xmlns", "urn:ietf:params:xml:ns:xmpp-session"))
}

pub fn fetch_friends() -> XmlElement {
    XmlElement::new("iq")
        .attr("type", "get")
        .child(XmlElement::new("query").attr("xmlns", "jabber:iq:riotgames:roster"))
}

pub fn send_friend_request(username: &str, tagline: &str) -> XmlElement {
    XmlElement::new("iq")
        .attr("type", "set")
        .attr("id", "roster_add_10")
        .child(
            XmlElement::new("query")
                .attr("xmlns", "jabber:iq:riotgames:roster")
                .child(
                    XmlElement::new("item")
                        .attr("subscription", "pending_out")
                        .child(
                            XmlElement::new("id")
                                .attr("name", username)
                                .attr("tagline", tagline),
                        ),
                ),
        )
}

pub fn remove_outgoing_friend_request(jid: &str) -> XmlElement {
    XmlElement::new("iq")
        .attr("type", "set")
        .attr("id", "roster_remove_1")
        .child(
            XmlElement::new("query")
                .attr("xmlns", "jabber:iq:riotgames:roster")
                .child(
                    XmlElement::new("item")
                        .attr("subscription", "remove")
                        .attr("jid", jid),
                ),
        )
}

pub fn accept_friend_request(puuid: &str) -> XmlElement {
    XmlElement::new("iq")
        .attr("type", "set")
        .attr("id", "roster_set_9")
        .child(
            XmlElement::new("query")
                .attr("xmlns", "jabber:iq:riotgames:roster")
                .child(
                    XmlElement::new("item")
                        .attr("subscription", "pending_out")
                        .attr("puuid", puuid),
                ),
        )
}

pub fn send_message(content: &str, jid: &str, domain: &str) -> XmlElement {
    XmlElement::new("message")
        .attr("id", format!("{}:1", unix_seconds()))
        .attr("to", format!("{jid}@{domain}"))
        .attr("type", "chat")
        .child(XmlElement::text_child("body", content))
}

pub fn join_muc(muc_jid: &str, nick: &str, match_token: Option<&str>) -> XmlElement {
    let mut presence = XmlElement::new("presence")
        .attr("to", format!("{muc_jid}/{nick}"))
        .child(
            XmlElement::new("x")
                .attr("xmlns", "http://jabber.org/protocol/muc")
                .child(XmlElement::new("history").attr("maxstanzas", "0")),
        );
    if let Some(token) = match_token {
        presence = presence.child(
            XmlElement::new("token")
                .attr("xmlns", "urn:riotgames:match:token")
                .text(token),
        );
    }
    presence
}

pub fn leave_muc(muc_jid: &str, nick: &str) -> XmlElement {
    XmlElement::new("presence")
        .attr("to", format!("{muc_jid}/{nick}"))
        .attr("type", "unavailable")
}

pub fn send_muc_message(content: &str, muc_jid: &str) -> XmlElement {
    XmlElement::new("message")
        .attr("id", format!("{}:1", unix_seconds()))
        .attr("to", muc_jid)
        .attr("type", "groupchat")
        .child(XmlElement::text_child("body", content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fetch_friends_matches_expected_shape() {
        let xml = fetch_friends().to_xml_string();
        assert_eq!(
            xml,
            r#"<iq type="get"><query xmlns="jabber:iq:riotgames:roster"/></iq>"#
        );
    }

    #[test]
    fn join_muc_without_token_omits_token_element() {
        let xml = join_muc("room@muc.pvp.net", "puuid1", None).to_xml_string();
        assert!(!xml.contains("<token"));
        assert!(xml.contains(r#"to="room@muc.pvp.net/puuid1""#));
    }

    #[test]
    fn join_muc_with_token_includes_token_element() {
        let xml = join_muc("room@muc.pvp.net", "puuid1", Some("tok123")).to_xml_string();
        assert!(xml.contains(r#"<token xmlns="urn:riotgames:match:token">tok123</token>"#));
    }
}
