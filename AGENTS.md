# AGENTS.md

Knowledge base for AI agents working in this repository.

## Project

`@windowsed1225/valorant-api` is an unofficial ESM TypeScript library for the VALORANT in-game APIs, the Riot XMPP social layer, and community esports data (vlr.gg). It targets Bun/Node TypeScript consumers, publishes built ESM + declarations from `dist/`, and keeps source under `src/`.

## Commands

- Install: `bun install`
- Type-check: `bun x tsc --noEmit`
- Build: `bun run build` (`tsup src/index.ts src/cli.ts --format esm --dts --out-dir dist`)
- Publish: bump `package.json` and/or `rust-api/Cargo.toml` and push to `master` — `.github/workflows/publish.yml` publishes any version not yet on npm/crates.io, then creates the tag + GitHub Release (`v1.2.3` for npm, `crate-v0.1.2` for the crate). npm uses trusted publishing (OIDC, no token); crates.io uses secret `CARGO_REGISTRY_TOKEN`. Locally: `bun run release`.

`tsconfig.json` is strict, uses `moduleResolution: "bundler"`, and has `noEmit: true`.

## Important Files

- `src/index.ts` — public package exports. Keep aligned with README and generated declarations.
- `src/core/api.ts` — main `API` class and all authenticated REST namespaces.
- `src/core/request.ts` — custom HTTPS wrapper with Riot/Cloudflare headers, TLS ciphers, and response shape.
- `src/core/qr-auth.ts` — QR auth flow.
- `src/cli.ts` — `valorant-api` bin: QR `login` (Riot Mobile; `login start`/`login wait` two-step for agents) or `login --cookie` (ssid reauth); auto-loads the Muse.ai egress CA, saved creds at `~/.valorant-api/credentials.json`, and a generic `<namespace> <method> [args]` dispatcher over `API` namespaces (reflection, so new methods need no CLI changes).
- `src/core/local.ts` — local Riot Client lockfile/token access.
- `src/core/error.ts` — `ValError`.
- `src/core/tracker.ts` — cheerio scraper for tracker.gg profiles (no auth).
- `src/vlr/` — cheerio scraper for vlr.gg esports data (no auth); `VLR` class in `index.ts`, types in `type.ts`.
- `src/types/` and `src/typing/` — API data types (smaller vs. larger structured typings).
- `src/xmpp/` — Riot XMPP client, auth, friends, presence, MUC, helpers, content maps.
- `.agents/skills/valorant-cli/` — agent skill for the CLI (`SKILL.md` + `skill.yaml` for Muse.ai custom skills; also read by Claude Code/Codex/Muse Code). Keep in sync with `src/cli.ts`.
- `README.md`, `MIGRATE.md` — user-facing docs.

## Public API Shape

Prefer the namespaced API. Do not reintroduce old flat methods unless explicitly maintaining compatibility.

- Auth `api.auth.*`, Player `api.player.*`, Matches `api.matches.*`, Store `api.store.*`, Party `api.party.*`
- Agent select `api.pregame.*`, Live match `api.coregame.*`, Custom games `api.customgame.*`
- Esports `api.esport.*`, Premier `api.premier.*`, Restrictions `api.restrictions.*`, QR auth `api.qrcode.*`
- Goldstars `api.goldstars.*`, Activities/join links `api.activities.*`, Mailbox `api.mailbox.*` (activities + mailbox use the SGP cluster via the `sgp` getter)
- Bloomline (agent progression) `api.bloomline.*` — update bodies take IDs as uppercase dash-less hex; `updateBonsai` normalizes them

Root exports: `API`, `ValError`, `QRAuth`, `VLR`, `region`, `ItemType`, `utils`, `xmpp`, `local`, `typing/*`, vlr types, and `version`.

## XMPP (`xmpp.ValorantXmppClient`)

`src/xmpp/` covers friends, presence, match MUC chat, XML object handling, content maps, and request helpers.

Key exports from `xmpp.*`: `ValorantXmppClient`, `XmppRegions`, `Endpoints`, `GenericRequest`, `Builders`, `formatPresence`.

### Events

| Event | Payload | When |
| --- | --- | --- |
| `ready` | — | login + session established |
| `roster` | `Friend[]` | initial friends list received |
| `presence` | `PresenceOutput` | any friend presence update |
| `message` | `messageOutput` | 1-to-1 `chat` message received |
| `matchmessage` | `matchMessageOutput` | MUC `groupchat` message received |
| `iq` | raw IQ stanza | any IQ received |
| `incomingRequest` | raw stanza | incoming friend request |
| `error` | `Error` | connection or protocol error |

### Methods

```ts
// Auth
await client.login({ ssidCookie?: string, accessToken?: string, entitlementsToken?: string, local?: boolean, onQrCode?: fn })

// Friends
await client.fetchFriends()                        // Friend[]
await client.sendFriendRequest(name, tagline)
await client.acceptFriendRequest(puuid)
await client.removeFriendOutgoing(jid)
await client.acceptAllFriendRequests()
await client.removeAllSentRequests()

// Chat
await client.sendMessage(jid, content)             // 1-to-1 chat

// Match MUC (fields from api.coregame.getMatch())
await client.joinMatchMuc(mucJid, matchToken?)     // join AllMUCName or TeamMUCName
await client.leaveMatchMuc(mucJid)
await client.sendMucMessage(mucJid, content)       // groupchat message

// Presence
await client.sendPresence()

client.end()
```

### `matchMessageOutput` type

```ts
interface matchMessageOutput {
    body: string;
    room: string;        // bare MUC JID, e.g. "matchId-blue@ares-coregame.jp1.pvp.net"
    senderNick: string;  // sender PUUID (nick within the MUC)
    id: string;
    type: "groupchat";
}
```

### MUC usage pattern

```ts
const match = await api.coregame.getMatch(matchId);
await client.joinMatchMuc(match.TeamMUCName, match.TeamMatchToken);
await client.joinMatchMuc(match.AllMUCName, match.TeamMatchToken);
client.on("matchmessage", (msg) => console.log(msg.room, msg.senderNick, msg.body));
await client.sendMucMessage(match.TeamMUCName, "hello team");
await client.leaveMatchMuc(match.TeamMUCName);
```

> `TeamVoiceID` is for Vivox in-game voice — a separate SIP-based protocol not covered by this library.

### XML object builders (`src/xmpp/client/xml-objects.ts`)

`joinMuc(mucJid, nick, matchToken?)`, `leaveMuc(mucJid, nick)`, `sendMucMessage(content, mucJid)`, `sendMessage(content, jid, domain)`, `sendFriendRequest(name, tagline)`, `acceptFriendRequest(puuid)`, `removeOutgoingFriendRequest(jid)`, `fetchFriends()`, `mechanism(accessToken, pasToken)`, `setupSession()`, `rxep()`, `clientName()`, `xmlDeclaration(region)`.

## vlr.gg (`VLR`)

`VLR` scrapes the public vlr.gg site — no Riot auth required. HTML parsing means return shapes can break if vlr.gg changes its markup; keep selectors and `src/vlr/type.ts` in sync.

Methods: `getPlayers()`, `getRankings(region)`, `getEvents()`, `getEvent(url)`, `getUpcomingMatches()`, `getMatchResults()`, `getMatch(url)`.

## Implementation Notes

- Keep endpoint wrappers small and typed. Add response/body types under `src/types` or `src/typing` before widening public returns to `any`.
- In `src/core/api.ts`, validate HTTP status with `assertOk(req, "namespace.method", expectedStatus?)`.
- Throw `ValError` on unexpected HTTP responses instead of logging and returning partial data.
- Authenticated methods rely on `api.data.access_token`, `api.data.entitlements_token`, `api.data.puuid`, `api.region`, and `api.client_version`; auth helpers must keep these coherent.
- `api.init({ accessToken, entitlementsToken, puuid, region })` is the preferred manual setup and auto-fetches client version.
- Keep README, `MIGRATE.md`, and `.claude/skills/` synchronized when public method names, exports, or auth flows change.
- Never commit real Riot cookies, access/entitlements tokens, PUUIDs, or lockfile contents.
- Tests/examples that hit Riot services need live credentials, a running Riot Client, or network access — say so rather than fabricating verification.

## Documentation Rules

- Use `QRAuth` (not `QRCodeAuth`), `api.auth.cookieReauth(...)` (not `api.cookiesReAuth(...)`).
- `api.auth.getEntitlementToken(...)` returns the token string directly; `api.auth.getPASToken(...)` for XMPP affinity.
- Prefer `const puuid = api.data.puuid!` after authentication in examples.

## Workflow

1. Read `README.md`, `MIGRATE.md`, and the relevant source before changing public behavior.
2. After edits, run `bun x tsc --noEmit` and `bun run build` when possible.
3. For consumer-code questions, refer to `.claude/skills/valorant-api/`.
4. For migration questions, refer to `.claude/skills/valorant-api-migrate/`.
