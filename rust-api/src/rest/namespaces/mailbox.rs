//! Port of `MailboxNamespace` (src/core/api.ts).

use crate::error::ValError;
use crate::http::RequestSpec;
use crate::rest::Api;
use crate::typing::mailbox::{Mail, MailboxQuery, MailboxResponse};

pub struct MailboxNamespace<'a> {
    pub(crate) api: &'a Api,
}

impl<'a> MailboxNamespace<'a> {
    /// In-game mail for the authenticated player (`puuid` must be your own).
    pub async fn get_all(
        &self,
        puuid: &str,
        query: &MailboxQuery,
    ) -> Result<MailboxResponse, ValError> {
        let mut params = Vec::new();
        if let Some(count) = query.count {
            params.push(format!("count={count}"));
        }
        if let Some(start_index) = query.start_index {
            params.push(format!("startIndex={start_index}"));
        }
        for state in &query.included_states {
            params.push(format!("includedStates={}", urlencoding::encode(state)));
        }
        let qs = if params.is_empty() {
            String::new()
        } else {
            format!("?{}", params.join("&"))
        };
        let url = format!(
            "{}/mailbox/v1/{puuid}/product/valorant{qs}",
            self.api.sgp_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("mailbox.getAll", 200)?;
        resp.json("mailbox.getAll")
    }

    pub async fn get(&self, puuid: &str, mail_id: &str) -> Result<Mail, ValError> {
        let url = format!(
            "{}/mailbox/v1/{puuid}/mail/{mail_id}",
            self.api.sgp_url().await?
        );
        let req = RequestSpec::get(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok("mailbox.get", 200)?;
        resp.json("mailbox.get")
    }

    pub async fn delete(&self, puuid: &str, mail_id: &str) -> Result<(), ValError> {
        let url = format!(
            "{}/mailbox/v1/{puuid}/mail/{mail_id}",
            self.api.sgp_url().await?
        );
        let req = RequestSpec::delete(url).header_map(self.api.auth_headers().await?);
        let resp = self.api.http.send(req, false).await?;
        resp.assert_ok_any("mailbox.delete", &[200, 204])
    }
}
