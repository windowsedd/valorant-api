//! Port of `PregameNamespace` (src/core/api.ts:274-318).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::pregame::{
    PregameLoadoutsResponse, PregameMatchResponse, PregamePlayerResponse,
};

pub struct PregameNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> PregameNamespace<'a> {
    pub async fn get_player(&self, puuid: &str) -> Result<PregamePlayerResponse, ValError> {
        let url = format!("{}/v1/players/{puuid}", self.api.pregame_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("pregame.getPlayer", 200)?;
        resp.json("pregame.getPlayer")
    }

    pub async fn get_match(&self, match_id: &str) -> Result<PregameMatchResponse, ValError> {
        let url = format!("{}/v1/matches/{match_id}", self.api.pregame_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("pregame.getMatch", 200)?;
        resp.json("pregame.getMatch")
    }

    pub async fn get_loadouts(&self, match_id: &str) -> Result<PregameLoadoutsResponse, ValError> {
        let url = format!(
            "{}/v1/matches/{match_id}/loadouts",
            self.api.pregame_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("pregame.getLoadouts", 200)?;
        resp.json("pregame.getLoadouts")
    }

    pub async fn select_character(
        &self,
        match_id: &str,
        agent_id: &str,
    ) -> Result<PregameMatchResponse, ValError> {
        let url = format!(
            "{}/v1/matches/{match_id}/select/{agent_id}",
            self.api.pregame_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("pregame.selectCharacter", 200)?;
        resp.json("pregame.selectCharacter")
    }

    pub async fn lock_character(
        &self,
        match_id: &str,
        agent_id: &str,
    ) -> Result<PregameMatchResponse, ValError> {
        let url = format!(
            "{}/v1/matches/{match_id}/lock/{agent_id}",
            self.api.pregame_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("pregame.lockCharacter", 200)?;
        resp.json("pregame.lockCharacter")
    }

    pub async fn quit(&self, match_id: &str) -> Result<(), ValError> {
        let url = format!(
            "{}/v1/matches/{match_id}/quit",
            self.api.pregame_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("pregame.quit", 200)
    }
}
