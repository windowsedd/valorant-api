//! Port of `RestrictionsNamespace` (src/core/api.ts:805-829).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::restrictions::{
    PenaltiesResponse, PlayerAvoidListResponse, PlayerInterventionsResponse,
    PlayerReportTokenResponse,
};

pub struct RestrictionsNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> RestrictionsNamespace<'a> {
    pub async fn get_penalties(&self) -> Result<PenaltiesResponse, ValError> {
        let url = format!("{}/restrictions/v3/penalties", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("restrictions.getPenalties", 200)?;
        resp.json("restrictions.getPenalties")
    }

    pub async fn get_player_interventions(&self) -> Result<PlayerInterventionsResponse, ValError> {
        let url = format!(
            "{}/restrictions/v1/activeFutureInterventions",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("restrictions.getPlayerInterventions", 200)?;
        resp.json("restrictions.getPlayerInterventions")
    }

    pub async fn get_player_report_token(
        &self,
        match_id: &str,
        offender_puuid: &str,
    ) -> Result<PlayerReportTokenResponse, ValError> {
        let url = format!(
            "{}/restrictions/v1/playerReportToken/{match_id}/{offender_puuid}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("restrictions.getPlayerReportToken", 200)?;
        resp.json("restrictions.getPlayerReportToken")
    }

    pub async fn get_player_avoid_list(&self) -> Result<PlayerAvoidListResponse, ValError> {
        let url = format!("{}/restrictions/v1/avoidList", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("restrictions.getPlayerAvoidList", 200)?;
        resp.json("restrictions.getPlayerAvoidList")
    }
}
