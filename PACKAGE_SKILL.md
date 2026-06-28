# @windowsed1225/valorant-api — Usage Guide

Unofficial TypeScript library for the VALORANT in-game APIs and the Riot XMPP social layer.

## Installation

```sh
bun add @windowsed1225/valorant-api
# or
npm install @windowsed1225/valorant-api
```

## Exports

```ts
import { API, ValError, QRCodeAuth, LocalRiotClientAPI, ItemType, utils, xmpp } from "@windowsed1225/valorant-api";
```

---

## Authentication

### 1. Cookie Re-auth (recommended)

```ts
import { API } from "@windowsed1225/valorant-api";

const api = new API();
await api.auth.cookieReauth("ssid=...; clid=...; sub=...");
// api.data.puuid, api.data.access_token, api.region, api.client_version are all set
```

### 2. QR Code Auth

```ts
import qrcode from "qrcode";
import { API } from "@windowsed1225/valorant-api";

const api = new API();

const countryCode = process.env.COUNTRY_CODE ?? "US";
await api.qrcode.login(countryCode, async (url) => {
  console.log(await qrcode.toString(url, { type: "terminal", small: true }));
  console.log("Scan with the Riot Mobile app...");
});
// api.data and api.region are now set, same as after cookieReauth
```

Advanced — manual polling with raw session data:

```ts
const { login_url, session_cookies, sdk_sid } = await api.qrcode.create();
```

### 3. Local Riot Client (lockfile)

```ts
import { LocalRiotClientAPI } from "@windowsed1225/valorant-api";

const local = LocalRiotClientAPI.initFromLockFile();
const { data } = await local.getEntitlementsToken();
// data.accessToken, data.token (entitlements JWT), data.subject (puuid)
```

### 4. Manual Tokens

```ts
const api = new API();
await api.init({
  accessToken:       "eyJ...",
  entitlementsToken: "eyJ...",
  puuid:             "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx",
  region:            "na",
});
// client version is fetched automatically
```

---

## Regions

```ts
type region = "eu" | "ap" | "na" | "br" | "kr" | "latam";
```

`api.region` is set automatically after `cookieReauth`. Pass it explicitly to methods that need it:

```ts
await api.getConfig(api.region!);
```

---

## API Namespaces

All methods are under namespaced sub-objects. Call `cookieReauth` (or set tokens manually) first.

### `api.auth`

| Method | Description |
| --- | --- |
| `cookieReauth(cookies)` | High-level reauth — sets `api.data`, `api.region`, `api.client_version` |
| `getCookies()` | Step 1 of manual password flow |
| `login(user, pass, captcha, cookies, remember?)` | Step 2 — submit credentials |
| `submitMFA(otp, cookies, rememberDevice?)` | Step 2b — 2FA code |
| `getEntitlementToken(access_token)` | Fetch entitlements JWT |
| `getPASToken(access_token?)` | Fetch PAS JWT (XMPP affinity) |
| `getRegion(access_token?, id_token?)` | Detect region; sets `api.region` |
| `getUserinfo(access_token?)` | Fetch `/userinfo` |
| `getRiotClientConfig(access_token?, entitlementsToken?)` | Riot Client config |

### `api.player`

| Method | Description |
| --- | --- |
| `getMMR(puuid)` | Rank and MMR info |
| `getLoadout(puuid)` | Equipped skins / sprays / card / title |
| `setLoadout(puuid, body)` | Update loadout |
| `getAccountXp(puuid)` | Account level and XP history |
| `getSettings()` | Player settings |
| `saveSettings(body)` | Save player settings |
| `getSession(puuid)` | Active client session |
| `getPenalties()` | Active queue penalties |
| `getNames(puuids)` | Bulk PUUID → gameName#tag lookup |
| `findAlias(gameName, tagLine?)` | Find player by Riot ID |
| `getContract(puuid)` | Battle pass / contract progress |

```ts
const puuid = api.data.puuid!;
const mmr   = await api.player.getMMR(puuid);
const names = await api.player.getNames([puuid1, puuid2]);
const alias = await api.player.findAlias("Shroud", "1337");
```

### `api.matches`

| Method | Description |
| --- | --- |
| `getHistory(puuid, start?, end?, queue?)` | Match history (`queue`: `all`, `competitive`, `unrated`, …) |
| `getCompetitiveHistory(puuid, start?, end?)` | Rank change log |
| `getLeaderboard(seasonId, start?, size?)` | Competitive leaderboard |
| `getReplayInfo(puuid, type, matchIds)` | Replay file URLs |
| `getDetails(matchId)` | Full post-match result: players, rounds, kill feed, economies |

```ts
const history = await api.matches.getHistory(puuid, 0, 20, "competitive");
const board   = await api.matches.getLeaderboard(seasonId, 0, 100);
const match   = await api.matches.getDetails(matchId);
// match.matchInfo, match.players, match.roundResults, match.kills, match.teams
```

### `api.store`

| Method | Description |
| --- | --- |
| `getStorefront(puuid)` | Daily/weekly shop offers |
| `getWallet(puuid)` | VP / Radianite balances |
| `getEntitlements(puuid)` | All owned items |
| `getBattlepassPurchase(puuid)` | Owned battlepass upgrades |
| `getFavorites(puuid)` | Favorited items |
| `getPurchaseHistory(cookies)` | Full purchase history (requires raw cookies) |

```ts
const shop   = await api.store.getStorefront(puuid);
const wallet = await api.store.getWallet(puuid);
const skins  = await api.store.getEntitlements(puuid);
```

### `api.party`

| Method | Description |
| --- | --- |
| `get(partyId)` | Full party info |
| `getByPlayer(puuid)` | Party the player is currently in |
| `removePlayer(puuid)` | Remove a player from the party |
| `setMemberReady(partyId, puuid, ready)` | Toggle ready state |
| `refreshCompetitiveTier(partyId, puuid)` | Refresh displayed rank |
| `refreshPlayerIdentity(partyId, puuid)` | Refresh card/title/level |
| `refreshPings(partyId, puuid)` | Refresh server ping data |
| `changeQueue(partyId, queueId)` | Change queue |
| `startCustomGame(partyId)` | Start a custom game |
| `enterMatchmakingQueue(partyId)` | Enter matchmaking |
| `leaveMatchmakingQueue(partyId)` | Leave matchmaking |
| `setAccessibility(partyId, accessibility)` | `"OPEN"` / `"CLOSED"` |
| `setCustomGameSettings(partyId, settings)` | Custom game config |
| `invite(partyId, name, tagline)` | Invite by Riot ID |
| `request(partyId)` | Request to join |
| `decline(partyId, requestId)` | Decline a join request |
| `getChatToken(partyId)` | MUC chat token `{ Token, Room }` |
| `getVoiceToken(partyId)` | Voice room token `{ Token, Room }` |
| `disableCode(partyId)` | Disable invite code |
| `generateCode(partyId)` | Generate invite code |
| `joinByCode(code)` | Join party by invite code |

```ts
const party   = await api.party.getByPlayer(puuid);
const partyId = party.CurrentPartyID;

await api.party.changeQueue(partyId, "competitive");
await api.party.invite(partyId, "PlayerName", "TAG");
await api.party.enterMatchmakingQueue(partyId);

const code = (await api.party.generateCode(partyId)).InviteCode;
await api.party.joinByCode(code);
```

### `api.pregame`

Available during agent-select.

| Method | Description |
| --- | --- |
| `getPlayer(puuid)` | Current pregame match ID |
| `getMatch(matchId)` | Full pregame state |
| `getLoadouts(matchId)` | All players' loadouts |
| `selectCharacter(matchId, agentId)` | Hover an agent |
| `lockCharacter(matchId, agentId)` | Lock an agent |
| `quit(matchId)` | Dodge the match |

### `api.coregame`

Available during a live match.

| Method | Description |
| --- | --- |
| `getPlayer(puuid)` | Current match ID |
| `getMatch(matchId)` | Live match state |
| `getLoadouts(matchId)` | All players' loadouts |
| `quit(puuid, matchId)` | Forfeit / quit |

### `api.customgame`

| Method | Description |
| --- | --- |
| `getConfigs()` | Available map/mode/pod options |
| `start(partyId)` | Start a custom game |
| `setSettings(partyId, settings)` | Change configuration |

### `api.esport`

| Method | Description |
| --- | --- |
| `getUpcomingMatches(leagueIDs, locale?, sport?)` | Upcoming esports matches |
| `getMatches(matchIds, locale?, sport?)` | Esports match details |

### `api.premier`

| Method | Description |
| --- | --- |
| `getPlayer(puuid)` | Premier player info |
| `getPlayerCrests(puuid)` | Premier crests |
| `getEligibility()` | Eligibility check |
| `getSeasons(affinity?)` | All Premier seasons |
| `getActiveSeason(affinity?)` | Current season |
| `getConferences(affinity?)` | All conferences |
| `getRoster(rosterId)` | Roster info |
| `getRosterMatchHistory(rosterId)` | Roster match history |
| `getRosterPublicInfo(rosterId)` | Public roster data |
| `setRosterCustomization(rosterId, body)` | Update banner/icon |

### `api.restrictions`

| Method | Description |
| --- | --- |
| `getPenalties()` | Active matchmaking penalties |
| `getPlayerInterventions()` | Behavioral interventions |
| `getPlayerReportToken(matchId, offenderPuuid)` | Report token JWT |
| `getPlayerAvoidList()` | Players the account has avoided |

```ts
const penalties     = await api.restrictions.getPenalties();
const interventions = await api.restrictions.getPlayerInterventions();
const avoidList     = await api.restrictions.getPlayerAvoidList();
const reportToken   = await api.restrictions.getPlayerReportToken(matchId, offenderPuuid);
```

### `api.qrcode`

| Method | Description |
| --- | --- |
| `login(countryCode, onQrCode, pollInterval?)` | Full QR flow: create session → display QR → poll → set `api.data` automatically |
| `create()` | Low-level: create a QR session, returns `{ login_url, session_cookies, sdk_sid, … }` |

```ts
import qrcode from "qrcode";

const countryCode = process.env.COUNTRY_CODE ?? "US";
await api.qrcode.login(countryCode, async (url) => {
  console.log(await qrcode.toString(url, { type: "terminal", small: true }));
});
// api.data.puuid, api.region, api.data.access_token are now set
```

### Misc Methods

| Method | Description |
| --- | --- |
| `api.init({ accessToken, entitlementsToken, puuid, region })` | Set tokens + fetch client version in one call |
| `api.getClientVersion()` | Fetch client version from valorant-api.com; sets `api.client_version` |
| `api.getContent()` | Seasonal content (maps, agents, seasons) |
| `api.getConfig(region)` | Client config for a region |

---

## LocalRiotClientAPI

Interfaces with the local `RiotClientServices.exe` HTTP API while VALORANT is running.

```ts
import { LocalRiotClientAPI } from "@windowsed1225/valorant-api";

const local = LocalRiotClientAPI.initFromLockFile();    // reads default lockfile
const local = new LocalRiotClientAPI("127.0.0.1", "port", "riot", "password");
```

| Method | Description |
| --- | --- |
| `initFromLockFile(path?)` | Static — read lockfile, return new instance |
| `parseLockFile(path?)` | Static — parse lockfile |
| `launch(path?, port?, address?, product?, patchline?)` | Static — spawn `RiotClientServices.exe` |
| `getEntitlementsToken()` | `{ accessToken, token (entitlements JWT), subject (puuid) }` |
| `login(username, password, persistLogin?)` | Log in via local client |
| `logout()` | Log out |
| `getFriends()` | Friends list |
| `getFriendRequests()` | Pending friend requests |
| `addFriend(gameName, gameTag)` | Send friend request |
| `removeFriend(puuid)` | Remove friend |
| `sendMessage(message, cid)` | Send chat message (v5) |
| `getPartyChatInfo()` | Party chat conversation metadata |
| `getPreGameChatInfo()` | Pre-game chat metadata |
| `getCurrentGameChatInfo()` | Current game chat metadata |
| `getAllChatInfo()` | All active chat conversations |
| `getChatParticipants(cid?)` | Participants for a conversation |
| `sendChat(cid, message, type?)` | Send to a conversation (`"groupchat"` / `"chat"`, default `"groupchat"`) |
| `getChatHistory(cid?)` | Message history |

---

## Key Properties

```ts
api.data.puuid              // player PUUID (set after auth)
api.data.access_token       // Riot access token (Bearer)
api.data.entitlements_token // entitlements JWT
api.data.userinfo           // PlayerInfoResponse
api.region                  // "ap" | "na" | "eu" | "br" | "kr" | "latam"
api.client_version          // e.g. "release-08.03-shipping-12-1234567"
api.client_platform         // platform header object
```

---

## Error Handling

```ts
import { ValError } from "@windowsed1225/valorant-api";

try {
  const mmr = await api.player.getMMR(puuid);
} catch (e) {
  if (e instanceof ValError) {
    console.error(e.name);    // "ENTITLEMENTS_ERROR"
    console.error(e.message);
    console.error(e.data);    // raw response
  }
}
```

---

## XMPP (Friends & Presence)

```ts
import { xmpp } from "@windowsed1225/valorant-api";

const client = new xmpp.ValorantXmppClient({ autoReconnect: true });
```

### Login options

```ts
// Cookie
await client.login({ ssidCookie: "ssid=...;" });

// QR code
await client.login({
  onQrCode: async (url) => console.log(await qrcode.toString(url, { type: "terminal", small: true })),
  countryCode: process.env.COUNTRY_CODE ?? "US",
  pollInterval: 2000,
});

// Local Riot Client (running VALORANT)
await client.login({ local: true });

// Pre-fetched tokens
await client.login({ accessToken: "eyJ...", entitlementsToken: "eyJ..." });
```

### Events

```ts
client.on("ready",           ()         => { /* connected */ });
client.on("presence",        (presence) => { /* PresenceOutput */ });
client.on("message",         (msg)      => { /* messageOutput */ });
client.on("roster",          (friends)  => { /* Friend[] */ });
client.on("incomingRequest", (data)     => { /* raw XML */ });
client.on("error",           (err)      => { /* Error */ });
```

### Methods

| Method | Description |
| --- | --- |
| `client.login(options?)` | Connect and authenticate |
| `client.end()` | Close the connection |
| `client.fetchFriends()` | Refresh and return friends list |
| `client.sendFriendRequest(name, tag)` | Send friend request |
| `client.acceptFriendRequest(puuid)` | Accept a request |
| `client.sendMessage(jid, content)` | Send a chat message |
| `client.sendPresence()` | Re-broadcast current presence |

```ts
client.on("ready", () => {
  console.log("Connected as", client.account.name + "#" + client.account.tagline);
});

const friends = await client.fetchFriends();
await client.sendFriendRequest("PlayerName", "TAG");
```

### Custom Presence

```ts
const { PresenceBuilder, ValorantPresenceBuilder } = xmpp.Builders;

client.presence = new PresenceBuilder()
  .addValorantPresence(
    new ValorantPresenceBuilder().setPresence({
      sessionLoopState: "MENUS",
      competitiveTier: xmpp.Ranks.IMMORTAL1,
      partySize: 2,
      maxPartySize: 5,
      accountLevel: 200,
    })
  );

await client.sendPresence();
```

### Constants

```ts
xmpp.Maps.Ascent.url          // "/Game/Maps/Ascent/Ascent"
xmpp.Queues.Competitive.id    // "competitive"
xmpp.Ranks.RADIANT            // 27
```

---

## Quick Reference

| What you want | Code |
| --- | --- |
| Login | `await api.auth.cookieReauth(cookies)` |
| Your PUUID | `api.data.puuid` |
| Daily shop | `api.store.getStorefront(puuid)` |
| VP balance | `api.store.getWallet(puuid)` |
| Current rank | `api.player.getMMR(puuid)` |
| Match history | `api.matches.getHistory(puuid)` |
| Match details | `api.matches.getDetails(matchId)` |
| Live match | `api.coregame.getPlayer(puuid)` → `api.coregame.getMatch(matchId)` |
| Agent-select | `api.pregame.getPlayer(puuid)` → `api.pregame.getMatch(matchId)` |
| Leaderboard | `api.getContent()` → `api.matches.getLeaderboard(seasonId)` |
| Player by name | `api.player.findAlias(gameName, tag)` |
| Owned skins | `api.store.getEntitlements(puuid)` |
| Party | `api.party.getByPlayer(puuid)` |
| Restrictions | `api.restrictions.getPenalties()` |
| Local client tokens | `LocalRiotClientAPI.initFromLockFile().getEntitlementsToken()` |
| XMPP connect | `new xmpp.ValorantXmppClient({}).login({ local: true })` |
