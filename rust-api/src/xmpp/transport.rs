//! Port of `src/xmpp/client/xmpp.ts`'s `XmppClient` — a raw TLS socket read/write loop. Uses
//! `tokio-native-tls` (reusing the `native-tls` connector already used for the REST TLS config,
//! per this crate's TLS-stack decision) instead of Node's `tls.connect`.
//!
//! Splits into independent [`XmppReader`]/[`XmppWriter`] halves via `tokio::io::split` so a
//! background read loop and on-demand public write methods can operate concurrently without one
//! blocking the other (see `xmpp::client` module docs).

use crate::error::ValError;
use crate::xmpp::xml_element::{find_complete_element, parse_xml_element, XmlElement};
use tokio::io::{AsyncReadExt, AsyncWriteExt, ReadHalf, WriteHalf};
use tokio::net::TcpStream;
use tokio_native_tls::TlsStream;

pub struct XmppTransport {
    stream: TlsStream<TcpStream>,
}

impl XmppTransport {
    pub async fn connect(host: &str, port: u16) -> Result<Self, ValError> {
        let tcp = TcpStream::connect((host, port)).await?;
        tcp.set_nodelay(true).ok();

        let connector =
            native_tls::TlsConnector::new().map_err(|e| ValError::Xmpp(e.to_string()))?;
        let connector = tokio_native_tls::TlsConnector::from(connector);
        let stream = connector
            .connect(host, tcp)
            .await
            .map_err(|e| ValError::Xmpp(format!("tls handshake failed: {e}")))?;

        Ok(Self { stream })
    }

    /// Splits into independent reader/writer halves.
    pub fn into_split(self) -> (XmppReader, XmppWriter) {
        let (read_half, write_half) = tokio::io::split(self.stream);
        (
            XmppReader {
                read_half,
                buf: Vec::new(),
            },
            XmppWriter { write_half },
        )
    }
}

pub struct XmppReader {
    read_half: ReadHalf<TlsStream<TcpStream>>,
    buf: Vec<u8>,
}

impl XmppReader {
    /// Reads and buffers socket data until one complete top-level XML element has accumulated
    /// (stanzas can arrive split across multiple TCP chunks, e.g. large presence payloads), then
    /// parses and returns it. Port of `XmppClient.readXml`.
    pub async fn read_stanza(&mut self) -> Result<XmlElement, ValError> {
        loop {
            if let Some(end) = find_complete_element(&self.buf) {
                let stanza_bytes: Vec<u8> = self.buf.drain(..end).collect();
                return parse_xml_element(&stanza_bytes);
            }
            let mut chunk = [0u8; 4096];
            let n = self.read_half.read(&mut chunk).await?;
            if n == 0 {
                return Err(ValError::Xmpp("xmpp connection closed by peer".to_string()));
            }
            self.buf.extend_from_slice(&chunk[..n]);
        }
    }

    /// Reads and discards raw bytes without parsing (port of `XmppClient.read`, used for
    /// non-stanza reads like the initial `<stream:stream>` declaration response).
    pub async fn read_raw(&mut self) -> Result<Vec<u8>, ValError> {
        if !self.buf.is_empty() {
            return Ok(std::mem::take(&mut self.buf));
        }
        let mut chunk = [0u8; 4096];
        let n = self.read_half.read(&mut chunk).await?;
        if n == 0 {
            return Err(ValError::Xmpp("xmpp connection closed by peer".to_string()));
        }
        Ok(chunk[..n].to_vec())
    }
}

pub struct XmppWriter {
    write_half: WriteHalf<TlsStream<TcpStream>>,
}

impl XmppWriter {
    pub async fn send_raw(&mut self, data: &[u8]) -> Result<(), ValError> {
        self.write_half.write_all(data).await?;
        Ok(())
    }

    pub async fn send_element(&mut self, element: &XmlElement) -> Result<(), ValError> {
        self.send_raw(element.to_xml_string().as_bytes()).await
    }

    pub async fn end(&mut self) {
        let _ = self.write_half.shutdown().await;
    }
}
