//! Port of `src/xmpp/client/valorant-auth.ts`. TS's duck-typed union (`isTokenAuth`/
//! `isCookieAuth`/`isQrAuth`/`isLocalAuth`) becomes a tagged Rust enum — compile-time
//! exhaustiveness instead of runtime shape-sniffing.

use crate::error::ValError;
use crate::rest::{Api, QrAuth};
use crate::xmpp::endpoints::{XmppRegionObject, XmppRegions};
use base64::Engine;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

pub type QrCallback =
    Box<dyn FnMut(String) -> Pin<Box<dyn Future<Output = Result<(), ValError>> + Send>> + Send>;

/// Riot invalidates an unscanned QR session (and its `login_url`) well under a minute after
/// `create()` — observed empirically against live Riot infra. Refresh before that happens rather
/// than polling a dead session forever. Mirrors `rest::namespaces::qrcode`'s constant of the same
/// name/value.
const QR_SESSION_REFRESH_AFTER: Duration = Duration::from_secs(50);

/// Auth source for [`ValorantAuth::login`] / [`crate::xmpp::ValorantXmppClient::login`].
pub enum ValorantAuthOptions {
    Token {
        access_token: String,
        pas_token: Option<String>,
        entitlements_token: Option<String>,
    },
    Cookie {
        ssid_cookie: String,
    },
    Qr {
        country_code: Option<String>,
        poll_interval: Duration,
        on_qr_code: QrCallback,
    },
    #[cfg(feature = "local")]
    Local(LocalAuthSource),
}

impl ValorantAuthOptions {
    pub fn token(access_token: impl Into<String>) -> Self {
        Self::Token {
            access_token: access_token.into(),
            pas_token: None,
            entitlements_token: None,
        }
    }

    pub fn cookie(ssid_cookie: impl Into<String>) -> Self {
        Self::Cookie {
            ssid_cookie: ssid_cookie.into(),
        }
    }

    pub fn qr<F, Fut>(
        country_code: Option<String>,
        poll_interval: Duration,
        mut on_qr_code: F,
    ) -> Self
    where
        F: FnMut(String) -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), ValError>> + Send + 'static,
    {
        Self::Qr {
            country_code,
            poll_interval,
            on_qr_code: Box::new(move |url| Box::pin(on_qr_code(url))),
        }
    }
}

#[cfg(feature = "local")]
pub enum LocalAuthSource {
    /// Read the running Riot Client's lockfile (Windows-only; errors with
    /// [`ValError::UnsupportedPlatform`] elsewhere).
    FromLockfile,
    Client(std::sync::Arc<crate::local::LocalRiotClientApi>),
}

#[cfg(all(feature = "local", target_os = "windows"))]
fn local_from_lockfile() -> Result<crate::local::LocalRiotClientApi, ValError> {
    crate::local::from_lockfile(None)
}
#[cfg(all(feature = "local", not(target_os = "windows")))]
fn local_from_lockfile() -> Result<crate::local::LocalRiotClientApi, ValError> {
    Err(ValError::UnsupportedPlatform)
}

/// The resolved token set an authenticated XMPP session needs. Port of `TokenStorage`.
#[derive(Debug, Clone, Default)]
pub struct TokenStorage {
    pub access_token: Option<String>,
    pub pas_token: Option<String>,
    pub entitlements_token: Option<String>,
    pub puuid: Option<String>,
    pub region: Option<XmppRegionObject>,
    pub ssid_cookie: Option<String>,
}

pub struct ValorantAuth {
    api: Api,
    pub token_storage: TokenStorage,
    region_override: Option<XmppRegionObject>,
}

impl ValorantAuth {
    pub fn new(region_override: Option<XmppRegionObject>) -> Result<Self, ValError> {
        Ok(Self {
            api: Api::new()?,
            token_storage: TokenStorage::default(),
            region_override,
        })
    }

    pub async fn login(&mut self, options: ValorantAuthOptions) -> Result<(), ValError> {
        match options {
            ValorantAuthOptions::Token {
                access_token,
                pas_token,
                entitlements_token,
            } => {
                self.init_with_access_token(access_token, pas_token, entitlements_token)
                    .await
            }
            ValorantAuthOptions::Cookie { ssid_cookie } => self.init_with_cookie(ssid_cookie).await,
            ValorantAuthOptions::Qr {
                country_code,
                poll_interval,
                on_qr_code,
            } => {
                self.init_with_qr(country_code, poll_interval, on_qr_code)
                    .await
            }
            #[cfg(feature = "local")]
            ValorantAuthOptions::Local(source) => self.init_with_local(source).await,
        }
    }

    /// Port of `_initWithAccessToken` (valorant-auth.ts:68-90).
    async fn init_with_access_token(
        &mut self,
        access_token: String,
        pas_token: Option<String>,
        entitlements_token: Option<String>,
    ) -> Result<(), ValError> {
        let pas_token = match pas_token {
            Some(t) => t,
            None => self.api.auth().get_pas_token(Some(&access_token)).await?,
        };
        let entitlements_token = match entitlements_token {
            Some(t) => t,
            None => self.api.auth().get_entitlement_token(&access_token).await?,
        };

        let decoded = decode_jwt_payload(&pas_token)?;
        let puuid = decoded
            .get("sub")
            .and_then(|v| v.as_str())
            .map(str::to_string);

        self.token_storage.access_token = Some(access_token);
        self.token_storage.pas_token = Some(pas_token);
        self.token_storage.entitlements_token = Some(entitlements_token);
        self.token_storage.puuid = puuid;

        let region = match self.region_override {
            Some(region) => region,
            None => {
                let affinity = decoded
                    .get("affinity")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| ValError::Xmpp(format!("InvalidRegion: {decoded}")))?;
                XmppRegions::find_by_lookup_name(affinity)
                    .ok_or_else(|| ValError::Xmpp(format!("InvalidRegion: {decoded}")))?
            }
        };
        self.token_storage.region = Some(region);
        Ok(())
    }

    /// Port of `_initWithCookie` (valorant-auth.ts:92-99).
    async fn init_with_cookie(&mut self, ssid_cookie: String) -> Result<(), ValError> {
        let result = self.api.auth().cookie_reauth(&ssid_cookie).await?;
        self.token_storage.ssid_cookie = Some(ssid_cookie);

        let access_token = result.data.access_token.ok_or(ValError::CookieInvalid)?;
        let entitlements_token = result
            .data
            .entitlements_token
            .ok_or(ValError::CookieInvalid)?;
        self.init_with_access_token(access_token, None, Some(entitlements_token))
            .await
    }

    /// Port of `_initWithQr` (valorant-auth.ts:101-115). Refreshes the QR session (recreating it
    /// and re-invoking `on_qr_code` with a new URL) every [`QR_SESSION_REFRESH_AFTER`] if
    /// unscanned — Riot invalidates an unscanned session well under a minute after `create()`,
    /// observed empirically against live Riot infra.
    async fn init_with_qr(
        &mut self,
        country_code: Option<String>,
        poll_interval: Duration,
        mut on_qr_code: QrCallback,
    ) -> Result<(), ValError> {
        let qr = QrAuth::new()?;
        let country = country_code.unwrap_or_else(|| "US".to_string());

        let cookies = 'session: loop {
            let session = qr.create(&country).await?;
            on_qr_code(session.login_url).await?;
            let session_started = tokio::time::Instant::now();

            loop {
                tokio::time::sleep(poll_interval).await;
                if session_started.elapsed() >= QR_SESSION_REFRESH_AFTER {
                    continue 'session;
                }
                if let Some(success) = qr
                    .poll(&session.sdk_sid, &session.session_cookies, &country)
                    .await?
                {
                    break 'session qr.exchange(&success.login_token).await?;
                }
            }
        };

        self.init_with_cookie(cookies.join("; ")).await
    }

    /// Port of `_initWithLocal` (valorant-auth.ts:117-124).
    #[cfg(feature = "local")]
    async fn init_with_local(&mut self, source: LocalAuthSource) -> Result<(), ValError> {
        let client = match source {
            LocalAuthSource::FromLockfile => std::sync::Arc::new(local_from_lockfile()?),
            LocalAuthSource::Client(client) => client,
        };
        let tokens = client.get_entitlements_token().await?;
        self.init_with_access_token(tokens.access_token, None, Some(tokens.token))
            .await
    }

    /// Port of `_reauth` (valorant-auth.ts:126-133). Call on a `(3600 - 300)`-second interval
    /// (see `ValorantXmppClient`'s auto-reauth loop) to keep the session alive.
    pub async fn reauth(&mut self) -> Result<(), ValError> {
        let ssid_cookie = self
            .token_storage
            .ssid_cookie
            .clone()
            .ok_or(ValError::CookieInvalid)?;
        let result = self.api.auth().cookie_reauth(&ssid_cookie).await?;
        let access_token = result.data.access_token.ok_or(ValError::CookieInvalid)?;
        let entitlements_token = result
            .data
            .entitlements_token
            .ok_or(ValError::CookieInvalid)?;
        let pas_token = self.api.auth().get_pas_token(Some(&access_token)).await?;

        self.token_storage.access_token = Some(access_token);
        self.token_storage.entitlements_token = Some(entitlements_token);
        self.token_storage.pas_token = Some(pas_token);
        Ok(())
    }
}

/// Decodes the middle (payload) segment of a JWT into a JSON value. JWTs use base64url without
/// padding; fall back to standard base64 for robustness against non-strict encoders.
fn decode_jwt_payload(jwt: &str) -> Result<serde_json::Value, ValError> {
    let payload_b64 = jwt
        .split('.')
        .nth(1)
        .ok_or_else(|| ValError::Xmpp("malformed JWT: missing payload segment".to_string()))?;
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(payload_b64)
        .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(payload_b64))
        .map_err(|e| ValError::Xmpp(format!("failed to base64-decode JWT payload: {e}")))?;
    serde_json::from_slice(&bytes).map_err(|source| ValError::Json {
        label: "jwt_payload",
        source,
    })
}
