//! Port of `src/core/request.ts`'s `fetch()` wrapper.
//!
//! Known gap vs. TS: `request.ts` hardcodes a 17-suite TLS cipher list and a sigalgs list via
//! Node's OpenSSL binding to help dodge Cloudflare TLS fingerprinting. `reqwest::ClientBuilder`
//! (backed by `native-tls`) exposes `min_tls_version`/`max_tls_version`/`danger_accept_invalid_certs`
//! but no cipher-suite API — and on Windows, `native-tls`'s schannel backend exposes no
//! cipher-list control at all in its safe surface (only the Linux/OpenSSL backend does). Exact
//! cipher-fingerprint parity is therefore not achievable here; what *is* ported losslessly is the
//! header-based Cloudflare-1020 mitigation (`cookie: dummy=cookie`, `Accept-Language`) and
//! certificate-validation toggles. TLS *version* control is also narrower than TS: this backend
//! rejects `TLS_1_3` as either a min or max bound outright (confirmed by probing
//! `ClientBuilder::build()`'s result), so only `min_tls_version(TLS_1_2)` is usable — see
//! [`RiotHttpClient`]'s doc comment for how that affects the `strict`/`lenient` split.

use crate::error::ValError;
use bytes::Bytes;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT_LANGUAGE, CONTENT_TYPE, COOKIE};
use reqwest::{Client, Method};
use std::borrow::Cow;

/// A single outgoing request. Build with [`RequestSpec::get`]/[`RequestSpec::new`], then send via
/// [`RiotHttpClient::send`].
#[derive(Debug, Clone)]
pub struct RequestSpec {
    pub method: Method,
    pub url: String,
    pub headers: HeaderMap,
    pub body: Option<Vec<u8>>,
}

impl RequestSpec {
    pub fn new(method: Method, url: impl Into<String>) -> Self {
        Self {
            method,
            url: url.into(),
            headers: HeaderMap::new(),
            body: None,
        }
    }

    pub fn get(url: impl Into<String>) -> Self {
        Self::new(Method::GET, url)
    }

    pub fn post(url: impl Into<String>) -> Self {
        Self::new(Method::POST, url)
    }

    pub fn put(url: impl Into<String>) -> Self {
        Self::new(Method::PUT, url)
    }

    pub fn delete(url: impl Into<String>) -> Self {
        Self::new(Method::DELETE, url)
    }

    pub fn header(mut self, name: reqwest::header::HeaderName, value: HeaderValue) -> Self {
        self.headers.insert(name, value);
        self
    }

    pub fn header_map(mut self, headers: HeaderMap) -> Self {
        for (name, value) in headers.iter() {
            self.headers.insert(name.clone(), value.clone());
        }
        self
    }

    /// Sets `Content-Type: application/json` and serializes `body` as the request body.
    pub fn json_body(mut self, body: &impl serde::Serialize) -> Result<Self, ValError> {
        let bytes = serde_json::to_vec(body).map_err(|source| ValError::Json {
            label: "request body",
            source,
        })?;
        self.headers
            .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        self.body = Some(bytes);
        Ok(self)
    }

    pub fn raw_body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = Some(body.into());
        self
    }
}

/// A buffered HTTP response. Mirrors `request.ts`'s `{ statusCode, headers, body }` shape.
#[derive(Debug, Clone)]
pub struct RawResponse {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Bytes,
}

impl RawResponse {
    pub fn body_str(&self) -> Cow<'_, str> {
        String::from_utf8_lossy(&self.body)
    }

    pub fn location(&self) -> Option<&str> {
        self.headers
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
    }

    /// All `Set-Cookie` header values (there can be several).
    pub fn set_cookies(&self) -> Vec<String> {
        self.headers
            .get_all(reqwest::header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok().map(str::to_string))
            .collect()
    }

    pub fn json<T: serde::de::DeserializeOwned>(&self, label: &'static str) -> Result<T, ValError> {
        serde_json::from_slice(&self.body).map_err(|source| ValError::Json { label, source })
    }

    /// Port of `api.ts`'s `assertOk` helper.
    pub fn assert_ok(&self, label: &'static str, expected: u16) -> Result<(), ValError> {
        if self.status != expected {
            return Err(ValError::UnexpectedStatus {
                label,
                status: self.status,
                body: self.body_str().into_owned(),
            });
        }
        Ok(())
    }

    /// Like [`assert_ok`](Self::assert_ok), but accepts any of several status codes.
    pub fn assert_ok_any(&self, label: &'static str, expected: &[u16]) -> Result<(), ValError> {
        if !expected.contains(&self.status) {
            return Err(ValError::UnexpectedStatus {
                label,
                status: self.status,
                body: self.body_str().into_owned(),
            });
        }
        Ok(())
    }
}

/// HTTPS client with two TLS profiles, matching `request.ts`'s `minVersion`/`rejectUnauthorized`
/// options: `strict` (certificate validation on — the default for almost every call) and
/// `lenient` (TLS 1.2 minimum, certificate validation off — used only by
/// `store.get_purchase_history`'s second redirect hop, matching TS's `{ minVersion: true,
/// rejectUnauthorized: false }`).
///
/// `strict` does **not** set `min_tls_version(TLS_1_3)`, unlike TS's default `minVersion:
/// "TLSv1.3"`: this `reqwest`+`native-tls` combination fails to build a client at all with either
/// `min_tls_version` or `max_tls_version` set to `TLS_1_3` — `native-tls`'s version-restriction
/// API tops out at TLS 1.2 on this backend. In practice `strict` still negotiates TLS 1.3 with
/// any server that offers it (that's just normal TLS negotiation, unrelated to this floor); what's
/// lost is TS's hard refusal to ever *downgrade* to 1.2. This is an extension of the
/// already-documented cipher-pinning gap above, not a new category of gap.
///
/// Both clients disable automatic redirect-following (`redirect::Policy::none()`). `request.ts`
/// wraps Node's raw `https.request`, which — unlike `axios` or a browser — never follows
/// redirects on its own; callers read `req.headers.location` and decide what to do themselves
/// (`auth.cookieReauth` and `store.getPurchaseHistory` both depend on seeing the bare 303 with
/// its `Location` header, not a followed response). `reqwest::Client`'s default policy *does*
/// auto-follow up to 10 redirects, which would silently break both of those call sites — this
/// was caught by a live run of the `xmpp_qrcode_login` example landing on playvalorant.com's
/// 404 page instead of the expected 303.
pub struct RiotHttpClient {
    strict: Client,
    lenient: Client,
}

impl RiotHttpClient {
    pub fn new() -> Result<Self, ValError> {
        let strict = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .danger_accept_invalid_certs(false)
            .build()?;
        let lenient = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .min_tls_version(reqwest::tls::Version::TLS_1_2)
            .danger_accept_invalid_certs(true)
            .build()?;
        Ok(Self { strict, lenient })
    }

    /// Sends `spec`. When `lenient` is true, uses the TLS1.2 + invalid-cert-accepting client.
    pub async fn send(&self, spec: RequestSpec, lenient: bool) -> Result<RawResponse, ValError> {
        let client = if lenient { &self.lenient } else { &self.strict };

        let mut headers = HeaderMap::new();
        // Dummy cookie + Accept-Language: helps dodge Cloudflare 1020 errors (request.ts:41-42).
        headers.insert(COOKIE, HeaderValue::from_static("dummy=cookie"));
        headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US,en;q=0.5"));
        for (name, value) in spec.headers.iter() {
            headers.insert(name.clone(), value.clone());
        }

        let mut req = client.request(spec.method, &spec.url).headers(headers);
        if let Some(body) = spec.body {
            req = req.body(body);
        }

        let resp = req.send().await?;
        let status = resp.status().as_u16();
        let headers = resp.headers().clone();
        let body = resp.bytes().await?;
        Ok(RawResponse {
            status,
            headers,
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_spec_builders_set_expected_fields() {
        let spec = RequestSpec::post("https://example.com/foo").header(
            reqwest::header::AUTHORIZATION,
            HeaderValue::from_static("Bearer x"),
        );
        assert_eq!(spec.method, Method::POST);
        assert_eq!(spec.url, "https://example.com/foo");
        assert_eq!(
            spec.headers.get(reqwest::header::AUTHORIZATION).unwrap(),
            "Bearer x"
        );
    }

    #[test]
    fn json_body_sets_content_type_and_serializes() {
        #[derive(serde::Serialize)]
        struct Body {
            a: i32,
        }
        let spec = RequestSpec::post("https://example.com")
            .json_body(&Body { a: 1 })
            .unwrap();
        assert_eq!(spec.headers.get(CONTENT_TYPE).unwrap(), "application/json");
        assert_eq!(spec.body.unwrap(), br#"{"a":1}"#.to_vec());
    }

    #[test]
    fn assert_ok_matches_expected_status() {
        let resp = RawResponse {
            status: 200,
            headers: HeaderMap::new(),
            body: Bytes::from_static(b"{}"),
        };
        assert!(resp.assert_ok("test", 200).is_ok());
        assert!(resp.assert_ok("test", 303).is_err());
    }
}
