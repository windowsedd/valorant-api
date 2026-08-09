---
name: valorant-api-migrate
description: >
  Migration guide for upgrading from the old flat @windowsed1225/valorant-api API to
  the new namespaced API. Use this skill whenever the user mentions migrating, upgrading,
  breaking changes, old API methods, "cookiesReAuth", "QRCodeAuth", "getPlayerMMR",
  "getStoreOffers", "getPartyByPlayer", or any flat api.* call that no longer exists.
  Also trigger when the user gets a "not a function" or "undefined" error on an api.* call
  that looks like it came from the old flat-style API. Trigger on phrases like "migrate",
  "breaking change", "old api", "upgrade valorant-api", "how do I update my code".
---

# Migration — Old Flat API → Namespaced API

## Imports

| Old                   | New       |
| --------------------- | --------- |
| `QRCodeAuth`          | `QRAuth`  |
| _(no version export)_ | `version` |

```ts
// Before
import { API, ValError, QRCodeAuth } from "@windowsedd/valorant-api";

// After
import { API, ValError, QRAuth, version } from "@windowsedd/valorant-api";
```

---

## Auth

```ts
// cookiesReAuth → auth.cookieReauth
await api.cookiesReAuth("ssid=...;");         // Before
await api.auth.cookieReauth("ssid=...;");     // After

// Manual token setup — 5 lines → 1 call
api.data.access_token       = accessToken;    // Before (×5)
api.data.entitlements_token = entitlementsToken;
api.data.puuid              = puuid;
api.region                  = "ap";
await api.getClientVersion();

await api.init({ accessToken, entitlementsToken, puuid, region: "ap" }); // After

// getEntitlementToken — returned object → returns string
const token = (await api.getEntitlementToken(at)).entitlements_token;  // Before
const token = await api.auth.getEntitlementToken(at);                   // After

// getRegion
await api.getRegion();          // Before
await api.auth.getRegion();     // After

// getPASToken (XMPP)
await Authorization.fetchPas(accessToken);   // Before (separate import)
await api.auth.getPASToken(accessToken);     // After

// QR Code — manual polling loop → one call
const countryCode = process.env.COUNTRY_CODE ?? "US";
await api.qrcode.login(countryCode, async (url) => {
    console.log(await qrcode.toString(url, { type: "terminal", small: true }));
});
// api.data and api.region are set automatically after scan
```

---

## Method renames — all namespaces

```ts
// PLAYER
api.getPlayerMMR(puuid)            →  api.player.getMMR(puuid)
api.getPlayerLoadout(puuid)        →  api.player.getLoadout(puuid)
api.setPlayerLoadout(puuid, body)  →  api.player.setLoadout(puuid, body)
api.getAccountXp(puuid)            →  api.player.getAccountXp(puuid)
api.getPlayerSettings()            →  api.player.getSettings()
api.savePlayerSettings(body)       →  api.player.saveSettings(body)
api.getSession(puuid)              →  api.player.getSession(puuid)
api.getPlayerNames(puuids)         →  api.player.getNames(puuids)
api.findPlayerAlias(name, tag)     →  api.player.findAlias(name, tag)
api.getContract(puuid)             →  api.player.getContract(puuid)

// MATCHES
api.getPlayerMatchHistory(puuid)         →  api.matches.getHistory(puuid)
api.getPlayerCompetitiveHistory(puuid)   →  api.matches.getCompetitiveHistory(puuid)
api.getLeaderboard(seasonId)             →  api.matches.getLeaderboard(seasonId)
api.getReplayInfo(puuid, type, ids)      →  api.matches.getReplayInfo(puuid, type, ids)
// NEW: full post-match data             →  api.matches.getDetails(matchId)

// STORE
api.getStoreOffers(puuid)         →  api.store.getStorefront(puuid)
api.getWallet(puuid)              →  api.store.getWallet(puuid)
api.getEntitlements(puuid)        →  api.store.getEntitlements(puuid)
api.getPurchaseHistory(cookies)   →  api.store.getPurchaseHistory(cookies)
api.getFavorites(puuid)           →  api.store.getFavorites(puuid)

// PARTY
api.getPartyByPlayer(puuid)                →  api.party.getByPlayer(puuid)
api.getParty(partyId)                      →  api.party.get(partyId)
api.removePlayerFromParty(puuid)           →  api.party.removePlayer(puuid)
api.setMemberReady(partyId, puuid, ready)  →  api.party.setMemberReady(partyId, puuid, ready)
api.changeQueue(partyId, queueId)          →  api.party.changeQueue(partyId, queueId)
api.enterMatchmakingQueue(partyId)         →  api.party.enterMatchmakingQueue(partyId)
api.leaveMatchmakingQueue(partyId)         →  api.party.leaveMatchmakingQueue(partyId)
api.inviteToParty(partyId, name, tag)      →  api.party.invite(partyId, name, tag)
api.generateInviteCode(partyId)            →  api.party.generateCode(partyId)
api.joinPartyByCode(code)                  →  api.party.joinByCode(code)
api.startCustomGame(partyId)               →  api.party.startCustomGame(partyId)

// PREGAME
api.getPregamePlayer(puuid)              →  api.pregame.getPlayer(puuid)
api.getPregameMatch(matchId)             →  api.pregame.getMatch(matchId)
api.selectCharacter(matchId, agentId)    →  api.pregame.selectCharacter(matchId, agentId)
api.lockCharacter(matchId, agentId)      →  api.pregame.lockCharacter(matchId, agentId)
api.dodgeMatch(matchId)                  →  api.pregame.quit(matchId)

// COREGAME
api.getCoregamePlayer(puuid)    →  api.coregame.getPlayer(puuid)
api.getCoregameMatch(matchId)   →  api.coregame.getMatch(matchId)
api.quitMatch(puuid, matchId)   →  api.coregame.quit(puuid, matchId)

// RESTRICTIONS (all new in namespaced API)
api.getPenalties()   →  api.restrictions.getPenalties()
// NEW             →  api.restrictions.getPlayerInterventions()
// NEW             →  api.restrictions.getPlayerReportToken(matchId, puuid)
// NEW             →  api.restrictions.getPlayerAvoidList()
```

---

## Error handling

The old API silently returned garbage data on HTTP errors. The new API **throws `ValError`**.

```ts
// Before — no error, undefined fields, console.assert in the log
const mmr = await api.getPlayerMMR(puuid);

// After — explicit throw
import { ValError } from "@windowsedd/valorant-api";
try {
    const mmr = await api.player.getMMR(puuid);
} catch (e) {
    if (e instanceof ValError) {
        console.error(e.message); // "player.getMMR returned HTTP 403"
        console.error(e.data);    // raw response object
    }
}
```

---

## Before / after — complete example

```ts
// ── BEFORE ────────────────────────────────────────────────────
import { API, QRCodeAuth } from "@windowsedd/valorant-api";
const api = new API();
await api.cookiesReAuth("ssid=...;");
const mmr     = await api.getPlayerMMR(api.data.puuid!);
const history = await api.getPlayerMatchHistory(api.data.puuid!);
const shop    = await api.getStoreOffers(api.data.puuid!);
const party   = await api.getPartyByPlayer(api.data.puuid!);

// ── AFTER ─────────────────────────────────────────────────────
import { API, version } from "@windowsedd/valorant-api";
console.log("using", version);
const api = new API();
await api.auth.cookieReauth("ssid=...;");
const puuid   = api.data.puuid!;
const mmr     = await api.player.getMMR(puuid);
const history = await api.matches.getHistory(puuid);
const shop    = await api.store.getStorefront(puuid);
const party   = await api.party.getByPlayer(puuid);
```
