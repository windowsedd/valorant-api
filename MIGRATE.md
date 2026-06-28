# Migration Guide — New Namespaced API

This guide covers breaking changes from the old flat API to the current namespaced API.

---

## Imports

```ts
// Before
import { API, ValError, QRCodeAuth } from "@windowsed1225/valorant-api";

// After
import { API, ValError, QRAuth, version } from "@windowsed1225/valorant-api";
```

| Old | New |
| --- | --- |
| `QRCodeAuth` | `QRAuth` |
| *(no version export)* | `version` — package version string |

---

## Authentication

### Cookie re-auth

```ts
// Before
await api.cookiesReAuth("ssid=...;");

// After
await api.auth.cookieReauth("ssid=...;");
```

### Manual token setup

```ts
// Before (5 lines)
api.data.access_token       = accessToken;
api.data.entitlements_token = entitlementsToken;
api.data.puuid              = puuid;
api.region                  = "ap";
await api.getClientVersion();

// After (1 call)
await api.init({ accessToken, entitlementsToken, puuid, region: "ap" });
```

### Entitlement token

```ts
// Before — returned an object
const obj = await api.getEntitlementToken(accessToken);
const token = obj.entitlements_token;

// After — returns string directly
const token = await api.auth.getEntitlementToken(accessToken);
```

### Region detection

```ts
// Before
await api.getRegion();

// After
await api.auth.getRegion();
```

### QR Code auth

```ts
// Before — manual class + polling loop
import { QRCodeAuth } from "@windowsed1225/valorant-api";
const qr = new QRCodeAuth();
const { login_url, session_cookies, sdk_sid } = await qr.create_session();
showQr(login_url);
while (true) {
    await sleep(2000);
    const result = await qr.check_session(sdk_sid, session_cookies);
    if (result) { /* exchange manually… */ break; }
}

// After — one call
import qrcode from "qrcode";
const countryCode = process.env.COUNTRY_CODE ?? "US";
await api.qrcode.login(countryCode, async (url) => {
    console.log(await qrcode.toString(url, { type: "terminal", small: true }));
});
// api.data and api.region are now set

// After — low-level (create session only)
const session = await api.qrcode.create();
```

### PAS token (XMPP)

```ts
// Before
import { Authorization } from "@windowsed1225/valorant-api/xmpp/helpers/authorization";
const pasToken = await Authorization.fetchPas(accessToken);

// After
const pasToken = await api.auth.getPASToken(accessToken);
```

---

## Player methods

```ts
// Before             →  After
api.getPlayerMMR(puuid)             →  api.player.getMMR(puuid)
api.getPlayerLoadout(puuid)         →  api.player.getLoadout(puuid)
api.setPlayerLoadout(puuid, body)   →  api.player.setLoadout(puuid, body)
api.getAccountXp(puuid)             →  api.player.getAccountXp(puuid)
api.getPlayerSettings()             →  api.player.getSettings()
api.savePlayerSettings(body)        →  api.player.saveSettings(body)
api.getSession(puuid)               →  api.player.getSession(puuid)
api.getPenalties()                  →  api.player.getPenalties()  // ← also moved to api.restrictions
api.getPlayerNames(puuids)          →  api.player.getNames(puuids)
api.findPlayerAlias(name, tag)      →  api.player.findAlias(name, tag)
api.getContract(puuid)              →  api.player.getContract(puuid)
```

---

## Match methods

```ts
// Before             →  After
api.getPlayerMatchHistory(puuid)               →  api.matches.getHistory(puuid)
api.getPlayerCompetitiveHistory(puuid)         →  api.matches.getCompetitiveHistory(puuid)
api.getLeaderboard(seasonId)                   →  api.matches.getLeaderboard(seasonId)
api.getReplayInfo(puuid, type, ids)            →  api.matches.getReplayInfo(puuid, type, ids)
// (new) full post-match data                     api.matches.getDetails(matchId)
```

---

## Store methods

```ts
// Before             →  After
api.getStoreOffers(puuid)         →  api.store.getStorefront(puuid)
api.getWallet(puuid)              →  api.store.getWallet(puuid)
api.getEntitlements(puuid)        →  api.store.getEntitlements(puuid)
api.getPurchaseHistory(cookies)   →  api.store.getPurchaseHistory(cookies)
api.getFavorites(puuid)           →  api.store.getFavorites(puuid)
```

---

## Party methods

```ts
// Before             →  After
api.getPartyByPlayer(puuid)                     →  api.party.getByPlayer(puuid)
api.getParty(partyId)                           →  api.party.get(partyId)
api.removePlayerFromParty(puuid)                →  api.party.removePlayer(puuid)
api.setMemberReady(partyId, puuid, ready)       →  api.party.setMemberReady(partyId, puuid, ready)
api.changeQueue(partyId, queueId)               →  api.party.changeQueue(partyId, queueId)
api.enterMatchmakingQueue(partyId)              →  api.party.enterMatchmakingQueue(partyId)
api.leaveMatchmakingQueue(partyId)              →  api.party.leaveMatchmakingQueue(partyId)
api.inviteToParty(partyId, name, tag)           →  api.party.invite(partyId, name, tag)
api.generateInviteCode(partyId)                 →  api.party.generateCode(partyId)
api.joinPartyByCode(code)                       →  api.party.joinByCode(code)
api.startCustomGame(partyId)                    →  api.party.startCustomGame(partyId)
```

---

## Pregame / Coregame

```ts
// Before             →  After
api.getPregamePlayer(puuid)              →  api.pregame.getPlayer(puuid)
api.getPregameMatch(matchId)             →  api.pregame.getMatch(matchId)
api.selectCharacter(matchId, agentId)    →  api.pregame.selectCharacter(matchId, agentId)
api.lockCharacter(matchId, agentId)      →  api.pregame.lockCharacter(matchId, agentId)
api.dodgeMatch(matchId)                  →  api.pregame.quit(matchId)

api.getCoregamePlayer(puuid)             →  api.coregame.getPlayer(puuid)
api.getCoregameMatch(matchId)            →  api.coregame.getMatch(matchId)
api.quitMatch(puuid, matchId)            →  api.coregame.quit(puuid, matchId)
```

---

## Restrictions

```ts
// Before
api.getPenalties()                              →  api.restrictions.getPenalties()
// (new)                                           api.restrictions.getPlayerInterventions()
// (new)                                           api.restrictions.getPlayerReportToken(matchId, puuid)
// (new)                                           api.restrictions.getPlayerAvoidList()
```

---

## Error handling

All API methods now **throw `ValError`** on unexpected HTTP status codes instead of silently logging to the console.

```ts
// Before — silent failure, undefined data, console.assert log
const mmr = await api.getPlayerMMR(puuid); // returned garbage if HTTP 403

// After — throws ValError on non-200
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

## Package version

```ts
// Before — no version available at runtime

// After
import { version } from "@windowsed1225/valorant-api";
console.log(version); // "1.1.6"
```

---

## Complete before/after example

```ts
// ── BEFORE ────────────────────────────────────────────────────
import { API, QRCodeAuth } from "@windowsed1225/valorant-api";

const api = new API();
await api.cookiesReAuth("ssid=...;");

const mmr     = await api.getPlayerMMR(api.data.puuid!);
const history = await api.getPlayerMatchHistory(api.data.puuid!);
const shop    = await api.getStoreOffers(api.data.puuid!);
const party   = await api.getPartyByPlayer(api.data.puuid!);

// ── AFTER ─────────────────────────────────────────────────────
import { API, version } from "@windowsed1225/valorant-api";
console.log("using", version);

const api = new API();
await api.auth.cookieReauth("ssid=...;");

const puuid   = api.data.puuid!;
const mmr     = await api.player.getMMR(puuid);
const history = await api.matches.getHistory(puuid);
const shop    = await api.store.getStorefront(puuid);
const party   = await api.party.getByPlayer(puuid);
```
