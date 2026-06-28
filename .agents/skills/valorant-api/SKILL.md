---
name: valorant-api
description: >
  Guide for writing TypeScript/Bun code using the @windowsed1225/valorant-api package.
  Use this skill whenever the user wants to write scripts, bots, or tools that interact
  with VALORANT game data — player stats, match history, rank/MMR, the in-game store,
  party management, pre-game or live match state, or the Riot XMPP social layer (friends,
  presence, chat). Also use when the user asks about Riot authentication (cookie reauth,
  QR code login, username+password with captcha, local Riot Client tokens, or manual
  token setup), error handling with ValError, or any namespace under the api.* object.
  Trigger on phrases like "valorant api", "riot api", "get player rank", "match history",
  "api.player", "api.matches", "ValorantXmppClient", "cookieReauth", etc.
---

# @windowsed1225/valorant-api

Unofficial TypeScript package for VALORANT in-game APIs and the Riot XMPP social layer.
**Runtime: Bun only (ESM).**

## Installation

```sh
bun add @windowsed1225/valorant-api
```

## Imports

```ts
import { API, ValError, QRAuth, version } from "@windowsed1225/valorant-api";
import { xmpp } from "@windowsed1225/valorant-api";
import { ItemType } from "@windowsed1225/valorant-api";
import { local } from "@windowsed1225/valorant-api";
```

---

## Authentication — pick one

### 1. Cookie reauth (most common)
```ts
const api = new API();
await api.auth.cookieReauth("ssid=...;");
// api.data.puuid, api.region, api.client_version are all set
```

### 2. QR code (no password needed)
```ts
import qrcode from "qrcode";
const api = new API();
const countryCode = process.env.COUNTRY_CODE ?? "US";
await api.qrcode.login(countryCode, async (url) => {
    console.log(await qrcode.toString(url, { type: "terminal", small: true }));
    console.log("Scan with Riot Mobile app…");
});
```

### 3. Local Riot Client (VALORANT must be running)
```ts
import { local } from "@windowsed1225/valorant-api";
const client = local.LocalRiotClientAPI.initFromLockFile();
const { data } = await client.getEntitlementsToken();
// data.accessToken, data.token (entitlements JWT), data.subject (puuid)
```

### 4. Manual tokens
```ts
const api = new API();
await api.init({ accessToken, entitlementsToken, puuid, region: "ap" });
// client_version is fetched automatically
```

---

## All namespaces at a glance

For full method tables and more examples, read `references/api-reference.md`.

```ts
const puuid = api.data.puuid!;

// Player
await api.player.getMMR(puuid)          // rank + RR
await api.player.getLoadout(puuid)      // equipped skins/sprays/card/title
await api.player.getNames([puuid])      // PUUID → gameName#tag
await api.player.findAlias("Name","TAG") // search by Riot ID

// Matches
await api.matches.getHistory(puuid, 0, 20, "competitive")
await api.matches.getDetails(matchId)   // full post-match: players, rounds, kills
await api.matches.getLeaderboard(seasonId, 0, 100)

// Store
await api.store.getStorefront(puuid)    // daily/weekly shop
await api.store.getWallet(puuid)        // VP / Radianite balance
await api.store.getEntitlements(puuid)  // all owned items

// Party
await api.party.getByPlayer(puuid)
await api.party.changeQueue(partyId, "competitive")
await api.party.invite(partyId, "Name", "TAG")
await api.party.enterMatchmakingQueue(partyId)

// Live match
await api.pregame.getPlayer(puuid)      // match ID during agent-select
await api.pregame.getMatch(matchId)
await api.coregame.getPlayer(puuid)     // match ID during live match
await api.coregame.getMatch(matchId)

// Restrictions
await api.restrictions.getPenalties()
await api.restrictions.getPlayerAvoidList()

// Misc
await api.getContent()                  // maps, agents, seasons
await api.getConfig(api.region!)        // client config
```

---

## Error handling

All API methods throw `ValError` on unexpected HTTP status — never swallow errors silently:

```ts
import { ValError } from "@windowsed1225/valorant-api";

try {
    const mmr = await api.player.getMMR(puuid);
} catch (e) {
    if (e instanceof ValError) {
        console.error(e.message); // "player.getMMR returned HTTP 403"
        console.error(e.data);    // raw response
    }
}
```

---

## XMPP (friends, presence, chat)

```ts
import { xmpp } from "@windowsed1225/valorant-api";

const client = new xmpp.ValorantXmppClient({ autoReconnect: true });

// Login — pick one:
await client.login({ ssidCookie: "ssid=...;" });
await client.login({ local: true });                             // Riot Client running
await client.login({ accessToken: "eyJ...", entitlementsToken: "eyJ..." });
await client.login({ onQrCode: async url => showQr(url), countryCode: process.env.COUNTRY_CODE ?? "US" });

// Events
client.on("ready",    ()         => console.log("connected as", client.account.name));
client.on("roster",   (friends)  => console.log(friends.length, "contacts"));
client.on("presence", (presence) => { /* PresenceOutput */ });
client.on("message",  (msg)      => { /* messageOutput */ });
client.on("error",    (err)      => console.error(err));

// Actions
const friends = await client.fetchFriends();
await client.sendFriendRequest("PlayerName", "TAG");
await client.acceptFriendRequest(puuid);
await client.sendMessage(jid, "hello");
client.end();
```

---

## Key properties

```ts
api.data.puuid              // PUUID (set after any auth)
api.data.access_token       // Bearer token
api.data.entitlements_token // Entitlements JWT
api.region                  // "ap" | "na" | "eu" | "br" | "kr" | "latam"
api.client_version          // e.g. "release-09.01-shipping-..."

import { version } from "@windowsed1225/valorant-api";
console.log(version);       // package version string
```

---

## Reference

Read `references/api-reference.md` for:
- Full method tables for every namespace
- LocalRiotClientAPI full API
- ItemType enum values
- Custom presence / PresenceBuilder
- XMPP constants (Maps, Queues, Ranks)
- Quick reference cheat-sheet
