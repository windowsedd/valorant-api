//! Port of `src/typing/mailbox/type.ts`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mail {
    pub mail_id: String,
    /// Recipient player.
    pub puuid: String,
    /// JSON-encoded content; keys vary by mail type (e.g. `category`, `offenderRiotId`).
    pub message: String,
    pub product: String,
    #[serde(default)]
    pub region: Option<String>,
    /// e.g. `["ga-reporter-feedback-notification"]`.
    #[serde(default)]
    pub tags: Vec<String>,
    /// e.g. `ACK_REQUIRED`.
    pub mail_type: String,
    /// Observed: `NEW`, `READ`, `ACKNOWLEDGED`.
    pub state: String,
    /// Epoch milliseconds.
    pub created_at: i64,
}

pub type MailboxResponse = Vec<Mail>;

/// Optional filters for `mailbox().get_all`.
#[derive(Debug, Clone, Default)]
pub struct MailboxQuery {
    /// Max mails to return.
    pub count: Option<u32>,
    /// Index of the first mail, for pagination.
    pub start_index: Option<u32>,
    /// Only include mails in these states (e.g. `"NEW"`, `"READ"`, `"ACKNOWLEDGED"`).
    pub included_states: Vec<String>,
}
