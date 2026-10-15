//! Port of `GoldstarsNamespace` (src/core/api.ts).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::goldstars::{GoldstarsResponse, PlayerGoldstarsResponse};

pub struct GoldstarsNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> GoldstarsNamespace<'a> {
    /// Every goldstar (post-match medal) definition. Same for all players; safe to cache.
    pub async fn get_all(&self) -> Result<GoldstarsResponse, ValError> {
        let url = format!("{}/goldstars/v1/goldstars", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("goldstars.getAll", 200)?;
        resp.json("goldstars.getAll")
    }

    /// Per-act goldstar summaries and recent match goldstars for any player.
    pub async fn get_player(&self, puuid: &str) -> Result<PlayerGoldstarsResponse, ValError> {
        let url = format!("{}/goldstars/v1/players/{puuid}", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("goldstars.getPlayer", 200)?;
        resp.json("goldstars.getPlayer")
    }
}
