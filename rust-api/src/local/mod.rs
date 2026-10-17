//! Local Riot Client access — port of `src/core/local.ts`. Lockfile reading and process spawning
//! are Windows-only (matching the TS source, which hardcodes `%LOCALAPPDATA%` and
//! `C:\Riot Games\Riot Client\RiotClientServices.exe`); [`LocalRiotClientApi`] itself is
//! platform-agnostic since someone could point it at a Windows machine's IP over LAN from
//! another OS (mirroring TS's `appListenAddress` LAN option).

mod client;
mod lockfile;

pub use client::LocalRiotClientApi;
pub use lockfile::LockFile;

#[cfg(target_os = "windows")]
use crate::error::ValError;

/// Read the local RiotClientServices lockfile and construct a [`LocalRiotClientApi`] from it
/// (`127.0.0.1`, `riot` username, lockfile password). Port of `LocalRiotClientAPI.initFromLockFile`.
#[cfg(target_os = "windows")]
pub fn from_lockfile(path: Option<&std::path::Path>) -> Result<LocalRiotClientApi, ValError> {
    let lock_file = LockFile::read(path)?;
    LocalRiotClientApi::new("127.0.0.1", &lock_file.port, "riot", &lock_file.password)
}

/// Launch `RiotClientServices.exe` as a child process. Port of `LocalRiotClientAPI.launch`.
///
/// - `path`: absolute path to `RiotClientServices.exe`; defaults to `C:\Riot Games\Riot Client\RiotClientServices.exe`.
/// - `app_port`/`app_listen_address`: where the client's local webserver binds (`0.0.0.0` for LAN access).
/// - `launch_product`/`launch_patchline`: game to launch after login (e.g. `"valorant"`/`"live"`); an invalid value prevents launch.
#[cfg(target_os = "windows")]
pub fn launch(
    path: Option<&std::path::Path>,
    app_port: &str,
    app_listen_address: &str,
    launch_product: &str,
    launch_patchline: &str,
) -> std::io::Result<std::process::Child> {
    let default_path = std::path::Path::new(r"C:\Riot Games\Riot Client\RiotClientServices.exe");
    let path = path.unwrap_or(default_path);
    std::process::Command::new(path)
        .arg(format!("--launch-product={launch_product}"))
        .arg(format!("--launch-patchline={launch_patchline}"))
        .arg("--insecure")
        .arg(format!("--app-port={app_port}"))
        .arg(format!("--app-listen-address={app_listen_address}"))
        .spawn()
}
