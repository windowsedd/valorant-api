---
name: valorant-cli
description: "Check and manage the user's VALORANT account with the valorant-api CLI (npm @windowsedd/valorant-api): log in with a Riot Mobile QR link or an ssid cookie, then read rank/RR, match history and scoreboards, daily store and night market, wallet, loadout, party, agent select and live match, premier, and esports. Use when the user asks about their VALORANT stats, rank, matches, store, skins, party, or wants to log in to Riot."
---

# VALORANT CLI

Run every command as `npx -y @windowsedd/valorant-api <command>` (written as `valorant-api` below). The CLI needs Node 18 or newer. Results print as JSON on stdout. Errors go to stderr with exit code 1.

On Muse, the first calls ask the user to approve network access. That covers `registry.npmjs.org` for npx, `*.riotgames.com` for login, `*.a.pvp.net` and `*.pp.sgp.pvp.net` for game data, and `valorant-api.com` for the client version and asset names. Tell the user what each domain is for when they're asked. The CLI loads the Muse egress-proxy CA itself.

## 1. Check login

```sh
valorant-api whoami
```

- Exit 0 → logged in. Go to step 2.
- `Not logged in` or `Session expired` → log in with method A. Use method B only if the user chooses it.

### Method A: Riot Mobile QR link (default)

```sh
valorant-api login start --qr-png ~/workspace/valorant-login-qr.png
```

This prints JSON with `loginUrl` and `expiresAt` (5 minutes), and writes the QR code as a PNG. Send the user both:

- **the link**: if they're on the phone that has Riot Mobile, tapping it opens the approval screen.
- **the QR image**: if they're on a computer, they scan it with the Riot Mobile app.

Tell them to approve the login in Riot Mobile. Then run:

```sh
valorant-api login wait --timeout 60
```

- Exit 0 → logged in.
- Exit 2 → not approved yet. Run `login wait --timeout 60` again until `expiresAt`. Don't nag the user in between.
- Exit 1 with `QR code expired` → ask if they want a new link and start over.

Delete the QR PNG after login succeeds or expires.

### Method B: cookie reauth (only when the user chooses it)

If the user wants to log in with an existing Riot `ssid` cookie, they should run this themselves where they can. It reads the cookie from stdin:

```sh
valorant-api login --cookie -
```

`--cookie` accepts the bare ssid value, `ssid=...`, or a whole cookie header.

**Never ask for the cookie, an access token, or an entitlements token in chat.** If the user sends an `ssid` cookie anyway and asks you to use it:

1. Pass it on stdin with a heredoc: `valorant-api login --cookie - <<'EOF'` … `EOF`. Never put it in a command argument, an environment variable, or a file.
2. Don't repeat it in your reply. Don't put it in memory files or notes.
3. Tell them that the cookie went through the chat. Logging out of all Riot sessions (or changing the password) makes it invalid.

### After login

The CLI stores credentials in `~/.valorant-api/credentials.json`. When the access token expires, it is refreshed from the `ssid` cookie automatically, so you don't need to log in again for each call. **Never read, print, copy, or upload that file**, and never run `login --json`. To log out: `valorant-api logout`.

## 2. Find the endpoint

```sh
valorant-api list            # every namespace, method, and parameter
valorant-api list player     # one namespace
```

Namespaces: `player`, `matches`, `store`, `party`, `pregame`, `coregame`, `customgame`, `premier`, `esport`, `restrictions`, `goldstars`, `activities`, `mailbox`, `bloomline` (plus `auth`, which you don't use; see step 4). Root methods: `getContent`, `getConfig <region>`.

## 3. Call it

```sh
valorant-api <namespace> <method> [args...]
```

- Arguments are positional, in the order `list` shows. JSON is parsed (`5`, `true`, `'["a","b"]'`, `'{"k":1}'`), and everything else is a string. Single-quote JSON for the shell.
- `me` = the logged-in user's PUUID.

| User asks | Command |
| --- | --- |
| Rank / RR | `player getMMR me` |
| Recent matches | `matches getHistory me 0 10 competitive` |
| RR gained or lost per match | `matches getCompetitiveHistory me 0 10` |
| Scoreboard of a match | `matches getDetails <matchId>` |
| Today's store / night market | `store getStorefront me` |
| VP / Radianite / Kingdom Credits | `store getWallet me` |
| Account level | `player getAccountXp me` |
| Equipped skins | `player getLoadout me` |
| PUUIDs → Riot IDs | `player getNames '["<puuid>","<puuid>"]'` |
| Look up a Riot ID | `player findAlias <name> <tag>` |
| Current party | `party getByPlayer me`, then `party get <CurrentPartyID>` |
| In agent select? | `pregame getPlayer me`, then `pregame getMatch <MatchID>` |
| In a match? | `coregame getPlayer me`, then `coregame getMatch <MatchID>` |
| Penalties | `restrictions getPenalties` |

A 404 from `pregame` or `coregame` means the user isn't in that phase. Report "not in agent select" or "not in a match", not an error.

**Answer with names, not IDs.** Responses contain UUIDs for agents, maps, skins, tiers, and seasons. Resolve them with <https://valorant-api.com> (`/v1/agents`, `/v1/maps`, `/v1/weapons/skinlevels`, `/v1/competitivetiers`, `/v1/seasons`). Store offer prices are keyed by currency UUID: `85ad13f7-3d1b-5128-9eb2-7cd8ee0b5741` is VP. For rank, `CompetitiveTier` is an index into the latest `competitivetiers` table (e.g. 24 = Immortal 1).

## 4. Approval boundary

Read calls (`get*`, `find*`, `list`, `whoami`) need no confirmation. **Before any call that changes state, get the user's explicit approval for that exact action**, and say plainly what it will do:

- `store createOrder` buys an item with real currency. Name the item and price, and only proceed on a clear yes for that item.
- `pregame selectCharacter` / `lockCharacter` / `quit` and `coregame quit` act on a live match. Quitting or dodging can cause penalties and RR loss.
- All `party` and `customgame` setters: queue, ready, invite, kick, codes, accessibility, start.
- `player setLoadout` / `saveSettings` / `activateContract`, `premier setRosterCustomization`, `bloomline updateBonsai`, `activities createJoinLink` / `disableJoinLink`, `mailbox delete`.

**Don't use** the `auth` namespace (its methods print or need raw tokens), or `store getPurchaseHistory` (it needs the raw cookie). Use `whoami` for account identity.

## 5. Errors

- `<namespace>.<method> returned HTTP 400` plus a body: bad or misordered arguments. Check `list`.
- HTTP 404 on a lookup: wrong ID, or the user isn't in that game phase.
- HTTP 429: rate limited. Wait about 10 seconds and retry once.
- `Session expired`: the ssid cookie is no longer valid. Log in again (step 1).
- TLS or connection errors (`UNABLE_TO_VERIFY_LEAF_SIGNATURE`, `ECONNRESET`), or an HTTP 403 page from Cloudflare: the network path is blocking Riot. Report the exact error. Don't loop.
