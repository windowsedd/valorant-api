//! Port of `CoreGameNamespace` (src/core/api.ts:320-346).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::coregame::{
    CoreGameLoadoutsResponse, CoreGameMatchResponse, CoreGamePlayerResponse,
};

pub struct CoreGameNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> CoreGameNamespace<'a> {
    pub async fn get_player(&self, puuid: &str) -> Result<CoreGamePlayerResponse, ValError> {
        let url = format!("{}/v1/players/{puuid}", self.api.core_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("coregame.getPlayer", 200)?;
        resp.json("coregame.getPlayer")
    }

    pub async fn get_match(&self, match_id: &str) -> Result<CoreGameMatchResponse, ValError> {
        let url = format!("{}/v1/matches/{match_id}", self.api.core_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("coregame.getMatch", 200)?;
        resp.json("coregame.getMatch")
    }

    pub async fn get_loadouts(&self, match_id: &str) -> Result<CoreGameLoadoutsResponse, ValError> {
        let url = format!(
            "{}/v1/matches/{match_id}/loadouts",
            self.api.core_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("coregame.getLoadouts", 200)?;
        resp.json("coregame.getLoadouts")
    }

    pub async fn quit(&self, puuid: &str, match_id: &str) -> Result<(), ValError> {
        let url = format!(
            "{}/v1/players/{puuid}/disassociate/{match_id}",
            self.api.core_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("coregame.quit", 200)
    }
}
