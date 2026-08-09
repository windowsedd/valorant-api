//! Port of `CustomGameNamespace` (src/core/api.ts:348-373).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::customgame::CustomGameConfigsResponse;
use crate::typing::party::{PartyResponse, SetCustomGameSettingsBody};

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
}
