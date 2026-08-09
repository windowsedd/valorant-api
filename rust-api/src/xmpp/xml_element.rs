//! A minimal XML element tree used both to build outgoing stanzas (replacing `xml-objects.ts`'s
//! object-literal-with-`@_attr` convention) and to hold parsed incoming stanzas. Plain
//! attribute/child-element/text nodes are enough to cover every stanza shape this protocol uses;
//! a full DOM crate would be overkill for the handful of stanza shapes involved.

use crate::error::ValError;
use quick_xml::events::Event;
use quick_xml::Reader;

#[derive(Debug, Clone)]
pub enum XmlNode {
    Element(XmlElement),
    Text(String),
}

#[derive(Debug, Clone, Default)]
pub struct XmlElement {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
}

impl XmlElement {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            attrs: Vec::new(),
            children: Vec::new(),
        }
    }

    pub fn attr(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.attrs.push((key.into(), value.into()));
        self
    }

    pub fn child(mut self, child: XmlElement) -> Self {
        self.children.push(XmlNode::Element(child));
        self
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.children.push(XmlNode::Text(text.into()));
        self
    }

    /// A child element whose only content is a text node, e.g. `<st>chat</st>`.
    pub fn text_child(name: impl Into<String>, text: impl Into<String>) -> XmlElement {
        XmlElement::new(name).text(text)
    }

    pub fn get_attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn get_child(&self, name: &str) -> Option<&XmlElement> {
        self.children.iter().find_map(|n| match n {
            XmlNode::Element(e) if e.name == name => Some(e),
            _ => None,
        })
    }

    pub fn get_children(&self, name: &str) -> Vec<&XmlElement> {
        self.children
            .iter()
            .filter_map(|n| match n {
                XmlNode::Element(e) if e.name == name => Some(e),
                _ => None,
            })
            .collect()
    }

    pub fn text_content(&self) -> String {
        self.children
            .iter()
            .filter_map(|n| match n {
                XmlNode::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("")
    }

    pub fn to_xml_string(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        out.push('<');
        out.push_str(&self.name);
        for (key, value) in &self.attrs {
            out.push(' ');
            out.push_str(key);
            out.push_str("=\"");
            out.push_str(&escape(value));
            out.push('"');
        }
        if self.children.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        for node in &self.children {
            match node {
                XmlNode::Element(e) => e.write(out),
                XmlNode::Text(t) => out.push_str(&escape(t)),
            }
        }
        out.push_str("</");
        out.push_str(&self.name);
        out.push('>');
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Parses a single complete top-level XML element (as produced by
/// [`crate::xmpp::transport::XmppTransport::read_stanza`]) into an [`XmlElement`] tree.
pub fn parse_xml_element(bytes: &[u8]) -> Result<XmlElement, ValError> {
    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(true);

    let mut stack: Vec<XmlElement> = Vec::new();
    let mut root: Option<XmlElement> = None;

    loop {
        let event = reader
            .read_event()
            .map_err(|e| ValError::Xml(format!("xml parse error: {e}")))?;
        match event {
            Event::Start(e) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let mut el = XmlElement::new(name);
                for attr in e.attributes().flatten() {
                    let key = String::from_utf8_lossy(attr.key.as_ref()).to_string();
                    let value = attr
                        .decode_and_unescape_value(reader.decoder())
                        .map(|v| v.to_string())
                        .unwrap_or_default();
                    el.attrs.push((key, value));
                }
                stack.push(el);
            }
            Event::Empty(e) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let mut el = XmlElement::new(name);
                for attr in e.attributes().flatten() {
                    let key = String::from_utf8_lossy(attr.key.as_ref()).to_string();
                    let value = attr
                        .decode_and_unescape_value(reader.decoder())
                        .map(|v| v.to_string())
                        .unwrap_or_default();
                    el.attrs.push((key, value));
                }
                match stack.last_mut() {
                    Some(parent) => parent.children.push(XmlNode::Element(el)),
                    None => root = Some(el),
                }
            }
            Event::Text(t) => {
                let text = t.unescape().map(|c| c.to_string()).unwrap_or_default();
                if !text.trim().is_empty() {
                    if let Some(parent) = stack.last_mut() {
                        parent.children.push(XmlNode::Text(text));
                    }
                }
            }
            Event::End(_) => {
                let el = stack
                    .pop()
                    .ok_or_else(|| ValError::Xml("unbalanced xml".to_string()))?;
                match stack.last_mut() {
                    Some(parent) => parent.children.push(XmlNode::Element(el)),
                    None => root = Some(el),
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    root.ok_or_else(|| ValError::Xml("empty xml document".to_string()))
}

/// Finds the byte length of the first complete top-level XML element in `buf`, or `None` if more
/// data is needed. This is a lightweight tag-depth scan rather than a full parser — it replaces
/// the TS transport's `<lmao>...</lmao>` wrapper-and-validate hack (needed there because
/// `fast-xml-parser`'s validator rejects multi-root fragments and has no toggle for it); tracking
/// nesting depth directly avoids needing a synthetic wrapper at all.
pub fn find_complete_element(buf: &[u8]) -> Option<usize> {
    let mut depth: i32 = 0;
    let mut started = false;
    let mut i = 0usize;
    while i < buf.len() {
        if buf[i] == b'<' {
            let rel_close = buf[i..].iter().position(|&b| b == b'>')?;
            let tag_end = i + rel_close + 1;
            let tag = &buf[i..tag_end];
            let is_decl = tag.len() > 1 && (tag[1] == b'?' || tag[1] == b'!');
            if !is_decl {
                let is_end_tag = tag.len() > 1 && tag[1] == b'/';
                let is_self_closing = tag.len() > 1 && tag[tag.len() - 2] == b'/';
                if is_end_tag {
                    depth -= 1;
                } else if is_self_closing {
                    if depth == 0 {
                        return Some(tag_end);
                    }
                } else {
                    depth += 1;
                    started = true;
                }
                if started && depth == 0 {
                    return Some(tag_end);
                }
            }
            i = tag_end;
        } else {
            i += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_nested_element_with_attrs() {
        let el = XmlElement::new("iq")
            .attr("type", "get")
            .child(XmlElement::new("query").attr("xmlns", "jabber:iq:riotgames:roster"));
        assert_eq!(
            el.to_xml_string(),
            r#"<iq type="get"><query xmlns="jabber:iq:riotgames:roster"/></iq>"#
        );
    }

    #[test]
    fn serializes_text_child() {
        let el = XmlElement::new("auth")
            .attr("mechanism", "X-Riot-RSO-PAS")
            .child(XmlElement::text_child("rso_token", "abc"));
        assert_eq!(
            el.to_xml_string(),
            r#"<auth mechanism="X-Riot-RSO-PAS"><rso_token>abc</rso_token></auth>"#
        );
    }

    #[test]
    fn escapes_special_characters() {
        let el = XmlElement::new("message").child(XmlElement::text_child("body", "<hi> & \"bye\""));
        assert_eq!(
            el.to_xml_string(),
            "<message><body>&lt;hi&gt; &amp; &quot;bye&quot;</body></message>"
        );
    }

    #[test]
    fn parses_simple_element() {
        let parsed = parse_xml_element(
            br#"<iq type="result" id="1"><query xmlns="jabber:iq:riotgames:roster"/></iq>"#,
        )
        .unwrap();
        assert_eq!(parsed.name, "iq");
        assert_eq!(parsed.get_attr("type"), Some("result"));
        assert_eq!(
            parsed.get_child("query").unwrap().get_attr("xmlns"),
            Some("jabber:iq:riotgames:roster")
        );
    }

    #[test]
    fn finds_complete_element_across_partial_chunks() {
        let partial = b"<presence id=\"presence_1\"><show>chat";
        assert_eq!(find_complete_element(partial), None);
        let full = b"<presence id=\"presence_1\"><show>chat</show></presence>trailing";
        let end = find_complete_element(full).unwrap();
        assert_eq!(
            &full[..end],
            b"<presence id=\"presence_1\"><show>chat</show></presence>"
        );
    }

    #[test]
    fn finds_complete_self_closing_element() {
        let buf = b"<presence to=\"x\" type=\"unavailable\"/>next";
        let end = find_complete_element(buf).unwrap();
        assert_eq!(&buf[..end], b"<presence to=\"x\" type=\"unavailable\"/>");
    }
}
