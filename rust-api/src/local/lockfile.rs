//! Port of `LocalRiotClientAPI.parseLockFile` (src/core/local.ts:84-101).
//!
//! Windows-only, matching the TS source: the default path is derived from `%LOCALAPPDATA%` and
//! no macOS/Linux lockfile location is invented. String parsing (`LockFile::from_contents`) is
//! kept platform-independent so it can be unit-tested without a Windows environment.

use crate::error::ValError;

/// Parsed `RiotClientServices` lockfile: `name:pid:port:password:https`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockFile {
    pub raw: String,
    pub name: String,
    pub pid: String,
    pub port: String,
    pub password: String,
    pub protocol: String,
}

impl LockFile {
    /// Parses raw lockfile contents. Port of the regex match in `parseLockFile`
    /// (`(.*):(.*):(.*):(.*):(.*)`), implemented as a 5-way split on `:` — equivalent for the
    /// well-formed lockfile format since none of the fields themselves contain `:`.
    pub fn from_contents(raw: &str) -> Result<Self, ValError> {
        let trimmed = raw.trim_end();
        let parts: Vec<&str> = trimmed.splitn(5, ':').collect();
        let [name, pid, port, password, protocol]: [&str; 5] = parts
            .try_into()
            .map_err(|_| ValError::LockFile(format!("malformed lockfile contents: {raw:?}")))?;
        Ok(Self {
            raw: raw.to_string(),
            name: name.to_string(),
            pid: pid.to_string(),
            port: port.to_string(),
            password: password.to_string(),
            protocol: protocol.to_string(),
        })
    }

    #[cfg(target_os = "windows")]
    pub fn default_path() -> Result<std::path::PathBuf, ValError> {
        let local_app_data = std::env::var("LOCALAPPDATA").map_err(|_| {
            ValError::LockFile("LOCALAPPDATA environment variable is not set".to_string())
        })?;
        Ok(std::path::PathBuf::from(local_app_data)
            .join("Riot Games")
            .join("Riot Client")
            .join("Config")
            .join("lockfile"))
    }

    /// Reads and parses the lockfile at `path`, or `%LOCALAPPDATA%\Riot Games\Riot Client\Config\lockfile`
    /// if `path` is `None`.
    #[cfg(target_os = "windows")]
    pub fn read(path: Option<&std::path::Path>) -> Result<Self, ValError> {
        let owned_path;
        let path = match path {
            Some(p) => p,
            None => {
                owned_path = Self::default_path()?;
                owned_path.as_path()
            }
        };
        let raw = std::fs::read_to_string(path)?;
        Self::from_contents(&raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_well_formed_lockfile() {
        let lf = LockFile::from_contents("Riot Client:12345:54321:abc123password:https").unwrap();
        assert_eq!(lf.name, "Riot Client");
        assert_eq!(lf.pid, "12345");
        assert_eq!(lf.port, "54321");
        assert_eq!(lf.password, "abc123password");
        assert_eq!(lf.protocol, "https");
    }

    #[test]
    fn trims_trailing_newline() {
        let lf = LockFile::from_contents("Riot Client:12345:54321:pw:https\n").unwrap();
        assert_eq!(lf.protocol, "https");
    }

    #[test]
    fn rejects_malformed_contents() {
        assert!(LockFile::from_contents("not-a-lockfile").is_err());
    }
}
