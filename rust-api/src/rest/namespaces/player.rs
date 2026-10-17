//! Port of `PlayerNamespace` (src/core/api.ts:473-556).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::player::{
    AccountXpResponse, ContractMatchResponse, ContractsResponse, GetAliasResponse,
    GetPlayerSettings, GetPlayersNameResponse, GetSessionResponse, PlayerLoadoutResponse,
    PlayerMmrResponse, PlayerRegionIndexResponse, SetPlayerLoadoutBody, SetPlayerLoadoutResponse,
};
use crate::typing::restrictions::PenaltiesResponse;
use serde::Serialize;

pub struct PlayerNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> PlayerNamespace<'a> {
    pub async fn get_mmr(&self, player_id: &str) -> Result<PlayerMmrResponse, ValError> {
        let url = format!("{}/mmr/v1/players/{player_id}", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getMMR", 200)?;
        resp.json("player.getMMR")
    }

    pub async fn get_loadout(&self, player_id: &str) -> Result<PlayerLoadoutResponse, ValError> {
        let url = format!(
            "{}/personalization/v3/players/{player_id}/playerloadout",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getLoadout", 200)?;
        resp.json("player.getLoadout")
    }

    pub async fn set_loadout(
        &self,
        player_id: &str,
        loadout: &SetPlayerLoadoutBody,
    ) -> Result<SetPlayerLoadoutResponse, ValError> {
        let url = format!(
            "{}/personalization/v3/players/{player_id}/playerloadout",
            self.api.pd_url().await?
        );
        let req = RequestSpec::put(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(loadout)?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.setLoadout", 200)?;
        resp.json("player.setLoadout")
    }

    pub async fn get_settings(&self) -> Result<GetPlayerSettings, ValError> {
        let req = RequestSpec::get("https://player-preferences-usw2.pp.sgp.pvp.net/playerPref/v3/getPreference/Ares.PlayerSettings")
            .header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getSettings", 200)?;
        resp.json("player.getSettings")
    }

    pub async fn save_settings(&self, body: &str) -> Result<GetPlayerSettings, ValError> {
        #[derive(Serialize)]
        struct Body<'b> {
            #[serde(rename = "type")]
            kind: &'b str,
            data: &'b str,
        }
        let req = RequestSpec::put(
            "https://player-preferences-usw2.pp.sgp.pvp.net/playerPref/v3/savePreference",
        )
        .header_map(self.api.auth_headers().await?)
        .json_body(&Body {
            kind: "Ares.PlayerSettings",
            data: body,
        })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.saveSettings", 200)?;
        resp.json("player.saveSettings")
    }

    pub async fn get_account_xp(&self, player_id: &str) -> Result<AccountXpResponse, ValError> {
        let url = format!(
            "{}/account-xp/v1/players/{player_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getAccountXp", 200)?;
        resp.json("player.getAccountXp")
    }

    pub async fn get_session(&self, player_id: &str) -> Result<GetSessionResponse, ValError> {
        let url = format!(
            "{}/session/v1/sessions/{player_id}",
            self.api.glz_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getSession", 200)?;
        resp.json("player.getSession")
    }

    pub async fn get_penalties(&self) -> Result<PenaltiesResponse, ValError> {
        let url = format!("{}/restrictions/v3/penalties", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getPenalties", 200)?;
        resp.json("player.getPenalties")
    }

    pub async fn get_names(
        &self,
        player_ids: &[String],
    ) -> Result<Vec<GetPlayersNameResponse>, ValError> {
        let url = format!("{}/name-service/v2/players", self.api.pd_url().await?);
        let req = RequestSpec::put(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&player_ids)?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getNames", 200)?;
        resp.json("player.getNames")
    }

    /// Returns `Ok(None)` on HTTP 404 (no matching alias), matching TS's `findAlias`.
    pub async fn find_alias(
        &self,
        game_name: &str,
        tag_line: Option<&str>,
    ) -> Result<Option<Vec<GetAliasResponse>>, ValError> {
        let mut url = format!("https://api.account.riotgames.com/aliases/v1/aliases?gameName={game_name}&startIndex=10");
        if let Some(tag) = tag_line {
            url.push_str(&format!("&tagLine={}", urlencoding::encode(tag)));
        }
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        if resp.status == 404 {
            return Ok(None);
        }
        resp.assert_ok("player.findAlias", 200)?;
        Ok(Some(resp.json("player.findAlias")?))
    }

    pub async fn get_contract(&self, player_id: &str) -> Result<ContractsResponse, ValError> {
        let url = format!(
            "{}/contracts/v1/contracts/{player_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getContract", 200)?;
        resp.json("player.getContract")
    }

    /// Activate a special (agent/event) contract.
    pub async fn activate_contract(
        &self,
        player_id: &str,
        contract_id: &str,
    ) -> Result<ContractsResponse, ValError> {
        let url = format!(
            "{}/contracts/v1/contracts/{player_id}/special/{contract_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.activateContract", 200)?;
        resp.json("player.activateContract")
    }

    /// Contract, mission, XP and Kingdom Credit progress earned in one match.
    pub async fn get_contract_match(
        &self,
        player_id: &str,
        match_id: &str,
    ) -> Result<ContractMatchResponse, ValError> {
        let url = format!(
            "{}/contracts/v1/players/{player_id}/matches/{match_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getContractMatch", 200)?;
        resp.json("player.getContractMatch")
    }

    /// Per-map ratings (region index) for an act.
    pub async fn get_region_index(
        &self,
        player_id: &str,
        season_id: &str,
    ) -> Result<PlayerRegionIndexResponse, ValError> {
        let url = format!(
            "{}/region-index/v1/players/{player_id}?seasonID={}",
            self.api.pd_url().await?,
            urlencoding::encode(season_id)
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("player.getRegionIndex", 200)?;
        resp.json("player.getRegionIndex")
    }
}
