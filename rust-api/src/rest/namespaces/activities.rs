//! Port of `ActivitiesNamespace` (src/core/api.ts).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::activities::{
    ActivityLookupBody, ActivityLookupResponse, SharedJoinLinkResponse,
};

pub struct ActivitiesNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> ActivitiesNamespace<'a> {
    /// Resolve a party's activity ID (needed for join links).
    pub async fn lookup(&self, party_id: &str) -> Result<ActivityLookupResponse, ValError> {
        let url = format!("{}/activities/v1/lookup", self.api.sgp_url().await?);
        let body = ActivityLookupBody {
            product: "valorant".to_string(),
            party: party_id.to_string(),
        };
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&body)?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("activities.lookup", 200)?;
        resp.json("activities.lookup")
    }

    /// Create a shareable join code / `smart_url` for an activity.
    pub async fn create_join_link(
        &self,
        activity_id: &str,
    ) -> Result<SharedJoinLinkResponse, ValError> {
        let url = format!(
            "{}/activities/v1/{activity_id}/join-codes/shared",
            self.api.sgp_url().await?
        );
        let req = RequestSpec::post(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok_any("activities.createJoinLink", &[200, 201])?;
        resp.json("activities.createJoinLink")
    }

    /// Revoke an activity's shared join code.
    pub async fn disable_join_link(&self, activity_id: &str) -> Result<(), ValError> {
        let url = format!(
            "{}/activities/v1/{activity_id}/join-codes/shared",
            self.api.sgp_url().await?
        );
        let req = RequestSpec::delete(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok_any("activities.disableJoinLink", &[200, 204])
    }
}
