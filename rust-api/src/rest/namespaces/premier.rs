//! Port of `PremierNamespace` (src/core/api.ts:739-803).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::premier::{
    PremierConferencesResponse, PremierEligibilityResponse, PremierPlayerCrestsResponse,
    PremierPlayerResponse, PremierRosterMatchHistoryResponse, PremierRosterPublicInfoResponse,
    PremierRosterResponse, PremierSeasonActiveResponse, PremierSeasonsResponse,
    SetPremierRosterCustomizationBody,
};

pub struct PremierNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> PremierNamespace<'a> {
    pub async fn get_player(&self, puuid: &str) -> Result<PremierPlayerResponse, ValError> {
        let url = format!("{}/premier/v2/players/{puuid}", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getPlayer", 200)?;
        resp.json("premier.getPlayer")
    }

    pub async fn get_player_crests(
        &self,
        puuid: &str,
    ) -> Result<PremierPlayerCrestsResponse, ValError> {
        let url = format!(
            "{}/premier/v2/players/{puuid}/crests",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getPlayerCrests", 200)?;
        resp.json("premier.getPlayerCrests")
    }

    pub async fn get_eligibility(&self) -> Result<PremierEligibilityResponse, ValError> {
        let url = format!("{}/premier/v1/player/eligibility", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getEligibility", 200)?;
        resp.json("premier.getEligibility")
    }

    /// `affinity` defaults to the `Api`'s current region in TS when omitted; pass
    /// `self.api.region().await` explicitly at the call site if you want that behavior.
    pub async fn get_seasons(&self, affinity: &str) -> Result<PremierSeasonsResponse, ValError> {
        let url = format!(
            "{}/premier/v1/affinities/{affinity}/premier-seasons",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getSeasons", 200)?;
        resp.json("premier.getSeasons")
    }

    pub async fn get_active_season(
        &self,
        affinity: &str,
    ) -> Result<PremierSeasonActiveResponse, ValError> {
        let url = format!(
            "{}/premier/v1/affinities/{affinity}/premier-seasons/active",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getActiveSeason", 200)?;
        resp.json("premier.getActiveSeason")
    }

    pub async fn get_conferences(
        &self,
        affinity: &str,
    ) -> Result<PremierConferencesResponse, ValError> {
        let url = format!(
            "{}/premier/v1/affinities/{affinity}/conferences",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getConferences", 200)?;
        resp.json("premier.getConferences")
    }

    pub async fn get_roster(&self, roster_id: &str) -> Result<PremierRosterResponse, ValError> {
        let url = format!(
            "{}/premier/v2/rosters/{roster_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getRoster", 200)?;
        resp.json("premier.getRoster")
    }

    pub async fn get_roster_match_history(
        &self,
        roster_id: &str,
    ) -> Result<PremierRosterMatchHistoryResponse, ValError> {
        let url = format!(
            "{}/premier/v1/rosters/{roster_id}/matchhistory",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getRosterMatchHistory", 200)?;
        resp.json("premier.getRosterMatchHistory")
    }

    pub async fn get_roster_public_info(
        &self,
        roster_id: &str,
    ) -> Result<PremierRosterPublicInfoResponse, ValError> {
        let url = format!(
            "{}/premier/v2/rosters/{roster_id}/publicInfo",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.getRosterPublicInfo", 200)?;
        resp.json("premier.getRosterPublicInfo")
    }

    pub async fn set_roster_customization(
        &self,
        roster_id: &str,
        body: &SetPremierRosterCustomizationBody,
    ) -> Result<serde_json::Value, ValError> {
        let url = format!(
            "{}/premier/v1/rosters/{roster_id}/customization",
            self.api.pd_url().await?
        );
        let req = RequestSpec::put(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(body)?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("premier.setRosterCustomization", 200)?;
        resp.json("premier.setRosterCustomization")
    }
}
