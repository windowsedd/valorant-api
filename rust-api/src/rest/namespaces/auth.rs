//! Port of `AuthNamespace` (src/core/api.ts:70-219).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::region::Region;
use crate::rest::Api;
use crate::typing::auth::{
    AuthRequestResponse, CookiesAuthResponse, EntitlementTokenResponse, PlayerInfoResponse,
    RiotClientConfigResponse, RiotGeoResponse, SessionSnapshot,
};
use reqwest::header::{HeaderValue, AUTHORIZATION, CONTENT_TYPE, COOKIE};
use serde::Serialize;

pub struct AuthNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> AuthNamespace<'a> {
    /// Step 1 of the manual auth flow — initializes session cookies. Returns the raw `Set-Cookie`
    /// values.
    pub async fn get_cookies(&self) -> Result<Vec<String>, ValError> {
        #[derive(Serialize)]
        struct Body<'b> {
            client_id: &'b str,
            nonce: &'b str,
            redirect_uri: &'b str,
            response_type: &'b str,
            scope: &'b str,
        }
        let req = RequestSpec::post("https://auth.riotgames.com/api/v1/authorization").json_body(
            &Body {
                client_id: "play-valorant-web-prod",
                nonce: "1",
                redirect_uri: "https://playvalorant.com/opt_in",
                response_type: "token id_token",
                scope: "account openid",
            },
        )?;
        let resp = self.api.http.send(req, false).await?;
        Ok(resp.set_cookies())
    }

    /// Step 2 — submit credentials. Pass cookies from [`Self::get_cookies`].
    pub async fn login(
        &self,
        username: &str,
        password: &str,
        captcha: &str,
        cookies: &[String],
        remember: bool,
    ) -> Result<AuthRequestResponse, ValError> {
        #[derive(Serialize)]
        struct RiotIdentity<'b> {
            captcha: &'b str,
            username: &'b str,
            password: &'b str,
        }
        #[derive(Serialize)]
        struct Body<'b> {
            #[serde(rename = "type")]
            kind: &'b str,
            language: &'b str,
            remember: bool,
            riot_identity: RiotIdentity<'b>,
        }
        let req = RequestSpec::put("https://auth.riotgames.com/api/v1/authorization")
            .header(COOKIE, HeaderValue::from_str(&cookies.join("; "))?)
            .json_body(&Body {
                kind: "auth",
                language: "en_US",
                remember,
                riot_identity: RiotIdentity {
                    captcha,
                    username,
                    password,
                },
            })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("auth.login", 200)?;
        resp.json("auth.login")
    }

    /// Step 2b — submit MFA code when [`Self::login`] returns `type: "multifactor"`.
    pub async fn submit_mfa(
        &self,
        otp: &str,
        cookies: &[String],
        remember_device: bool,
    ) -> Result<AuthRequestResponse, ValError> {
        #[derive(Serialize)]
        struct Multifactor<'b> {
            otp: &'b str,
            #[serde(rename = "rememberDevice")]
            remember_device: bool,
        }
        #[derive(Serialize)]
        struct Body<'b> {
            #[serde(rename = "type")]
            kind: &'b str,
            multifactor: Multifactor<'b>,
        }
        let req = RequestSpec::put("https://auth.riotgames.com/api/v1/authorization")
            .header(COOKIE, HeaderValue::from_str(&cookies.join("; "))?)
            .json_body(&Body {
                kind: "multifactor",
                multifactor: Multifactor {
                    otp,
                    remember_device,
                },
            })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("auth.submitMFA", 200)?;
        resp.json("auth.submitMFA")
    }

    /// High-level reauth with existing cookies — updates the `Api`'s session state (tokens,
    /// puuid, userinfo, region, client_version).
    pub async fn cookie_reauth(&self, cookies: &str) -> Result<CookiesAuthResponse, ValError> {
        let url = "https://auth.riotgames.com/authorize?redirect_uri=https%3A%2F%2Fplayvalorant.com%2Fopt_in&client_id=play-valorant-web-prod&response_type=token%20id_token&scope=account%20openid&nonce=1";
        let req = RequestSpec::get(url).header(COOKIE, HeaderValue::from_str(cookies)?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("auth.cookieReauth", 303)?;

        let location = resp.location().unwrap_or_default();
        if location.contains("/login") {
            return Err(ValError::CookieInvalid);
        }

        let (access_token, id_token) = crate::rest::utils::extract_tokens_from_uri(location);
        let access_token = access_token.ok_or(ValError::CookieInvalid)?;

        let entitlements_req =
            RequestSpec::post("https://entitlements.auth.riotgames.com/api/token/v1")
                .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
                .header(
                    AUTHORIZATION,
                    HeaderValue::from_str(&format!("Bearer {access_token}"))?,
                );
        let entitlements_resp = self.api.http.send(entitlements_req, false).await?;
        let entitlements: EntitlementTokenResponse =
            entitlements_resp.json("auth.cookieReauth(entitlements)")?;

        let userinfo_req = RequestSpec::get("https://auth.riotgames.com/userinfo").header(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {access_token}"))?,
        );
        let userinfo_resp = self.api.http.send(userinfo_req, false).await?;
        let userinfo: PlayerInfoResponse = userinfo_resp.json("auth.cookieReauth(userinfo)")?;

        {
            let mut state = self.api.state.write().await;
            state.access_token = Some(access_token.clone());
            state.id_token = id_token;
            state.entitlements_token = Some(entitlements.entitlements_token.clone());
            state.puuid = Some(userinfo.sub.clone());
            state.userinfo = Some(userinfo.clone());
        }

        self.get_region(None, None).await?;
        self.api.refresh_client_version().await?;

        let snapshot = {
            let state = self.api.state.read().await;
            SessionSnapshot {
                access_token: state.access_token.clone(),
                id_token: state.id_token.clone(),
                entitlements_token: state.entitlements_token.clone(),
                puuid: state.puuid.clone(),
                userinfo: state.userinfo.clone(),
            }
        };
        Ok(CookiesAuthResponse {
            success: true,
            data: snapshot,
        })
    }

    /// Get an entitlement token from an access token.
    pub async fn get_entitlement_token(&self, access_token: &str) -> Result<String, ValError> {
        let req = RequestSpec::post("https://entitlements.auth.riotgames.com/api/token/v1")
            .header(CONTENT_TYPE, HeaderValue::from_static("application/json"))
            .header(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {access_token}"))?,
            )
            .header(
                reqwest::header::USER_AGENT,
                HeaderValue::from_str(&self.api.user_agent)?,
            );
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("ENTITLEMENTS_ERROR", 200)?;
        let parsed: EntitlementTokenResponse = resp.json("auth.getEntitlementToken")?;
        Ok(parsed.entitlements_token)
    }

    /// Get account info. Defaults to the stored access_token.
    pub async fn get_userinfo(
        &self,
        access_token: Option<&str>,
    ) -> Result<PlayerInfoResponse, ValError> {
        let stored = self.api.access_token().await;
        let token = access_token
            .map(str::to_string)
            .or(stored)
            .unwrap_or_default();
        let req = RequestSpec::get("https://auth.riotgames.com/userinfo").header(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {token}"))?,
        );
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("auth.getUserinfo", 200)?;
        let parsed: PlayerInfoResponse = resp.json("auth.getUserinfo")?;
        if access_token.is_none() {
            self.api.state.write().await.userinfo = Some(parsed.clone());
        }
        Ok(parsed)
    }

    /// Get region affinity. Defaults to stored tokens. Sets the `Api`'s region as a side effect.
    pub async fn get_region(
        &self,
        access_token: Option<&str>,
        id_token: Option<&str>,
    ) -> Result<Region, ValError> {
        let (stored_access, stored_id) = {
            let state = self.api.state.read().await;
            (state.access_token.clone(), state.id_token.clone())
        };
        let token = access_token
            .map(str::to_string)
            .or(stored_access)
            .unwrap_or_default();
        let id_token = id_token
            .map(str::to_string)
            .or(stored_id)
            .unwrap_or_default();

        #[derive(Serialize)]
        struct Body {
            id_token: String,
        }
        let req = RequestSpec::put("https://riot-geo.pas.si.riotgames.com/pas/v1/product/valorant")
            .header(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {token}"))?,
            )
            .json_body(&Body { id_token })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("auth.getRegion", 200)?;
        let parsed: RiotGeoResponse = resp.json("auth.getRegion")?;
        let region = Region::from_affinity(&parsed.affinities.live)?;
        self.api.state.write().await.region = Some(region);
        Ok(region)
    }

    /// Get the PAS JWT used for XMPP server affinity. Defaults to the stored access_token.
    pub async fn get_pas_token(&self, access_token: Option<&str>) -> Result<String, ValError> {
        let stored = self.api.access_token().await;
        let token = access_token
            .map(str::to_string)
            .or(stored)
            .unwrap_or_default();
        let req = RequestSpec::get("https://riot-geo.pas.si.riotgames.com/pas/v1/service/chat")
            .header(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {token}"))?,
            );
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("auth.getPASToken", 200)?;
        Ok(resp.body_str().into_owned())
    }

    /// Get the Riot Client config (chat affinities, ports, etc). Defaults to stored tokens.
    pub async fn get_riot_client_config(
        &self,
        access_token: Option<&str>,
        entitlements_token: Option<&str>,
    ) -> Result<RiotClientConfigResponse, ValError> {
        let (stored_access, stored_entitlements) = {
            let state = self.api.state.read().await;
            (state.access_token.clone(), state.entitlements_token.clone())
        };
        let token = access_token
            .map(str::to_string)
            .or(stored_access)
            .unwrap_or_default();
        let jwt = entitlements_token
            .map(str::to_string)
            .or(stored_entitlements)
            .unwrap_or_default();

        let req = RequestSpec::get(
            "https://clientconfig.rpg.riotgames.com/api/v1/config/player?app=Riot%20Client",
        )
        .header(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {token}"))?,
        )
        .header(
            reqwest::header::HeaderName::from_static("x-riot-entitlements-jwt"),
            HeaderValue::from_str(&jwt)?,
        );
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("auth.getRiotClientConfig", 200)?;
        resp.json("auth.getRiotClientConfig")
    }
}
