# windowsedd-valorant-api (Rust)

Unofficial Rust client for the VALORANT in-game APIs, the Riot XMPP social layer, local Riot Client access, and vlr.gg esports data — a port of [`@windowsedd/valorant-api`](../README.md) (TypeScript).

```toml
[dependencies]
windowsedd-valorant-api = "0.1"
```

The library is imported as `valorant_api`.

## Feature flags

| Feature | Default | Covers |
|---|---|---|
| `rest` | on | Authenticated REST API (`Api`), all namespaces, QR login |
| `local` | on | Local `RiotClientServices.exe` lockfile/HTTP access (Windows-only at runtime) |
| `xmpp` | on | Riot XMPP social client (friends, presence, MUC chat). Implies `rest` — XMPP auth (cookie/token flows) calls into the REST `auth` namespace internally, same as the TS source. |
| `vlr` | on | vlr.gg esports scraper |

Disable defaults and opt into only what you need: `windowsedd-valorant-api = { version = "0.1", default-features = false, features = ["rest"] }`.

## Quick start

```rust
use valorant_api::region::Region;
use valorant_api::rest::InitTokens;
use valorant_api::Api;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = Api::new()?;
    api.init(InitTokens {
        access_token: "eyJ...".to_string(),
        entitlements_token: "eyJ...".to_string(),
        puuid: "xxx".to_string(),
        region: Region::NorthAmerica,
    })
    .await?;

    let mmr = api.player().get_mmr("xxx").await?;
    println!("{mmr:#?}");
    Ok(())
}
```

See `examples/` for more (`get_mmr.rs`, `xmpp_friends.rs`, `vlr_upcoming.rs`).

## Known gaps vs. the TypeScript package

- **TLS cipher/sigalgs pinning**: the TS `fetch()` wrapper hardcodes a specific TLS cipher suite and sigalgs list to help dodge Cloudflare fingerprinting. `reqwest` + `native-tls` has no cipher-suite API (and on Windows, the schannel backend exposes none at all) — only certificate-validation and *some* TLS-version toggles carry over. The header-based mitigation (`cookie: dummy=cookie`, `Accept-Language`) is ported losslessly.
- **TLS version floor is looser than TS's default.** TS forces `minVersion: "TLSv1.3"` on almost every request. This `reqwest`+`native-tls` combination fails to build a client at all if `min_tls_version`/`max_tls_version` is set to `TLS_1_3` (confirmed empirically — the backend only supports a `TLS_1_2` floor), so the `strict` client sets no explicit minimum. It still negotiates TLS 1.3 with any server that offers it; what's lost is TS's hard refusal to ever downgrade to 1.2.
- **Local Riot Client access is Windows-only**, matching the TS source (`%LOCALAPPDATA%` lockfile path, `C:\Riot Games\...` launch path). No macOS/Linux paths are invented.
- **No CAPTCHA-solving / username-password auto-login.** `auth().login(...)` takes an opaque caller-supplied captcha token, same as the TS `AuthNamespace`.
- **No `tracker.gg` scraper.** Not one of the four ported surfaces.

## Testing

```sh
cargo build --all-features
cargo clippy --all-features -- -D warnings
cargo test --all-features
```

Unit tests cover pure logic (URL/header building, lockfile parsing, XML stanza (de)serialization, vlr.gg HTML fixture parsing). Anything requiring live Riot credentials, a running Riot Client, or a live XMPP connection is **not** covered by the automated suite — verify those manually with real credentials.
