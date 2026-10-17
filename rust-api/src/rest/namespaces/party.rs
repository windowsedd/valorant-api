//! Port of `PartyNamespace` (src/core/api.ts:558-715).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::party::{
    PartyPlayerResponse, PartyResponse, PartyTokenResponse, SetCustomGameSettingsBody,
    SoloExperienceGameType,
};
use serde::Serialize;

pub struct PartyNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> PartyNamespace<'a> {
    pub async fn get(&self, party_id: &str) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}",
            self.api.glz_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.get", 200)?;
        resp.json("party.get")
    }

    pub async fn get_by_player(&self, player_id: &str) -> Result<PartyPlayerResponse, ValError> {
        let url = format!(
            "{}/parties/v1/players/{player_id}",
            self.api.glz_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.getByPlayer", 200)?;
        resp.json("party.getByPlayer")
    }

    pub async fn remove_player(&self, puuid: &str) -> Result<(), ValError> {
        let url = format!("{}/parties/v1/players/{puuid}", self.api.glz_url().await?);
        let req = RequestSpec::delete(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.removePlayer", 200)
    }

    /// Start the range, bot training, tutorial, or a replay. `module` is empty for most game types
    /// (e.g. `Aimbots_spawn` for the range).
    pub async fn start_solo_experience(
        &self,
        puuid: &str,
        game_type: SoloExperienceGameType,
        module: &str,
    ) -> Result<PartyPlayerResponse, ValError> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'b> {
            game_type: SoloExperienceGameType,
            module: &'b str,
        }
        let url = format!(
            "{}/parties/v1/players/{puuid}/startsoloexperience",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&Body { game_type, module })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.startSoloExperience", 200)?;
        resp.json("party.startSoloExperience")
    }

    pub async fn set_member_ready(
        &self,
        party_id: &str,
        puuid: &str,
        ready: bool,
    ) -> Result<PartyResponse, ValError> {
        #[derive(Serialize)]
        struct Body {
            ready: bool,
        }
        let url = format!(
            "{}/parties/v1/parties/{party_id}/members/{puuid}/setReady",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&Body { ready })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.setMemberReady", 200)?;
        resp.json("party.setMemberReady")
    }

    pub async fn refresh_competitive_tier(
        &self,
        party_id: &str,
        puuid: &str,
    ) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/members/{puuid}/refreshCompetitiveTier",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.refreshCompetitiveTier", 200)?;
        resp.json("party.refreshCompetitiveTier")
    }

    pub async fn refresh_player_identity(
        &self,
        party_id: &str,
        puuid: &str,
    ) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/members/{puuid}/refreshPlayerIdentity",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.refreshPlayerIdentity", 200)?;
        resp.json("party.refreshPlayerIdentity")
    }

    pub async fn refresh_pings(
        &self,
        party_id: &str,
        puuid: &str,
    ) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/members/{puuid}/refreshPings",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.refreshPings", 200)?;
        resp.json("party.refreshPings")
    }

    pub async fn change_queue(
        &self,
        party_id: &str,
        queue_id: &str,
    ) -> Result<PartyResponse, ValError> {
        #[derive(Serialize)]
        struct Body<'b> {
            #[serde(rename = "queueId")]
            queue_id: &'b str,
        }
        let url = format!(
            "{}/parties/v1/parties/{party_id}/queue",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&Body { queue_id })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.changeQueue", 200)?;
        resp.json("party.changeQueue")
    }

    pub async fn start_custom_game(&self, party_id: &str) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/startcustomgame",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.startCustomGame", 200)?;
        resp.json("party.startCustomGame")
    }

    pub async fn enter_matchmaking_queue(&self, party_id: &str) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/matchmaking/join",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.enterMatchmakingQueue", 200)?;
        resp.json("party.enterMatchmakingQueue")
    }

    pub async fn leave_matchmaking_queue(&self, party_id: &str) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/matchmaking/leave",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.leaveMatchmakingQueue", 200)?;
        resp.json("party.leaveMatchmakingQueue")
    }

    pub async fn set_accessibility(
        &self,
        party_id: &str,
        accessibility: PartyAccessibility,
    ) -> Result<PartyResponse, ValError> {
        #[derive(Serialize)]
        struct Body {
            accessibility: &'static str,
        }
        let url = format!(
            "{}/parties/v1/parties/{party_id}/accessibility",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&Body {
                accessibility: accessibility.as_str(),
            })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.setAccessibility", 200)?;
        resp.json("party.setAccessibility")
    }

    pub async fn set_custom_game_settings(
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
        resp.assert_ok("party.setCustomGameSettings", 200)?;
        resp.json("party.setCustomGameSettings")
    }

    pub async fn invite(
        &self,
        party_id: &str,
        name: &str,
        tagline: &str,
    ) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/invites/name/{}/tag/{}",
            self.api.glz_url().await?,
            urlencoding::encode(name),
            urlencoding::encode(tagline)
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.invite", 200)?;
        resp.json("party.invite")
    }

    pub async fn request(&self, party_id: &str) -> Result<serde_json::Value, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/request",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.request", 200)?;
        resp.json("party.request")
    }

    pub async fn decline(
        &self,
        party_id: &str,
        request_id: &str,
    ) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/request/{request_id}/decline",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.decline", 200)?;
        resp.json("party.decline")
    }

    pub async fn get_chat_token(&self, party_id: &str) -> Result<PartyTokenResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/muctoken",
            self.api.glz_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.getChatToken", 200)?;
        resp.json("party.getChatToken")
    }

    pub async fn get_voice_token(&self, party_id: &str) -> Result<PartyTokenResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/voicetoken",
            self.api.glz_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.getVoiceToken", 200)?;
        resp.json("party.getVoiceToken")
    }

    pub async fn disable_code(&self, party_id: &str) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/invitecode",
            self.api.glz_url().await?
        );
        let req = RequestSpec::delete(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.disableCode", 200)?;
        resp.json("party.disableCode")
    }

    pub async fn generate_code(&self, party_id: &str) -> Result<PartyResponse, ValError> {
        let url = format!(
            "{}/parties/v1/parties/{party_id}/invitecode",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.generateCode", 200)?;
        resp.json("party.generateCode")
    }

    pub async fn join_by_code(&self, code: &str) -> Result<PartyPlayerResponse, ValError> {
        let url = format!(
            "{}/parties/v1/players/joinbycode/{code}",
            self.api.glz_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("party.joinByCode", 200)?;
        resp.json("party.joinByCode")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyAccessibility {
    Open,
    Closed,
}

impl PartyAccessibility {
    fn as_str(self) -> &'static str {
        match self {
            PartyAccessibility::Open => "OPEN",
            PartyAccessibility::Closed => "CLOSED",
        }
    }
}
