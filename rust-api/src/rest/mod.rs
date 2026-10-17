//! Port of `src/core/api.ts`'s `API` class.

pub mod namespaces;
mod qr_auth;
mod session;
pub(crate) mod utils;

pub use qr_auth::{QrAuth, QrPollSuccess, QrSession};
pub(crate) use session::SessionState;
pub use session::{ClientPlatform, InitTokens};

use crate::error::ValError;
use crate::http::{RequestSpec, RiotHttpClient};
use crate::region::Region;
use crate::typing::config::{ConfigResponse, FetchContentResponse};
use crate::typing::version::{ValorantApiVersion, ValorantApiVersionData};
use namespaces::{
    ActivitiesNamespace, AuthNamespace, BloomlineNamespace, CoreGameNamespace, CustomGameNamespace,
    EsportsNamespace, GoldstarsNamespace, MailboxNamespace, MatchesNamespace, PartyNamespace,
    PlayerNamespace, PregameNamespace, PremierNamespace, QrCodeNamespace, RestrictionsNamespace,
    StoreNamespace,
};
use reqwest::header::{HeaderMap, HeaderValue};
use session::DEFAULT_USER_AGENT;
use tokio::sync::RwLock;

/// The main client. Construct with [`Api::new`], then either [`Api::init`] with pre-fetched
/// tokens or drive `api.auth()` manually (cookie/QR/username-password flows), then call methods
/// on the namespace accessors, e.g. `api.player().get_mmr(&puuid).await?`.
pub struct Api {
    pub(crate) http: RiotHttpClient,
    pub(crate) state: RwLock<SessionState>,
    pub(crate) client_platform: ClientPlatform,
    pub(crate) user_agent: String,
}

impl Api {
    pub fn new() -> Result<Self, ValError> {
        Ok(Self {
            http: RiotHttpClient::new()?,
            state: RwLock::new(SessionState::default()),
            client_platform: ClientPlatform::default(),
            user_agent: DEFAULT_USER_AGENT.to_string(),
        })
    }

    // ---- namespace accessors -------------------------------------------------------------

    pub fn auth(&self) -> AuthNamespace<'_> {
        AuthNamespace { api: self }
    }
    pub fn player(&self) -> PlayerNamespace<'_> {
        PlayerNamespace { api: self }
    }
    pub fn matches(&self) -> MatchesNamespace<'_> {
        MatchesNamespace { api: self }
    }
    pub fn store(&self) -> StoreNamespace<'_> {
        StoreNamespace { api: self }
    }
    pub fn party(&self) -> PartyNamespace<'_> {
        PartyNamespace { api: self }
    }
    pub fn pregame(&self) -> PregameNamespace<'_> {
        PregameNamespace { api: self }
    }
    pub fn coregame(&self) -> CoreGameNamespace<'_> {
        CoreGameNamespace { api: self }
    }
    pub fn customgame(&self) -> CustomGameNamespace<'_> {
        CustomGameNamespace { api: self }
    }
    pub fn esport(&self) -> EsportsNamespace<'_> {
        EsportsNamespace { api: self }
    }
    pub fn premier(&self) -> PremierNamespace<'_> {
        PremierNamespace { api: self }
    }
    pub fn restrictions(&self) -> RestrictionsNamespace<'_> {
        RestrictionsNamespace { api: self }
    }
    pub fn goldstars(&self) -> GoldstarsNamespace<'_> {
        GoldstarsNamespace { api: self }
    }
    pub fn activities(&self) -> ActivitiesNamespace<'_> {
        ActivitiesNamespace { api: self }
    }
    pub fn mailbox(&self) -> MailboxNamespace<'_> {
        MailboxNamespace { api: self }
    }
    pub fn bloomline(&self) -> BloomlineNamespace<'_> {
        BloomlineNamespace { api: self }
    }
    pub fn qrcode(&self) -> QrCodeNamespace<'_> {
        QrCodeNamespace { api: self }
    }

    // ---- session accessors -----------------------------------------------------------------

    pub async fn region(&self) -> Option<Region> {
        self.state.read().await.region
    }

    pub async fn puuid(&self) -> Option<String> {
        self.state.read().await.puuid.clone()
    }

    pub async fn access_token(&self) -> Option<String> {
        self.state.read().await.access_token.clone()
    }

    pub async fn client_version(&self) -> Option<String> {
        self.state.read().await.client_version.clone()
    }

    /// Set the region explicitly (e.g. after a manual auth flow that doesn't go through
    /// `auth().cookie_reauth()`).
    pub async fn set_region(&self, region: Region) {
        self.state.write().await.region = Some(region);
    }

    /// Initialize with pre-fetched tokens. Automatically fetches the client version. Port of
    /// `API.init` (src/core/api.ts:933-940).
    pub async fn init(&self, tokens: InitTokens) -> Result<(), ValError> {
        {
            let mut state = self.state.write().await;
            state.access_token = Some(tokens.access_token);
            state.entitlements_token = Some(tokens.entitlements_token);
            state.puuid = Some(tokens.puuid);
            state.region = Some(tokens.region);
        }
        self.refresh_client_version().await?;
        Ok(())
    }

    // ---- URL builders (port of api.ts:942-960) ----------------------------------------------

    pub(crate) async fn pd_url(&self) -> Result<String, ValError> {
        Ok(format!(
            "https://pd.{}.a.pvp.net",
            self.require_region().await?
        ))
    }

    pub(crate) async fn glz_url(&self) -> Result<String, ValError> {
        let region = self.require_region().await?;
        Ok(format!("https://glz-{region}-1.{region}.a.pvp.net"))
    }

    pub(crate) async fn shared_url(&self) -> Result<String, ValError> {
        Ok(format!(
            "https://shared.{}.a.pvp.net",
            self.require_region().await?
        ))
    }

    pub(crate) async fn pregame_url(&self) -> Result<String, ValError> {
        Ok(format!("{}/pregame", self.glz_url().await?))
    }

    pub(crate) async fn core_url(&self) -> Result<String, ValError> {
        Ok(format!("{}/core-game", self.glz_url().await?))
    }

    /// SGP cluster base URL (`https://{cluster}.pp.sgp.pvp.net`), mapped from the region.
    pub(crate) async fn sgp_url(&self) -> Result<String, ValError> {
        let cluster = match self.require_region().await? {
            Region::Europe => "euc1",
            Region::NorthAmerica
            | Region::Brazil
            | Region::LatinAmerica
            | Region::PublicBetaEnvironment => "usw2",
            Region::AsiaPacific => "apse1",
            Region::Korea => "apne1",
        };
        Ok(format!("https://{cluster}.pp.sgp.pvp.net"))
    }

    pub(crate) async fn require_region(&self) -> Result<Region, ValError> {
        self.state.read().await.region.ok_or(ValError::RegionNotSet)
    }

    /// Port of `generateRequestHeaders` (api.ts:962-978). Unlike TS, which silently builds
    /// headers with a `null` bearer token if unauthenticated, this returns `ClientVersionNotSet`
    /// up front so callers get a clear error instead of a guaranteed-401 request.
    pub(crate) async fn auth_headers(&self) -> Result<HeaderMap, ValError> {
        let (client_version, access_token, entitlements_token) = {
            let state = self.state.read().await;
            let client_version = state
                .client_version
                .clone()
                .ok_or(ValError::ClientVersionNotSet)?;
            let access_token = state.access_token.clone().unwrap_or_default();
            let entitlements_token = state.entitlements_token.clone().unwrap_or_default();
            (client_version, access_token, entitlements_token)
        };

        let platform_b64 = {
            use base64_encode::encode_client_platform;
            encode_client_platform(&self.client_platform)?
        };

        let mut headers = HeaderMap::new();
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        headers.insert(
            reqwest::header::AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {access_token}"))?,
        );
        headers.insert(
            "X-Riot-Entitlements-JWT",
            HeaderValue::from_str(&entitlements_token)?,
        );
        headers.insert(
            "X-Riot-ClientVersion",
            HeaderValue::from_str(&client_version)?,
        );
        headers.insert(
            "X-Riot-ClientPlatform",
            HeaderValue::from_str(&platform_b64)?,
        );
        Ok(headers)
    }

    /// Port of `API.getClientVersion` (api.ts:980-986).
    pub async fn refresh_client_version(&self) -> Result<ValorantApiVersionData, ValError> {
        let resp = self
            .http
            .send(
                RequestSpec::get("https://valorant-api.com/v1/version"),
                false,
            )
            .await?;
        let parsed: ValorantApiVersion = resp.json("get_client_version")?;
        self.state.write().await.client_version = Some(parsed.data.riot_client_version.clone());
        Ok(parsed.data)
    }

    /// Port of `API.getContent` (api.ts:988-994).
    pub async fn get_content(&self) -> Result<FetchContentResponse, ValError> {
        let url = format!("{}/content-service/v3/content", self.shared_url().await?);
        let resp = self
            .http
            .send(
                RequestSpec::get(url).header_map(self.auth_headers().await?),
                false,
            )
            .await?;
        resp.assert_ok("getContent", 200)?;
        resp.json("getContent")
    }

    /// Port of `API.getConfig` (api.ts:996-1000).
    pub async fn get_config(&self, region: &str) -> Result<ConfigResponse, ValError> {
        let url = format!("{}/v1/config/{region}", self.shared_url().await?);
        let resp = self.http.send(RequestSpec::get(url), false).await?;
        resp.assert_ok("getConfig", 200)?;
        resp.json("getConfig")
    }
}

/// Base64(JSON) encoding for the `X-Riot-ClientPlatform` header (api.ts:975).
mod base64_encode {
    use crate::error::ValError;
    use crate::rest::ClientPlatform;
    use base64::Engine;

    pub fn encode_client_platform(platform: &ClientPlatform) -> Result<String, ValError> {
        let json = serde_json::to_vec(platform).map_err(|source| ValError::Json {
            label: "client_platform",
            source,
        })?;
        Ok(base64::engine::general_purpose::STANDARD.encode(json))
    }
}
