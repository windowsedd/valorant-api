//! Port of `BloomlineNamespace` (src/core/api.ts).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::bloomline::{
    BloomlineModuleUpdate, BloomlinePlayerResponse, BloomlineValidQueuesResponse,
    UpdateBloomlineBonsaiBody,
};

pub struct BloomlineNamespace<'a> {
    pub(crate) api: &'a Api,
}

/// Bloomline expects IDs as uppercase hex with no dashes.
fn to_bloomline_id(id: &str) -> String {
    id.replace('-', "").to_uppercase()
}

impl<'a> BloomlineNamespace<'a> {
    /// Bloomline (agent progression) for every agent. `BonsaiID` is the agent UUID.
    pub async fn get_player(&self, puuid: &str) -> Result<BloomlinePlayerResponse, ValError> {
        let url = format!("{}/bloomline/v0/players/{puuid}", self.api.pd_url().await?);
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("bloomline.getPlayer", 200)?;
        resp.json("bloomline.getPlayer")
    }

    /// Bloomline for one agent, including `NumberModules` (agent stats).
    pub async fn get_bonsai(
        &self,
        puuid: &str,
        agent_id: &str,
    ) -> Result<BloomlinePlayerResponse, ValError> {
        let url = format!(
            "{}/bloomline/v0/players/{puuid}/bonsai/{agent_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("bloomline.getBonsai", 200)?;
        resp.json("bloomline.getBonsai")
    }

    /// Update an agent's Bloomline cosmetics and stat modules.
    pub async fn update_bonsai(
        &self,
        puuid: &str,
        agent_id: &str,
        body: &UpdateBloomlineBonsaiBody,
    ) -> Result<BloomlinePlayerResponse, ValError> {
        let normalized = UpdateBloomlineBonsaiBody {
            bonsai_id: to_bloomline_id(&body.bonsai_id),
            hype_id: to_bloomline_id(&body.hype_id),
            background_id: to_bloomline_id(&body.background_id),
            clip_id: to_bloomline_id(&body.clip_id),
            border_id: to_bloomline_id(&body.border_id),
            module_updates: body
                .module_updates
                .iter()
                .map(|m| BloomlineModuleUpdate {
                    id: to_bloomline_id(&m.id),
                    kind: to_bloomline_id(&m.kind),
                    item: to_bloomline_id(&m.item),
                })
                .collect(),
        };
        let url = format!(
            "{}/bloomline/v0/players/{puuid}/bonsai/{agent_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&normalized)?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("bloomline.updateBonsai", 200)?;
        resp.json("bloomline.updateBonsai")
    }

    /// Queues that progress Bloomline / track a performance score.
    pub async fn get_valid_queues(&self) -> Result<BloomlineValidQueuesResponse, ValError> {
        let url = format!(
            "{}/bloomline/v0/config/valid-queues",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("bloomline.getValidQueues", 200)?;
        resp.json("bloomline.getValidQueues")
    }
}

#[cfg(test)]
mod tests {
    use super::to_bloomline_id;

    #[test]
    fn normalizes_uuid() {
        assert_eq!(
            to_bloomline_id("0e38b510-41a8-5780-5e8f-568b2a4f2d6c"),
            "0E38B51041A857805E8F568B2A4F2D6C"
        );
    }
}
