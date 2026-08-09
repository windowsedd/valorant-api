//! Port of `src/core/qr-auth.ts`. Reuses [`RiotHttpClient`] instead of maintaining a second HTTP
//! stack (TS uses `axios` directly for this flow, bypassing the TLS-pinned `fetch()` wrapper) —
//! a low-risk consolidation since the TLS/header requirements are equivalent.

use crate::error::ValError;
use crate::http::{RequestSpec, RiotHttpClient};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const UA_CONFIG: &str =
    "RiotGamesApi/24.9.1.4445 client-config (Windows;10;;Professional, x64) riot_client/0";
const UA_AUTH: &str =
    "RiotGamesApi/24.9.1.4445 rso-auth (Windows;10;;Professional, x64) riot_client/0";
const UA_AUTHN: &str =
    "RiotGamesApi/24.9.1.4445 rso-authenticator (Windows;10;;Professional, x64) riot_client/0";
const UA_AUTH_EXCH: &str =
    "RiotGamesApi/24.10.1.4471 rso-auth (Windows;10;;Professional, x64) riot_client/0";

#[derive(Debug, Clone)]
pub struct QrSession {
    pub login_url: String,
    pub session_cookies: Vec<String>,
    pub sdk_sid: String,
    pub suuid: String,
    pub cluster: String,
    pub timestamp: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QrPollSuccess {
    pub login_token: String,
    #[serde(default)]
    pub puuid: Option<String>,
    #[serde(default)]
    pub redirect_url: Option<String>,
}

fn short_hex(len: usize) -> String {
    Uuid::new_v4().simple().to_string()[..len].to_string()
}

/// The Riot hosts this flow talks to. Real defaults via [`QrEndpoints::default`]; overridable
/// (test-only) via [`QrAuth::with_endpoints`] so `create`/`poll`/`exchange` can be exercised
/// against a local `wiremock` server instead of live Riot infrastructure.
#[derive(Debug, Clone)]
struct QrEndpoints {
    clientconfig: String,
    openid_config: String,
    /// Shared by `create` (POST) and `poll` (GET) — same path, different methods, matching TS.
    login: String,
    login_token: String,
    authorization: String,
}

impl Default for QrEndpoints {
    fn default() -> Self {
        Self {
            clientconfig: "https://clientconfig.rpg.riotgames.com/api/v1/config/public?os=windows&region=en&app=Riot%20Client&version=97.0.1.2366&patchline=KeystoneFoundationLiveWin".to_string(),
            openid_config: "https://auth.riotgames.com/.well-known/openid-configuration".to_string(),
            login: "https://authenticate.riotgames.com/api/v1/login".to_string(),
            login_token: "https://auth.riotgames.com/api/v1/login-token".to_string(),
            authorization: "https://auth.riotgames.com/api/v1/authorization".to_string(),
        }
    }
}

fn trace_headers(sdk_sid: &str, country_code: Option<&str>) -> Result<HeaderMap, ValError> {
    let trace_id = short_hex(32);
    let parent_id = short_hex(16);
    let mut headers = HeaderMap::new();
    headers.insert(
        "Accept-Encoding",
        HeaderValue::from_static("deflate, gzip, zstd"),
    );
    headers.insert(
        reqwest::header::ACCEPT,
        HeaderValue::from_static("application/json"),
    );
    headers.insert(
        reqwest::header::CONNECTION,
        HeaderValue::from_static("keep-alive"),
    );
    headers.insert(
        "baggage",
        HeaderValue::from_str(&format!("sdksid={sdk_sid}"))?,
    );
    headers.insert(
        "traceparent",
        HeaderValue::from_str(&format!("00-{trace_id}-{parent_id}-00"))?,
    );
    if let Some(cc) = country_code {
        headers.insert("country-code", HeaderValue::from_str(cc)?);
    }
    Ok(headers)
}

/// Standalone QR-login flow. Prefer `Api::qrcode()` for the high-level poll loop; use this
/// directly for manual control over each step.
pub struct QrAuth {
    http: RiotHttpClient,
    endpoints: QrEndpoints,
}

impl QrAuth {
    pub fn new() -> Result<Self, ValError> {
        Ok(Self {
            http: RiotHttpClient::new()?,
            endpoints: QrEndpoints::default(),
        })
    }

    #[cfg(test)]
    fn with_endpoints(endpoints: QrEndpoints) -> Result<Self, ValError> {
        Ok(Self {
            http: RiotHttpClient::new()?,
            endpoints,
        })
    }

    /// Start a QR login session. Display `login_url` as a QR code for the user to scan with the
    /// Riot Mobile app. Port of `QRAuth.create` (qr-auth.ts:46-78).
    pub async fn create(&self, country_code: &str) -> Result<QrSession, ValError> {
        let sdk_sid = Uuid::new_v4().to_string();
        let trace = trace_headers(&sdk_sid, Some(country_code))?;

        self.http
            .send(
                RequestSpec::get(self.endpoints.clientconfig.clone())
                    .header_map(trace.clone())
                    .header(
                        reqwest::header::HOST,
                        HeaderValue::from_static("clientconfig.rpg.riotgames.com"),
                    )
                    .header(
                        reqwest::header::USER_AGENT,
                        HeaderValue::from_static(UA_CONFIG),
                    ),
                false,
            )
            .await?;

        self.http
            .send(
                RequestSpec::get(self.endpoints.openid_config.clone())
                    .header_map(trace.clone())
                    .header(
                        reqwest::header::HOST,
                        HeaderValue::from_static("auth.riotgames.com"),
                    )
                    .header(
                        reqwest::header::USER_AGENT,
                        HeaderValue::from_static(UA_AUTH),
                    ),
                false,
            )
            .await?;

        #[derive(Serialize)]
        struct LoginBody<'a> {
            client_id: &'a str,
            language: &'a str,
            platform: &'a str,
            remember: bool,
            #[serde(rename = "type")]
            kind: &'a str,
            qrcode: serde_json::Value,
        }

        let login_req = RequestSpec::post(self.endpoints.login.clone())
            .header_map(trace)
            .header(
                reqwest::header::HOST,
                HeaderValue::from_static("authenticate.riotgames.com"),
            )
            .header(
                reqwest::header::USER_AGENT,
                HeaderValue::from_static(UA_AUTHN),
            )
            .json_body(&LoginBody {
                client_id: "riot-client",
                language: "en",
                platform: "windows",
                remember: true,
                kind: "auth",
                qrcode: serde_json::json!({}),
            })?;
        let resp = self.http.send(login_req, false).await?;

        #[derive(Deserialize)]
        struct LoginResponse {
            cluster: Option<String>,
            suuid: Option<String>,
            timestamp: Option<String>,
        }
        let data: LoginResponse = resp.json("qr_auth.create")?;
        let (cluster, suuid, timestamp) = match (data.cluster, data.suuid, data.timestamp) {
            (Some(c), Some(s), Some(t)) => (c, s, t),
            _ => {
                return Err(ValError::Other(format!(
                    "Invalid QR session response: {}",
                    resp.body_str()
                )))
            }
        };

        let login_url = format!(
            "https://qrlogin.riotgames.com/riotmobile?cluster={cluster}&suuid={suuid}&timestamp={timestamp}&utm_source=riotclient&utm_medium=client&utm_campaign=qrlogin-riotmobile"
        );

        Ok(QrSession {
            login_url,
            session_cookies: resp.set_cookies(),
            sdk_sid,
            suuid,
            cluster,
            timestamp,
        })
    }

    /// Poll for scan confirmation. Returns `Ok(None)` if not yet scanned — call in a loop until
    /// `Some`. Port of `QRAuth.poll` (qr-auth.ts:84-101).
    pub async fn poll(
        &self,
        sdk_sid: &str,
        session_cookies: &[String],
        country_code: &str,
    ) -> Result<Option<QrPollSuccess>, ValError> {
        let mut headers = trace_headers(sdk_sid, Some(country_code))?;
        headers.insert(
            reqwest::header::HOST,
            HeaderValue::from_static("authenticate.riotgames.com"),
        );
        headers.insert(
            reqwest::header::USER_AGENT,
            HeaderValue::from_static(UA_AUTHN),
        );
        headers.insert(
            reqwest::header::COOKIE,
            HeaderValue::from_str(&session_cookies.join("; "))?,
        );

        let resp = self
            .http
            .send(
                RequestSpec::get(self.endpoints.login.clone()).header_map(headers),
                false,
            )
            .await;

        let resp = match resp {
            Ok(r) => r,
            Err(_) => return Ok(None),
        };

        if resp.status != 200 {
            return Ok(None);
        }

        #[derive(Deserialize)]
        struct PollResponse {
            #[serde(rename = "type")]
            kind: Option<String>,
            success: Option<QrPollSuccess>,
        }
        let parsed: Result<PollResponse, _> = serde_json::from_slice(&resp.body);
        match parsed {
            Ok(p) if p.kind.as_deref() == Some("success") => Ok(p.success),
            _ => Ok(None),
        }
    }

    /// Exchange a login token (from [`Self::poll`]) for Riot session cookies. Pass the returned
    /// cookies to `api.auth().cookie_reauth(...)`. Port of `QRAuth.exchange` (qr-auth.ts:107-144).
    pub async fn exchange(&self, login_token: &str) -> Result<Vec<String>, ValError> {
        let sdk_sid = Uuid::new_v4().to_string();
        let mut headers = trace_headers(&sdk_sid, None)?;
        headers.insert(
            reqwest::header::HOST,
            HeaderValue::from_static("auth.riotgames.com"),
        );
        headers.insert(
            reqwest::header::USER_AGENT,
            HeaderValue::from_static(UA_AUTH_EXCH),
        );

        #[derive(Serialize)]
        struct TokenBody<'a> {
            authentication_type: Option<&'a str>,
            code_verifier: &'a str,
            login_token: &'a str,
            persist_login: bool,
        }
        let token_req = RequestSpec::post(self.endpoints.login_token.clone())
            .header_map(headers.clone())
            .json_body(&TokenBody {
                authentication_type: None,
                code_verifier: "",
                login_token,
                persist_login: false,
            })?;
        let token_resp = self.http.send(token_req, false).await?;

        if token_resp.status != 204 {
            return Err(ValError::Other(format!(
                "Login token submission failed: {}",
                token_resp.body_str()
            )));
        }

        #[derive(Serialize)]
        struct AuthorizationBody<'a> {
            acr_values: &'a str,
            claims: &'a str,
            client_id: &'a str,
            code_challenge: &'a str,
            code_challenge_method: &'a str,
            nonce: String,
            redirect_uri: &'a str,
            response_type: &'a str,
            scope: &'a str,
        }
        let auth_req = RequestSpec::post(self.endpoints.authorization.clone())
            .header_map(headers)
            .json_body(&AuthorizationBody {
                acr_values: "",
                claims: "",
                client_id: "riot-client",
                code_challenge: "",
                code_challenge_method: "",
                nonce: Uuid::new_v4().to_string(),
                redirect_uri: "http://localhost/redirect",
                response_type: "token id_token",
                scope: "openid link ban lol_region account",
            })?;
        self.http.send(auth_req, false).await?;

        let cookies = token_resp.set_cookies();
        if cookies.is_empty() {
            return Err(ValError::Other(format!(
                "No cookies in exchange response: {}",
                token_resp.body_str()
            )));
        }
        Ok(cookies)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn short_hex_returns_requested_length_of_lowercase_hex() {
        let trace_id = short_hex(32);
        assert_eq!(trace_id.len(), 32);
        assert!(trace_id.chars().all(|c| c.is_ascii_hexdigit()));

        let parent_id = short_hex(16);
        assert_eq!(parent_id.len(), 16);
    }

    #[test]
    fn trace_headers_set_expected_fields_and_traceparent_shape() {
        let headers = trace_headers("sdk-123", Some("US")).unwrap();
        assert_eq!(
            headers.get("Accept-Encoding").unwrap(),
            "deflate, gzip, zstd"
        );
        assert_eq!(
            headers.get(reqwest::header::ACCEPT).unwrap(),
            "application/json"
        );
        assert_eq!(
            headers.get(reqwest::header::CONNECTION).unwrap(),
            "keep-alive"
        );
        assert_eq!(headers.get("baggage").unwrap(), "sdksid=sdk-123");
        assert_eq!(headers.get("country-code").unwrap(), "US");

        let traceparent = headers.get("traceparent").unwrap().to_str().unwrap();
        let parts: Vec<&str> = traceparent.split('-').collect();
        assert_eq!(parts.len(), 4);
        assert_eq!(parts[0], "00");
        assert_eq!(parts[1].len(), 32);
        assert_eq!(parts[2].len(), 16);
        assert_eq!(parts[3], "00");
    }

    #[test]
    fn trace_headers_omit_country_code_when_absent() {
        let headers = trace_headers("sdk-123", None).unwrap();
        assert!(headers.get("country-code").is_none());
    }

    #[tokio::test]
    async fn create_builds_login_url_and_captures_session_cookies() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/v1/config/public"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/.well-known/openid-configuration"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/v1/login"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({
                        "cluster": "na1",
                        "suuid": "session-uuid",
                        "timestamp": "1700000000"
                    }))
                    .append_header("set-cookie", "sdk_session=abc; Path=/"),
            )
            .mount(&server)
            .await;

        let qr = QrAuth::with_endpoints(QrEndpoints {
            clientconfig: format!("{}/api/v1/config/public", server.uri()),
            openid_config: format!("{}/.well-known/openid-configuration", server.uri()),
            login: format!("{}/api/v1/login", server.uri()),
            ..QrEndpoints::default()
        })
        .unwrap();

        let session = qr.create("US").await.unwrap();
        assert_eq!(session.cluster, "na1");
        assert_eq!(session.suuid, "session-uuid");
        assert_eq!(session.timestamp, "1700000000");
        assert!(session.login_url.contains("cluster=na1"));
        assert!(session.login_url.contains("suuid=session-uuid"));
        assert!(session.login_url.contains("timestamp=1700000000"));
        assert_eq!(
            session.session_cookies,
            vec!["sdk_session=abc; Path=/".to_string()]
        );
    }

    #[tokio::test]
    async fn create_errors_when_riot_omits_a_required_field() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/config/public"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/.well-known/openid-configuration"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/v1/login"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({ "cluster": "na1" })),
            )
            .mount(&server)
            .await;

        let qr = QrAuth::with_endpoints(QrEndpoints {
            clientconfig: format!("{}/api/v1/config/public", server.uri()),
            openid_config: format!("{}/.well-known/openid-configuration", server.uri()),
            login: format!("{}/api/v1/login", server.uri()),
            ..QrEndpoints::default()
        })
        .unwrap();

        let err = qr.create("US").await.unwrap_err();
        assert!(matches!(err, ValError::Other(_)));
    }

    #[tokio::test]
    async fn poll_returns_none_when_not_yet_scanned() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/login"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({ "type": "pending" })),
            )
            .mount(&server)
            .await;

        let qr = QrAuth::with_endpoints(QrEndpoints {
            login: format!("{}/api/v1/login", server.uri()),
            ..QrEndpoints::default()
        })
        .unwrap();

        let result = qr.poll("sdk-1", &["a=b".to_string()], "US").await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn poll_returns_success_payload_once_scanned() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/login"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "type": "success",
                "success": { "login_token": "tok123", "puuid": "p1", "redirect_url": "https://example.com" }
            })))
            .mount(&server)
            .await;

        let qr = QrAuth::with_endpoints(QrEndpoints {
            login: format!("{}/api/v1/login", server.uri()),
            ..QrEndpoints::default()
        })
        .unwrap();

        let success = qr
            .poll("sdk-1", &["a=b".to_string()], "US")
            .await
            .unwrap()
            .expect("expected Some(success)");
        assert_eq!(success.login_token, "tok123");
        assert_eq!(success.puuid.as_deref(), Some("p1"));
    }

    #[tokio::test]
    async fn poll_returns_none_on_non_200_status() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/login"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let qr = QrAuth::with_endpoints(QrEndpoints {
            login: format!("{}/api/v1/login", server.uri()),
            ..QrEndpoints::default()
        })
        .unwrap();

        let result = qr.poll("sdk-1", &["a=b".to_string()], "US").await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn poll_returns_none_on_transport_error_instead_of_propagating() {
        // Port 0 is never a valid connect() target, so this fails deterministically — unlike
        // binding a MockServer and dropping it, which raced against other tests' servers
        // reclaiming the just-freed ephemeral port under parallel execution. poll() must swallow
        // the resulting connection error into `None` (matching TS's `catch { return null; }`),
        // not bubble a `ValError`.
        let qr = QrAuth::with_endpoints(QrEndpoints {
            login: "http://127.0.0.1:0/api/v1/login".to_string(),
            ..QrEndpoints::default()
        })
        .unwrap();

        let result = qr.poll("sdk-1", &["a=b".to_string()], "US").await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn exchange_returns_cookies_from_login_token_response() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/login-token"))
            .respond_with(
                ResponseTemplate::new(204)
                    .append_header("set-cookie", "ssid=abc123; Path=/; HttpOnly"),
            )
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/v1/authorization"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let qr = QrAuth::with_endpoints(QrEndpoints {
            login_token: format!("{}/api/v1/login-token", server.uri()),
            authorization: format!("{}/api/v1/authorization", server.uri()),
            ..QrEndpoints::default()
        })
        .unwrap();

        let cookies = qr.exchange("login-token-abc").await.unwrap();
        assert_eq!(cookies, vec!["ssid=abc123; Path=/; HttpOnly".to_string()]);
    }

    #[tokio::test]
    async fn exchange_errors_when_login_token_step_is_not_204() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/login-token"))
            .respond_with(ResponseTemplate::new(400).set_body_string("bad token"))
            .mount(&server)
            .await;

        let qr = QrAuth::with_endpoints(QrEndpoints {
            login_token: format!("{}/api/v1/login-token", server.uri()),
            ..QrEndpoints::default()
        })
        .unwrap();

        let err = qr.exchange("bad-token").await.unwrap_err();
        assert!(matches!(err, ValError::Other(_)));
    }

    #[tokio::test]
    async fn exchange_errors_when_no_cookies_are_returned() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/login-token"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/v1/authorization"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let qr = QrAuth::with_endpoints(QrEndpoints {
            login_token: format!("{}/api/v1/login-token", server.uri()),
            authorization: format!("{}/api/v1/authorization", server.uri()),
            ..QrEndpoints::default()
        })
        .unwrap();

        let err = qr.exchange("login-token-abc").await.unwrap_err();
        assert!(matches!(err, ValError::Other(_)));
    }
}
