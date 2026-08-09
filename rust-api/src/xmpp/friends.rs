//! Port of `src/xmpp/client/friends/friends.ts` (roster stanza -> `Friend[]`).

use crate::xmpp::parsers::{parse_jid, Jid};
use crate::xmpp::xml_element::XmlElement;

/// Port of `Friend` (src/typing/xmpp/type.ts).
#[derive(Debug, Clone, Default)]
pub struct Friend {
    pub jid: Option<Jid>,
    pub puuid: Option<String>,
    pub name: Option<String>,
    pub tagline: Option<String>,
    pub lol_name: Option<String>,
    pub preferred_name: Option<String>,
    pub note: Option<String>,
    pub group: Option<String>,
    pub is_friend: bool,
    pub is_incoming: bool,
    pub is_outgoing: bool,
}

fn format_roster_item(item: &XmlElement) -> Friend {
    let subscription = item.get_attr("subscription").unwrap_or_default();
    let jid = item.get_attr("jid").and_then(parse_jid);
    let puuid = item.get_attr("puuid").map(str::to_string);
    let id = item.get_child("id");
    let name = id.and_then(|i| i.get_attr("name")).map(str::to_string);
    let tagline = id.and_then(|i| i.get_attr("tagline")).map(str::to_string);
    let lol_name = item
        .get_child("lol")
        .and_then(|l| l.get_attr("name"))
        .map(str::to_string);
    let preferred_name = item.get_child("name").map(|n| n.text_content());
    let note = item.get_child("note").map(|n| n.text_content());
    let group = item.get_child("group").map(|g| g.text_content());

    Friend {
        jid,
        puuid,
        name,
        tagline,
        lol_name,
        preferred_name,
        note,
        group,
        is_friend: subscription == "both",
        is_incoming: subscription == "pending_in",
        is_outgoing: subscription == "pending_out",
    }
}

/// Port of `formatRoster`. `query > item` may appear zero, one, or many times; this returns every
/// `<item>` found (an empty roster on a brand-new account is a valid `[]`, not a parse error).
pub fn format_roster(iq: &XmlElement) -> Vec<Friend> {
    iq.get_child("query")
        .map(|query| {
            query
                .get_children("item")
                .into_iter()
                .map(format_roster_item)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xmpp::xml_element::parse_xml_element;

    #[test]
    fn parses_roster_with_multiple_items() {
        let xml = br#"<iq type="result"><query xmlns="jabber:iq:riotgames:roster">
            <item jid="a@x" puuid="p1" subscription="both"><id name="Foo" tagline="1234"/></item>
            <item jid="b@x" puuid="p2" subscription="pending_in"><id name="Bar" tagline="5678"/></item>
        </query></iq>"#;
        let el = parse_xml_element(xml).unwrap();
        let roster = format_roster(&el);
        assert_eq!(roster.len(), 2);
        assert_eq!(roster[0].name.as_deref(), Some("Foo"));
        assert!(roster[0].is_friend);
        assert!(roster[1].is_incoming);
    }
}
