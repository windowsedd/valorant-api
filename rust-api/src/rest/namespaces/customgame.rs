//! Port of `CustomGameNamespace` (src/core/api.ts:348-373).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::customgame::CustomGameConfigsResponse;
use crate::typing::party::{CustomGameTeam, PartyResponse, SetCustomGameSettingsBody};
use serde::Serialize;

pub struct CustomGameNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> CustomGameNamespace<'a> {
    pub async fn get_configs(&self) -> Result<CustomGameConfigsResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/customgameconfigs",
            self.api.glz_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("customgame.getConfigs", 200)?;
        resp.json("customgame.getConfigs")
    }

    pub async fn start(&self, party_id: &str) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/startcustomgame",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("customgame.start", 200)?;
        resp.json("customgame.start")
    }

    pub async fn set_settings(
        &self,
        party_id: &str,
        settings: &SetCustomGameSettingsBody,
    ) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/customgamesettings",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(settings)?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("customgame.setSettings", 200)?;
        resp.json("customgame.setSettings")
    }

    /// Move a player to a team (or spectators/coaches) in a custom game lobby.
    pub async fn set_team(
        &self,
        party_id: &str,
        team: CustomGameTeam,
        puuid: &str,
    ) -> Result<PartyResponse, ValError> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'b> {
            player_to_put_on_team: &'b str,
        }
        let url = format!(
            "{}/parties/v1/parties/{party_id}/customgamemembership/{}",
            self.api.glz_url().await?,
            team.as_str()
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&Body {
                player_to_put_on_team: puuid,
            })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("customgame.setTeam", 200)?;
        resp.json("customgame.setTeam")
    }

    pub async fn set_moderator(
        &self,
        party_id: &str,
        puuid: &str,
        is_moderator: bool,
    ) -> Result<PartyResponse, ValError> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'b> {
            player_to_set_moderator_status: &'b str,
            moderator_status: bool,
        }
        let url = format!(
            "{}/parties/v1/parties/{party_id}/setplayermoderatorstatus",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&Body {
                player_to_set_moderator_status: puuid,
                moderator_status: is_moderator,
            })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("customgame.setModerator", 200)?;
        resp.json("customgame.setModerator")
    }

    pub async fn set_broadcast_hud(
        &self,
        party_id: &str,
        puuid: &str,
        enabled: bool,
    ) -> Result<PartyResponse, ValError> {
        #[derive(Serialize)]
        struct Body<'b> {
            #[serde(rename = "playerToSetBroadcastHUDStatus")]
            player: &'b str,
            #[serde(rename = "broadcastHUDStatus")]
            status: bool,
        }
        let url = format!(
            "{}/parties/v1/parties/{party_id}/setplayerbroadcasthudstatus",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&Body {
                player: puuid,
                status: enabled,
            })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("customgame.setBroadcastHUD", 200)?;
        resp.json("customgame.setBroadcastHUD")
    }
}
