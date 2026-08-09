//! Port of `EsportsNamespace` (src/core/api.ts:717-737).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::esport::{
    EsportsMatchesBody, EsportsMatchesResponse, EsportsUpcomingMatchesResponse,
};
use url::form_urlencoded;

pub struct EsportsNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> EsportsNamespace<'a> {
    pub async fn get_upcoming_matches(
        &self,
        league_ids: &[String],
        locale: Option<&str>,
        sport: &str,
    ) -> Result<EsportsUpcomingMatchesResponse, ValError> {
        let mut params = form_urlencoded::Serializer::new(String::new());
        params.append_pair("leagueID", &league_ids.join(","));
        params.append_pair("sport", sport);
        if let Some(locale) = locale {
            params.append_pair("locale", locale);
        }
        let url = format!(
            "{}/esports-service/v2/upcomingMatches?{}",
            self.api.pd_url().await?,
            params.finish()
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("esport.getUpcomingMatches", 200)?;
        resp.json("esport.getUpcomingMatches")
    }

    pub async fn get_matches(
        &self,
        match_ids: &[String],
        locale: Option<&str>,
        sport: &str,
    ) -> Result<EsportsMatchesResponse, ValError> {
        let mut params = form_urlencoded::Serializer::new(String::new());
        params.append_pair("sport", sport);
        if let Some(locale) = locale {
            params.append_pair("locale", locale);
        }
        let url = format!(
            "{}/esports-service/v2/matches?{}",
            self.api.pd_url().await?,
            params.finish()
        );
        let req = RequestSpec::post(url)
            .header_map(self.api.auth_headers().await?)
            .json_body(&EsportsMatchesBody {
                MATCHIDS: match_ids.to_vec(),
            })?;
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("esport.getMatches", 200)?;
        resp.json("esport.getMatches")
    }
}
