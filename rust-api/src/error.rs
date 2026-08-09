//! Crate-wide error type, mirroring the TS package's single `ValError` class used everywhere.

/// The single error type returned by every fallible operation in this crate.
#[derive(Debug, thiserror::Error)]
pub enum ValError {
    #[error("http transport error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("{label} returned unexpected HTTP {status}")]
    UnexpectedStatus {
        label: &'static str,
        status: u16,
        body: String,
    },

    #[error("failed to parse json for {label}: {source}")]
    Json {
        label: &'static str,
        #[source]
        source: serde_json::Error,
    },

    #[error("client_version not set; call init() or refresh_client_version() first")]
    ClientVersionNotSet,

    #[error(
        "region not set; call init(), auth.cookie_reauth(), or set the region explicitly first"
    )]
    RegionNotSet,

    #[error("cookies invalid or expired")]
    CookieInvalid,

    #[error("redirect location header missing on {0}")]
    RedirectLocationMissing(&'static str),

    #[error("set-cookie header missing or malformed on {0}")]
    SetCookieMissing(&'static str),

    #[error("email is unverified; verify email to proceed")]
    EmailUnverified,

    #[error("resource not found: {0}")]
    ResourceNotFound(String),

    #[error("invalid header value: {0}")]
    InvalidHeader(#[from] reqwest::header::InvalidHeaderValue),

    #[error("failed to parse url: {0}")]
    UrlParse(#[from] url::ParseError),

    #[cfg(feature = "local")]
    #[error("local Riot Client access is only supported on Windows")]
    UnsupportedPlatform,

    #[cfg(feature = "local")]
    #[error("lockfile error: {0}")]
    LockFile(String),

    #[cfg(feature = "xmpp")]
    #[error("xmpp error: {0}")]
    Xmpp(String),

    #[cfg(feature = "xmpp")]
    #[error("xml error: {0}")]
    Xml(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}
