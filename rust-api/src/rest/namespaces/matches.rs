//! Port of `MatchesNamespace` (src/core/api.ts:231-272).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::matches::LeaderboardResponse;
use crate::typing::matches::{MatchDetailsResponse, MatchReplayInfoResponse, MatchReplayInfoType};
use crate::typing::player::CompetitiveUpdatesResponse;

pub struct MatchesNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> MatchesNamespace<'a> {
    pub async fn get_history(
        &self,
        player_id: &str,
        start_index: i64,
        end_index: i64,
        queue: &str,
    ) -> Result<serde_json::Value, ValError> {
        let url = format!(
            "{}/match-history/v1/history/{player_id}?startIndex={start_index}&endIndex={end_index}&queue={queue}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("matches.getHistory", 200)?;
        resp.json("matches.getHistory")
    }

    pub async fn get_competitive_history(
        &self,
        player_id: &str,
        start_index: i64,
        end_index: i64,
    ) -> Result<CompetitiveUpdatesResponse, ValError> {
        let url = format!(
            "{}/mmr/v1/players/{player_id}/competitiveupdates?startIndex={start_index}&endIndex={end_index}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("matches.getCompetitiveHistory", 200)?;
        resp.json("matches.getCompetitiveHistory")
    }

    pub async fn get_leaderboard(
        &self,
        season_id: &str,
        start_index: i64,
        size: i64,
    ) -> Result<LeaderboardResponse, ValError> {
        let region = self.api.require_region().await?;
        let url = format!(
            "{}/mmr/v1/leaderboards/affinity/{region}/queue/competitive/season/{season_id}?startIndex={start_index}&size={size}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("matches.getLeaderboard", 200)?;
        resp.json("matches.getLeaderboard")
    }

    /// Port of `matches.getReplayInfo`, including the region -> SGP cluster hostname map
    /// (api.ts:257).
    pub async fn get_replay_info(
        &self,
        puuid: &str,
        kind: MatchReplayInfoType,
        match_ids: &[String],
    ) -> Result<MatchReplayInfoResponse, ValError> {
        let region = self.api.require_region().await?;
        let cluster = match region.as_str() {
            "eu" => "euc1",
            "na" | "br" | "latam" => "usw2",
            "ap" => "apse1",
            "kr" => "apne1",
            _ => "usw2",
        };
        let query = match_ids
            .iter()
            .map(|id| format!("id={}", urlencoding::encode(id)))
            .collect::<Vec<_>>()
            .join("&");
        let kind = kind.as_str();
        let url = format!(
            "https://{cluster}.pp.sgp.pvp.net/match-history-query/v3/products/valorant/players/{puuid}/infoTypes/{kind}?{query}"
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("matches.getReplayInfo", 200)?;
        resp.json("matches.getReplayInfo")
    }

    pub async fn get_details(&self, match_id: &str) -> Result<MatchDetailsResponse, ValError> {
        let url = format!(
            "{}/match-details/v1/matches/{match_id}",
            self.api.pd_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("matches.getDetails", 200)?;
        resp.json("matches.getDetails")
    }
}
