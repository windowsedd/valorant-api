//! Port of `StoreNamespace` (src/core/api.ts:375-471).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::store::{
    GetEntitlementResponse, GetFavoritesResponse, GetPurchaseHistoryResponse, OwnedItemsResponse,
    StorefrontResponse, WalletResponse,
};
use reqwest::header::{HeaderValue, CONTENT_TYPE, COOKIE};

pub struct StoreNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> StoreNamespace<'a> {
    pub async fn get_storefront(&self, player_id: &str) -> Result<StorefrontResponse, ValError> {
        let url = format!(
            "{}/store/v3/storefront/{player_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .raw_body(b"{}".to_vec());
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("store.getStorefront", 200)?;
        resp.json("store.getStorefront")
    }

    pub async fn get_wallet(&self, player_id: &str) -> Result<WalletResponse, ValError> {
        let url = format!("{}/store/v1/wallet/{player_id}", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("store.getWallet", 200)?;
        resp.json("store.getWallet")
    }

    pub async fn get_entitlements(
        &self,
        player_id: &str,
    ) -> Result<GetEntitlementResponse, ValError> {
        let url = format!(
            "{}/store/v1/entitlements/{player_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("store.getEntitlements", 200)?;
        resp.json("store.getEntitlements")
    }

    /// Hardcoded battlepass content-type UUID (`ItemType::Contracts`), same literal as api.ts:399.
    pub async fn get_battlepass_purchase(
        &self,
        player_id: &str,
    ) -> Result<OwnedItemsResponse, ValError> {
        let url = format!(
            "{}/store/v1/entitlements/{player_id}/f85cb6f7-33e5-4dc8-b609-ec7212301948",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("store.getBattlepassPurchase", 200)?;
        resp.json("store.getBattlepassPurchase")
    }

    pub async fn get_favorites(&self, player_id: &str) -> Result<GetFavoritesResponse, ValError> {
        let url = format!(
            "{}/favorites/v1/players/{player_id}/favorites",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("store.getFavorites", 200)?;
        resp.json("store.getFavorites")
    }

    /// Port of `store.getPurchaseHistory` (api.ts:410-470) — the multi-hop SSO redirect flow:
    /// (1) strict request to `auth.riotgames.com/authorize` expecting a 303, (2) follow
    /// `Location` with the lenient (TLS1.2 + invalid-cert-accepting) client, (3) extract
    /// `sso_session` from `Set-Cookie`, (4) final request with that cookie.
    pub async fn get_purchase_history(
        &self,
        cookies: &str,
    ) -> Result<Option<GetPurchaseHistoryResponse>, ValError> {
        let sso_session = self.get_sso_session(cookies).await?;

        let req =
            RequestSpec::get("https://sspd.playersupport.riotgames.com/valorant_purchase_history")
                .header(COOKIE, HeaderValue::from_str(&sso_session.join("; "))?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("store.getPurchaseHistory", 200)?;
        Ok(Some(resp.json("store.getPurchaseHistory")?))
    }

    async fn get_sso_session(&self, cookies: &str) -> Result<Vec<String>, ValError> {
        let user_agent = &self.api.user_agent;
        let url = "https://auth.riotgames.com/authorize?client_id=player-support-zendesk&response_type=code&scope=openid%20email&redirect_uri=https://login.playersupport.riotgames.com/login_callback&ui_locales=en-us%20en-us";
        let req = RequestSpec::get(url)
            .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
            .header(
                reqwest::header::USER_AGENT,
                HeaderValue::from_str(user_agent)?,
            )
            .header(COOKIE, HeaderValue::from_str(cookies)?);
        let resp = self.api.http.send(req, false).await?;

        if resp.body_str().contains("OAuth2_Error") {
            return Err(ValError::Other(
                "An error occurred during authentication. Please try again later.".to_string(),
            ));
        }
        resp.assert_ok("store.getPurchaseHistory(redirect_uri)", 303)?;

        let location = resp
            .location()
            .ok_or(ValError::RedirectLocationMissing(
                "store.getPurchaseHistory",
            ))?
            .to_string();

        let second_req = RequestSpec::get(location)
            .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
            .header(
                reqwest::header::USER_AGENT,
                HeaderValue::from_str(user_agent)?,
            )
            .header(COOKIE, HeaderValue::from_str(cookies)?);
        // lenient=true: TLS1.2 minimum + invalid-cert-accepting, matching TS's
        // `{ minVersion: true, rejectUnauthorized: false }` on this specific hop.
        let second_resp = self.api.http.send(second_req, true).await?;

        let sso: Vec<String> = second_resp
            .set_cookies()
            .into_iter()
            .filter(|c| c.contains("sso_session"))
            .collect();

        if sso.is_empty() {
            return Err(ValError::EmailUnverified);
        }
        Ok(sso)
    }
}
