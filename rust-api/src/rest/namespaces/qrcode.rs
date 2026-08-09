//! Port of `QRCodeNamespace` (src/core/api.ts:831-869).

use crate::error::ValError;
use crate::rest::qr_auth::{QrAuth, QrSession};
use crate::rest::utils::parse_set_cookie;
use crate::rest::Api;
use std::future::Future;
use std::time::Duration;

/// Riot invalidates an unscanned QR session (and its `login_url`) well under a minute after
/// `create()` — observed empirically against live Riot infra. Refresh (call `create()` again and
/// re-invoke `on_qr_code` with the new URL) before that happens rather than polling a dead
/// session forever.
const QR_SESSION_REFRESH_AFTER: Duration = Duration::from_secs(50);

pub struct QrCodeNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> QrCodeNamespace<'a> {
    /// Step 1 — create a QR session. Use the returned `login_url` to display the QR code. Note
    /// this session expires in under a minute if unscanned — prefer [`Self::login`], which
    /// refreshes it automatically.
    pub async fn create(&self) -> Result<QrSession, ValError> {
        QrAuth::new()?.create("US").await
    }

    /// High-level QR login — creates a session, calls `on_qr_code` with the URL, polls until the
    /// user scans, then calls `auth().cookie_reauth(...)` so the `Api`'s session state and region
    /// are set. Automatically creates a fresh session (calling `on_qr_code` again with the new
    /// URL) every [`QR_SESSION_REFRESH_AFTER`] if the current one goes unscanned.
    ///
    /// ```ignore
    /// api.qrcode().login("US", |url| async move {
    ///     println!("scan: {url}");
    ///     Ok(())
    /// }, std::time::Duration::from_secs(2)).await?;
    /// ```
    pub async fn login<F, Fut>(
        &self,
        country_code: &str,
        mut on_qr_code: F,
        poll_interval: Duration,
    ) -> Result<(), ValError>
    where
        F: FnMut(String) -> Fut,
        Fut: Future<Output = Result<(), ValError>>,
    {
        let qr = QrAuth::new()?;

        'session: loop {
            let session = qr.create(country_code).await?;
            on_qr_code(session.login_url).await?;
            let session_started = tokio::time::Instant::now();

            loop {
                tokio::time::sleep(poll_interval).await;
                if session_started.elapsed() >= QR_SESSION_REFRESH_AFTER {
                    continue 'session;
                }

                let Some(success) = qr
                    .poll(&session.sdk_sid, &session.session_cookies, country_code)
                    .await?
                else {
                    continue;
                };
                let cookies = qr.exchange(&success.login_token).await?;
                let parsed = parse_set_cookie(&cookies);
                let ssid = parsed.get("ssid").cloned().unwrap_or_default();
                self.api
                    .auth()
                    .cookie_reauth(&format!("ssid={ssid}"))
                    .await?;
                return Ok(());
            }
        }
    }
}
