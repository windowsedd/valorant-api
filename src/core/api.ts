import type { ClientPlatform, CookiesAuthResponse, Data, region } from "../types/api";
import type {
	AccountXPResponse,
	AuthRequestResponse,
	CoreGameLoadoutsResponse,
	CoreGameMatchResponse,
	CoreGamePlayerResponse,
	CustomGameConfigsResponse,
	EntitlementTokenResponse,
	PASTokenResponse,
	PregameLoadoutsResponse,
	PregameMatchResponse,
	PregamePlayerResponse,
	RiotClientConfigResponse,
	CompetitiveUpdatesResponse,
	ConfigResponse,
	ContractsResponse,
	EsportsMatchesBody,
	EsportsMatchesResponse,
	EsportsUpcomingMatchesResponse,
	FetchContentResponse,
	GetAliasResponse,
	getEntitlementResponse,
	getFavoritesResponse,
	getPlayerSettings,
	getPlayersNameResponse,
	getPurchaseHistoryResponse,
	getSessionResponse,
	LeaderboardResponse,
	MatchReplayInfoResponse,
	MatchReplayInfoType,
	OwnedItemsResponse,
	PartyPlayerResponse,
	PartyResponse,
	PlayerInfoResponse,
	PlayerLoadoutResponse,
	PlayerMMRResponse,
	PremierConferencesResponse,
	PremierEligibilityResponse,
	PremierPlayerCrestsResponse,
	PremierPlayerResponse,
	PremierRosterMatchHistoryResponse,
	PremierRosterPublicInfoResponse,
	PremierRosterResponse,
	PremierSeasonActiveResponse,
	PremierSeasonsResponse,
	RiotGeoResponse,
	SetCustomGameSettingsBody,
	SetPlayerLoadoutBody,
	SetPlayerLoadoutResponse,
	SetPremierRosterCustomizationBody,
	StorefrontResponse,
	WalletResponse,
} from "../types/riot";
import type { ValorantApiVersion } from "../types/valorant-api";
import type { MatchDetailsResponse } from "../typing/match/type";
import type { CustomGameTeam, PartyTokenResponse, SoloExperienceGameType, StartSoloExperienceBody } from "../typing/party/type";
import type { ContractMatchResponse, ItemUpgradesResponse } from "../typing/contracts/type";
import type { PlayerRegionIndexResponse } from "../typing/player/type";
import type { AgentStorefrontResponse, CreateOrderBody, CreateOrderResponse, GetOrderResponse, GiftPurchaserEligibilityResponse, GiftRecipientEligibilityResponse } from "../typing/store/type";
import type { BloomlinePlayerResponse, BloomlineValidQueuesResponse, UpdateBloomlineBonsaiBody } from "../typing/bloomline/type";
import type { ItemType } from "../types/ItemType";
import { randomUUID } from "crypto";
import type { PenaltiesResponse, PlayerAvoidListResponse, PlayerInterventionsResponse, PlayerReportTokenResponse } from "../typing/restrictions/type";
import type { GoldstarsResponse, PlayerGoldstarsResponse } from "../typing/goldstars/type";
import type { ActivityLookupBody, ActivityLookupResponse, SharedJoinLinkResponse } from "../typing/activities/type";
import type { Mail, MailboxQuery, MailboxResponse } from "../typing/mailbox/type";
import { extractTokensFromUri, parseSetCookie, stringifyCookies } from "../utils";
import { ValError } from "./error";
import { fetch } from "./request";
import { QRAuth } from "./qr-auth";

function assertOk(req: { statusCode: number }, label: string, expected: number | number[] = 200): void {
	if (!(Array.isArray(expected) ? expected : [expected]).includes(req.statusCode)) {
		throw new ValError({ name: "API_ERROR", message: `${label} returned HTTP ${req.statusCode}`, data: req });
	}
}

class AuthNamespace {
	constructor(private api: API) {}

	/** Step 1 of manual auth flow — initializes session cookies. Returns the raw Set-Cookie value. */
	async getCookies(): Promise<string[]> {
		const req = await fetch("https://auth.riotgames.com/api/v1/authorization", {
			method: "POST",
			headers: { "Content-Type": "application/json" },
			body: JSON.stringify({
				client_id: "play-valorant-web-prod",
				nonce: "1",
				redirect_uri: "https://playvalorant.com/opt_in",
				response_type: "token id_token",
				scope: "account openid",
			}),
		});
		const setCookie = req.headers["set-cookie"];
		return Array.isArray(setCookie) ? setCookie : [];
	}

	/** Step 2 — submit credentials. Pass cookies from getCookies(). */
	async login(username: string, password: string, captcha: string, cookies: string[], remember = true): Promise<AuthRequestResponse> {
		const req = await fetch("https://auth.riotgames.com/api/v1/authorization", {
			method: "PUT",
			headers: { "Content-Type": "application/json", cookie: cookies.join("; ") },
			body: JSON.stringify({
				type: "auth",
				language: "en_US",
				remember,
				riot_identity: { captcha, username, password },
			}),
		});
		assertOk(req, "auth.login");
		return JSON.parse(req.body) as AuthRequestResponse;
	}

	/** Step 2b — submit MFA code when login() returns type: 'multifactor'. */
	async submitMFA(otp: string, cookies: string[], rememberDevice = false): Promise<AuthRequestResponse> {
		const req = await fetch("https://auth.riotgames.com/api/v1/authorization", {
			method: "PUT",
			headers: { "Content-Type": "application/json", cookie: cookies.join("; ") },
			body: JSON.stringify({ type: "multifactor", multifactor: { otp, rememberDevice } }),
		});
		assertOk(req, "auth.submitMFA");
		return JSON.parse(req.body) as AuthRequestResponse;
	}

	/** High-level reauth with existing cookies — updates api.data, api.region, and api.client_version. */
	async cookieReauth(cookies: string): Promise<CookiesAuthResponse> {
		const req = await fetch("https://auth.riotgames.com/authorize?redirect_uri=https%3A%2F%2Fplayvalorant.com%2Fopt_in&client_id=play-valorant-web-prod&response_type=token%20id_token&scope=account%20openid&nonce=1", {
			headers: { cookie: typeof cookies === "string" ? cookies : stringifyCookies(cookies) },
		});
		assertOk(req, "auth.cookieReauth", 303);
		if (req.headers.location?.includes("/login")) {
			throw new ValError({ name: "Cookie Invaild", message: "Cookies_invaild", data: req });
		}

		const [access_token, id_token] = extractTokensFromUri(req.headers.location);

		const entitlements_req = await fetch("https://entitlements.auth.riotgames.com/api/token/v1", {
			method: "POST",
			headers: { "Content-Type": "application/json", Authorization: "Bearer " + access_token },
		});
		const entitlements_json = JSON.parse(entitlements_req.body) as EntitlementTokenResponse;

		const userinfo_req = await fetch("https://auth.riotgames.com/userinfo", {
			headers: { Authorization: "Bearer " + access_token },
		});
		const userinfo_json = JSON.parse(userinfo_req.body) as PlayerInfoResponse;

		this.api.data = {
			access_token,
			id_token,
			entitlements_token: entitlements_json.entitlements_token,
			puuid: userinfo_json.sub,
			userinfo: userinfo_json,
		};

		await this.getRegion();
		await this.api.getClientVersion();
		return { success: true, data: this.api.data };
	}

	/** Get an entitlement token from an access token. */
	async getEntitlementToken(access_token: string): Promise<string> {
		const req = await fetch("https://entitlements.auth.riotgames.com/api/token/v1", {
			method: "POST",
			headers: {
				"Content-Type": "application/json",
				Authorization: `Bearer ${access_token}`,
				"User-Agent": this.api.user_agent,
			},
		});
		if (req.statusCode !== 200) {
			throw new ValError({ name: "ENTITLEMENTS_ERROR", message: "Failed to fetch entitlements token.", data: req });
		}
		return (JSON.parse(req.body) as EntitlementTokenResponse).entitlements_token;
	}

	/** Get account info. Defaults to the stored access_token. */
	async getUserinfo(access_token?: string): Promise<PlayerInfoResponse> {
		const token = access_token ?? this.api.data.access_token;
		const req = await fetch("https://auth.riotgames.com/userinfo", {
			headers: { Authorization: "Bearer " + token },
		});
		assertOk(req, "auth.getUserinfo");
		const json = JSON.parse(req.body) as PlayerInfoResponse;
		if (!access_token) this.api.data.userinfo = json;
		return json;
	}

	/** Get region affinity. Defaults to stored tokens. Sets api.region as a side effect. */
	async getRegion(access_token?: string, id_token?: string): Promise<string> {
		const token = access_token ?? this.api.data.access_token;
		const idToken = id_token ?? this.api.data.id_token;
		const req = await fetch("https://riot-geo.pas.si.riotgames.com/pas/v1/product/valorant", {
			method: "PUT",
			headers: { "Content-Type": "application/json", Authorization: "Bearer " + token },
			body: JSON.stringify({ id_token: idToken }),
		});
		assertOk(req, "auth.getRegion");
		const json = JSON.parse(req.body) as RiotGeoResponse;
		this.api.region = json.affinities.live;
		return json.affinities.live;
	}

	/** Get the PAS JWT used for XMPP server affinity. Defaults to stored access_token. */
	async getPASToken(access_token?: string): Promise<PASTokenResponse> {
		const token = access_token ?? this.api.data.access_token;
		const req = await fetch("https://riot-geo.pas.si.riotgames.com/pas/v1/service/chat", {
			headers: { Authorization: "Bearer " + token },
		});
		assertOk(req, "auth.getPASToken");
		return req.body as PASTokenResponse;
	}

	/** Get the Riot Client config (chat affinities, ports, etc.). Defaults to stored tokens. */
	async getRiotClientConfig(access_token?: string, entitlementsToken?: string): Promise<RiotClientConfigResponse> {
		const token = access_token ?? this.api.data.access_token;
		const jwt = entitlementsToken ?? this.api.data.entitlements_token;
		const req = await fetch("https://clientconfig.rpg.riotgames.com/api/v1/config/player?app=Riot%20Client", {
			headers: {
				Authorization: "Bearer " + token,
				"X-Riot-Entitlements-JWT": jwt as string,
			},
		});
		assertOk(req, "auth.getRiotClientConfig");
		return JSON.parse(req.body) as RiotClientConfigResponse;
	}
}

class Namespace {
	constructor(protected api: API) {}
	protected get pd() { return this.api.getPlayerDataServiceUrl(this.api.region as region); }
	protected get shared() { return this.api.getSharedDataServiceUrl(this.api.region as region); }
	protected get glz() { return this.api.getPartyServiceUrl(this.api.region as region); }
	protected get pregame() { return this.api.getPlayerDataPregameURL(this.api.region as region); }
	protected get core() { return this.api.getCoreGameDataServiceURL(this.api.region as region); }
	protected get h() { return this.api.generateRequestHeaders(); }
	/** SGP cluster base URL, e.g. `https://usw2.pp.sgp.pvp.net` */
	protected get sgp() {
		const clusterMap: Record<string, string> = { eu: "euc1", na: "usw2", br: "usw2", latam: "usw2", pbe: "usw2", ap: "apse1", kr: "apne1" };
		return `https://${clusterMap[this.api.region as string] ?? "usw2"}.pp.sgp.pvp.net`;
	}
}

class MatchesNamespace extends Namespace {
	async getHistory(playerId: string, startIndex = 0, endIndex = 10, queue: string = "all"): Promise<any> {
		const req = await fetch(this.pd + `/match-history/v1/history/${playerId}?startIndex=${startIndex}&endIndex=${endIndex}&queue=${queue}`, {
			headers: this.h,
		});
		assertOk(req, "matches.getHistory");
		return JSON.parse(req.body);
	}

	async getCompetitiveHistory(playerId: string, startIndex = 0, endIndex = 10): Promise<CompetitiveUpdatesResponse> {
		const req = await fetch(this.pd + `/mmr/v1/players/${playerId}/competitiveupdates?startIndex=${startIndex}&endIndex=${endIndex}`, {
			headers: this.h,
		});
		assertOk(req, "matches.getCompetitiveHistory");
		return JSON.parse(req.body) as CompetitiveUpdatesResponse;
	}

	async getLeaderboard(seasonId: string, startIndex = 0, size = 510): Promise<LeaderboardResponse> {
		const req = await fetch(this.pd + `/mmr/v1/leaderboards/affinity/${this.api.region}/queue/competitive/season/${seasonId}?startIndex=${startIndex}&size=${size}`, {
			headers: this.h,
		});
		assertOk(req, "matches.getLeaderboard");
		return JSON.parse(req.body) as LeaderboardResponse;
	}

	async getReplayInfo(puuid: string, type: MatchReplayInfoType, matchIds: string[]): Promise<MatchReplayInfoResponse> {
		const query = matchIds.map((id) => `id=${encodeURIComponent(id)}`).join("&");
		const req = await fetch(this.sgp + `/match-history-query/v3/products/valorant/players/${puuid}/infoTypes/${type}?${query}`, {
			headers: this.h,
		});
		assertOk(req, "matches.getReplayInfo");
		return JSON.parse(req.body) as MatchReplayInfoResponse;
	}

	async getDetails(matchId: string): Promise<MatchDetailsResponse> {
		const req = await fetch(this.pd + `/match-details/v1/matches/${matchId}`, { headers: this.h });
		assertOk(req, "matches.getDetails");
		return JSON.parse(req.body) as MatchDetailsResponse;
	}
}

class PregameNamespace extends Namespace {
	async getPlayer(puuid: string): Promise<PregamePlayerResponse> {
		const req = await fetch(this.pregame + `/v1/players/${puuid}`, { headers: this.h });
		assertOk(req, "pregame.getPlayer");
		return JSON.parse(req.body) as PregamePlayerResponse;
	}

	async getMatch(matchId: string): Promise<PregameMatchResponse> {
		const req = await fetch(this.pregame + `/v1/matches/${matchId}`, { headers: this.h });
		assertOk(req, "pregame.getMatch");
		return JSON.parse(req.body) as PregameMatchResponse;
	}

	async getLoadouts(matchId: string): Promise<PregameLoadoutsResponse> {
		const req = await fetch(this.pregame + `/v1/matches/${matchId}/loadouts`, { headers: this.h });
		assertOk(req, "pregame.getLoadouts");
		return JSON.parse(req.body) as PregameLoadoutsResponse;
	}

	async selectCharacter(matchId: string, agentId: string): Promise<PregameMatchResponse> {
		const req = await fetch(this.pregame + `/v1/matches/${matchId}/select/${agentId}`, {
			method: "POST",
			headers: this.h,
		});
		assertOk(req, "pregame.selectCharacter");
		return JSON.parse(req.body) as PregameMatchResponse;
	}

	async lockCharacter(matchId: string, agentId: string): Promise<PregameMatchResponse> {
		const req = await fetch(this.pregame + `/v1/matches/${matchId}/lock/${agentId}`, {
			method: "POST",
			headers: this.h,
		});
		assertOk(req, "pregame.lockCharacter");
		return JSON.parse(req.body) as PregameMatchResponse;
	}

	async quit(matchId: string): Promise<void> {
		const req = await fetch(this.pregame + `/v1/matches/${matchId}/quit`, {
			method: "POST",
			headers: this.h,
		});
		assertOk(req, "pregame.quit");
	}
}

class CoreGameNamespace extends Namespace {
	async getPlayer(puuid: string): Promise<CoreGamePlayerResponse> {
		const req = await fetch(this.core + `/v1/players/${puuid}`, { headers: this.h });
		assertOk(req, "coregame.getPlayer");
		return JSON.parse(req.body) as CoreGamePlayerResponse;
	}

	async getMatch(matchId: string): Promise<CoreGameMatchResponse> {
		const req = await fetch(this.core + `/v1/matches/${matchId}`, { headers: this.h });
		assertOk(req, "coregame.getMatch");
		return JSON.parse(req.body) as CoreGameMatchResponse;
	}

	async getLoadouts(matchId: string): Promise<CoreGameLoadoutsResponse> {
		const req = await fetch(this.core + `/v1/matches/${matchId}/loadouts`, { headers: this.h });
		assertOk(req, "coregame.getLoadouts");
		return JSON.parse(req.body) as CoreGameLoadoutsResponse;
	}

	async quit(puuid: string, matchId: string): Promise<void> {
		const req = await fetch(this.core + `/v1/players/${puuid}/disassociate/${matchId}`, {
			method: "POST",
			headers: this.h,
		});
		assertOk(req, "coregame.quit");
	}
}

class CustomGameNamespace extends Namespace {
	async getConfigs(): Promise<CustomGameConfigsResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/customgameconfigs`, { headers: this.h });
		assertOk(req, "customgame.getConfigs");
		return JSON.parse(req.body) as CustomGameConfigsResponse;
	}

	async start(partyId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/startcustomgame`, {
			method: "POST",
			headers: this.h,
		});
		assertOk(req, "customgame.start");
		return JSON.parse(req.body) as PartyResponse;
	}

	async setSettings(partyId: string, settings: SetCustomGameSettingsBody): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/customgamesettings`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify(settings),
		});
		assertOk(req, "customgame.setSettings");
		return JSON.parse(req.body) as PartyResponse;
	}

	/** Move a player to a team (or spectators/coaches) in a custom game lobby. */
	async setTeam(partyId: string, team: CustomGameTeam, puuid: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/customgamemembership/${team}`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify({ playerToPutOnTeam: puuid }),
		});
		assertOk(req, "customgame.setTeam");
		return JSON.parse(req.body) as PartyResponse;
	}

	async setModerator(partyId: string, puuid: string, isModerator: boolean): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/setplayermoderatorstatus`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify({ playerToSetModeratorStatus: puuid, moderatorStatus: isModerator }),
		});
		assertOk(req, "customgame.setModerator");
		return JSON.parse(req.body) as PartyResponse;
	}

	async setBroadcastHUD(partyId: string, puuid: string, enabled: boolean): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/setplayerbroadcasthudstatus`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify({ playerToSetBroadcastHUDStatus: puuid, broadcastHUDStatus: enabled }),
		});
		assertOk(req, "customgame.setBroadcastHUD");
		return JSON.parse(req.body) as PartyResponse;
	}
}

class StoreNamespace extends Namespace {
	async getStorefront(playerId: string): Promise<StorefrontResponse> {
		const req = await fetch(this.pd + `/store/v3/storefront/${playerId}`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify({}),
		});
		assertOk(req, "store.getStorefront");
		return JSON.parse(req.body) as StorefrontResponse;
	}

	async getWallet(playerId: string): Promise<WalletResponse> {
		const req = await fetch(this.pd + `/store/v1/wallet/${playerId}`, { headers: this.h });
		assertOk(req, "store.getWallet");
		return JSON.parse(req.body) as WalletResponse;
	}

	async getEntitlements(playerId: string): Promise<getEntitlementResponse> {
		const req = await fetch(this.pd + `/store/v1/entitlements/${playerId}`, { headers: this.h });
		assertOk(req, "store.getEntitlements");
		return JSON.parse(req.body) as getEntitlementResponse;
	}

	async getBattlepassPurchase(playerId: string): Promise<OwnedItemsResponse> {
		const req = await fetch(this.pd + `/store/v1/entitlements/${playerId}/f85cb6f7-33e5-4dc8-b609-ec7212301948`, { headers: this.h });
		assertOk(req, "store.getBattlepassPurchase");
		return JSON.parse(req.body) as OwnedItemsResponse;
	}

	/** Owned items of one type, e.g. `api.store.getOwnedItems(puuid, ItemType.Skins)`. */
	async getOwnedItems(playerId: string, itemTypeId: ItemType | string): Promise<OwnedItemsResponse> {
		const req = await fetch(this.pd + `/store/v1/entitlements/${playerId}/${itemTypeId}`, { headers: this.h });
		assertOk(req, "store.getOwnedItems");
		return JSON.parse(req.body) as OwnedItemsResponse;
	}

	/** Agent recruitment storefront (featured agent and agent offers). */
	async getAgentStorefront(): Promise<AgentStorefrontResponse> {
		const req = await fetch(this.pd + `/store/v1/storefronts/agent`, { headers: this.h });
		assertOk(req, "store.getAgentStorefront");
		return JSON.parse(req.body) as AgentStorefrontResponse;
	}

	/**
	 * Buy a storefront offer — **this spends real in-game currency**.
	 * Poll the result with `getOrder(OrderID)` until `Status` is `COMPLETE` or `FAILED`.
	 */
	async createOrder(offerId: string, xid: string = randomUUID()): Promise<CreateOrderResponse> {
		const body: CreateOrderBody = { XID: xid, OfferID: offerId };
		const req = await fetch(this.pd + `/store/v1/order/`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify(body),
		});
		assertOk(req, "store.createOrder");
		return JSON.parse(req.body) as CreateOrderResponse;
	}

	async getOrder(orderId: string): Promise<GetOrderResponse> {
		const req = await fetch(this.pd + `/store/v1/order/${orderId}`, { headers: this.h });
		assertOk(req, "store.getOrder");
		return JSON.parse(req.body) as GetOrderResponse;
	}

	async getGiftPurchaserEligibility(playerId: string): Promise<GiftPurchaserEligibilityResponse> {
		const req = await fetch(this.pd + `/store/v1/gifts/${playerId}/purchasereligibility`, { headers: this.h });
		assertOk(req, "store.getGiftPurchaserEligibility");
		return JSON.parse(req.body) as GiftPurchaserEligibilityResponse;
	}

	async checkGiftRecipientEligibility(playerId: string, recipientPuuid: string): Promise<GiftRecipientEligibilityResponse> {
		const req = await fetch(this.pd + `/store/v1/gifts/${playerId}/eligibility/${recipientPuuid}`, { method: "POST", headers: this.h });
		assertOk(req, "store.checkGiftRecipientEligibility");
		return JSON.parse(req.body) as GiftRecipientEligibilityResponse;
	}

	/** Skin level/chroma upgrade definitions (Radianite costs and rewards). Same for all players. */
	async getItemUpgrades(): Promise<ItemUpgradesResponse> {
		const req = await fetch(this.pd + `/contract-definitions/v3/item-upgrades`, { headers: this.h });
		assertOk(req, "store.getItemUpgrades");
		return JSON.parse(req.body) as ItemUpgradesResponse;
	}

	async getFavorites(playerId: string): Promise<getFavoritesResponse> {
		const req = await fetch(this.pd + `/favorites/v1/players/${playerId}/favorites`, { headers: this.h });
		assertOk(req, "store.getFavorites");
		return JSON.parse(req.body) as getFavoritesResponse;
	}

	async getPurchaseHistory(cookies: any): Promise<getPurchaseHistoryResponse | null> {
		const userAgent = this.api.user_agent;

		async function getSSOSession(cookies: any) {
			const req = await fetch("https://auth.riotgames.com/authorize?client_id=player-support-zendesk&response_type=code&scope=openid%20email&redirect_uri=https://login.playersupport.riotgames.com/login_callback&ui_locales=en-us%20en-us", {
				headers: {
					"Content-Type": "application/json",
					"user-agent": userAgent,
					cookie: typeof cookies === "string" ? cookies : stringifyCookies(cookies),
				},
			});

			if (req.body.includes("OAuth2_Error")) {
				throw new ValError({ name: "AUTHENTICATION_ERROR", message: "An error occurred during authentication. Please try again later.", data: req });
			}

			assertOk(req, "store.getPurchaseHistory(redirect_uri) is ${req.statusCode}!", 303);

			if (!req.headers.location) {
				throw new ValError({ name: "REDIRECT_LOCATION_MISSING", message: "Redirect location header is missing.", data: req });
			}

			const second_redirect = await fetch(req.headers.location, {
				headers: {
					"Content-Type": "application/json",
					"user-agent": userAgent,
					cookie: typeof cookies === "string" ? cookies : stringifyCookies(cookies),
				},
				minVersion: true,
				rejectUnauthorized: false,
			});

			let sso: string | any[] = [];
			try {
				const setCookie = second_redirect.headers["set-cookie"];
				if (setCookie && Array.isArray(setCookie)) {
					sso = setCookie.filter((e) => e.includes("sso_session"));
				} else {
					throw new ValError({ name: "SET_COOKIE_ERROR", message: "Set-Cookie header is not an array or is missing.", data: second_redirect });
				}
			} catch (ex) {
				if (ex instanceof TypeError) throw new Error("REVOKE_SESSION");
				else if (ex instanceof Error) throw new ValError({ name: "SET_COOKIE_ERROR", message: "An error occurred while processing the Set-Cookie header.", data: ex });
				else throw ex;
			}

			if (sso.length < 1) {
				throw new ValError({ name: "EMAIL_UNVERIFIED", message: "Email is unverified. Please verify your email to proceed.", data: null });
			}
			return sso;
		}

		const sso_session = await getSSOSession(cookies);
		if (sso_session === undefined) return null;

		const purchase_req = await fetch("https://sspd.playersupport.riotgames.com/valorant_purchase_history", {
			headers: { cookie: sso_session },
		});
		assertOk(purchase_req, "store.getPurchaseHistory", 200);
		return JSON.parse(purchase_req.body) as getPurchaseHistoryResponse;
	}
}

class PlayerNamespace extends Namespace {
	async getMMR(playerId: string): Promise<PlayerMMRResponse> {
		const req = await fetch(this.pd + `/mmr/v1/players/${playerId}`, { headers: this.h });
		assertOk(req, "player.getMMR");
		return JSON.parse(req.body) as PlayerMMRResponse;
	}

	async getLoadout(playerId: string): Promise<PlayerLoadoutResponse> {
		const req = await fetch(this.pd + `/personalization/v3/players/${playerId}/playerloadout`, { headers: this.h });
		assertOk(req, "player.getLoadout");
		return JSON.parse(req.body) as PlayerLoadoutResponse;
	}

	async setLoadout(playerId: string, loadout: SetPlayerLoadoutBody): Promise<SetPlayerLoadoutResponse> {
		const req = await fetch(this.pd + `/personalization/v3/players/${playerId}/playerloadout`, {
			method: "PUT",
			headers: this.h,
			body: JSON.stringify(loadout),
		});
		assertOk(req, "player.setLoadout");
		return JSON.parse(req.body) as SetPlayerLoadoutResponse;
	}

	async getSettings(): Promise<getPlayerSettings> {
		const req = await fetch("https://player-preferences-usw2.pp.sgp.pvp.net/playerPref/v3/getPreference/Ares.PlayerSettings", {
			headers: this.h,
		});
		assertOk(req, "player.getSettings");
		return JSON.parse(req.body) as getPlayerSettings;
	}

	async saveSettings(body: string): Promise<getPlayerSettings> {
		const req = await fetch("https://player-preferences-usw2.pp.sgp.pvp.net/playerPref/v3/savePreference", {
			method: "PUT",
			headers: this.h,
			body: JSON.stringify({ type: "Ares.PlayerSettings", data: body }),
		});
		assertOk(req, "player.saveSettings");
		return JSON.parse(req.body) as getPlayerSettings;
	}

	async getAccountXp(playerId: string): Promise<AccountXPResponse> {
		const req = await fetch(this.pd + `/account-xp/v1/players/${playerId}`, { headers: this.h });
		assertOk(req, "player.getAccountXp");
		return JSON.parse(req.body) as AccountXPResponse;
	}

	async getSession(playerId: string): Promise<getSessionResponse> {
		const req = await fetch(this.glz + `/session/v1/sessions/${playerId}`, { headers: this.h });
		assertOk(req, "player.getSession");
		return JSON.parse(req.body) as getSessionResponse;
	}

	async getPenalties(): Promise<PenaltiesResponse> {
		const req = await fetch(this.pd + `/restrictions/v3/penalties`, { headers: this.h });
		assertOk(req, "player.getPenalties");
		return JSON.parse(req.body) as PenaltiesResponse;
	}

	async getNames(playerIds: string[]): Promise<getPlayersNameResponse[]> {
		const req = await fetch(this.pd + `/name-service/v2/players`, {
			method: "PUT",
			headers: this.h,
			body: JSON.stringify(playerIds),
		});
		assertOk(req, "player.getNames");
		return JSON.parse(req.body) as getPlayersNameResponse[];
	}

	async findAlias(gameName: string, tagLine?: string): Promise<GetAliasResponse | null> {
		let url = `https://api.account.riotgames.com/aliases/v1/aliases?gameName=${gameName}&startIndex=10`;
		if (tagLine) url += `&tagLine=${encodeURIComponent(tagLine)}`;
		const req = await fetch(url, { headers: this.h });
		if (req.statusCode === 404) return null;
		assertOk(req, "player.findAlias");
		return JSON.parse(req.body) as GetAliasResponse;
	}

	async getContract(playerId: string): Promise<ContractsResponse> {
		const req = await fetch(this.pd + `/contracts/v1/contracts/${playerId}`, { headers: this.h });
		assertOk(req, "player.getContract");
		return JSON.parse(req.body) as ContractsResponse;
	}

	/** Activate a special (agent/event) contract. */
	async activateContract(playerId: string, contractId: string): Promise<ContractsResponse> {
		const req = await fetch(this.pd + `/contracts/v1/contracts/${playerId}/special/${contractId}`, { method: "POST", headers: this.h });
		assertOk(req, "player.activateContract");
		return JSON.parse(req.body) as ContractsResponse;
	}

	/** Contract, mission, XP and Kingdom Credit progress earned in one match. */
	async getContractMatch(playerId: string, matchId: string): Promise<ContractMatchResponse> {
		const req = await fetch(this.pd + `/contracts/v1/players/${playerId}/matches/${matchId}`, { headers: this.h });
		assertOk(req, "player.getContractMatch");
		return JSON.parse(req.body) as ContractMatchResponse;
	}

	/** Per-map ratings (region index) for an act. */
	async getRegionIndex(playerId: string, seasonId: string): Promise<PlayerRegionIndexResponse> {
		const req = await fetch(this.pd + `/region-index/v1/players/${playerId}?seasonID=${encodeURIComponent(seasonId)}`, { headers: this.h });
		assertOk(req, "player.getRegionIndex");
		return JSON.parse(req.body) as PlayerRegionIndexResponse;
	}
}

class PartyNamespace extends Namespace {
	async get(partyId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}`, { headers: this.h });
		assertOk(req, "party.get");
		return JSON.parse(req.body) as PartyResponse;
	}

	async getByPlayer(playerId: string): Promise<PartyPlayerResponse> {
		const req = await fetch(this.glz + `/parties/v1/players/${playerId}`, { headers: this.h });
		assertOk(req, "party.getByPlayer");
		return JSON.parse(req.body) as PartyPlayerResponse;
	}

	async removePlayer(puuid: string): Promise<void> {
		const req = await fetch(this.glz + `/parties/v1/players/${puuid}`, { method: "DELETE", headers: this.h });
		assertOk(req, "party.removePlayer");
	}

	/** Start the range, bot training, tutorial, or a replay. `module` is empty for most game types. */
	async startSoloExperience(puuid: string, gameType: SoloExperienceGameType, module = ""): Promise<PartyPlayerResponse> {
		const body: StartSoloExperienceBody = { gameType, module };
		const req = await fetch(this.glz + `/parties/v1/players/${puuid}/startsoloexperience`, {
			method: "POST", headers: this.h, body: JSON.stringify(body),
		});
		assertOk(req, "party.startSoloExperience");
		return JSON.parse(req.body) as PartyPlayerResponse;
	}

	async setMemberReady(partyId: string, puuid: string, ready: boolean): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/members/${puuid}/setReady`, {
			method: "POST", headers: this.h, body: JSON.stringify({ ready }),
		});
		assertOk(req, "party.setMemberReady");
		return JSON.parse(req.body) as PartyResponse;
	}

	async refreshCompetitiveTier(partyId: string, puuid: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/members/${puuid}/refreshCompetitiveTier`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.refreshCompetitiveTier");
		return JSON.parse(req.body) as PartyResponse;
	}

	async refreshPlayerIdentity(partyId: string, puuid: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/members/${puuid}/refreshPlayerIdentity`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.refreshPlayerIdentity");
		return JSON.parse(req.body) as PartyResponse;
	}

	async refreshPings(partyId: string, puuid: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/members/${puuid}/refreshPings`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.refreshPings");
		return JSON.parse(req.body) as PartyResponse;
	}

	async changeQueue(partyId: string, queueId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/queue`, {
			method: "POST", headers: this.h, body: JSON.stringify({ queueId }),
		});
		assertOk(req, "party.changeQueue");
		return JSON.parse(req.body) as PartyResponse;
	}

	async startCustomGame(partyId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/startcustomgame`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.startCustomGame");
		return JSON.parse(req.body) as PartyResponse;
	}

	async enterMatchmakingQueue(partyId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/matchmaking/join`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.enterMatchmakingQueue");
		return JSON.parse(req.body) as PartyResponse;
	}

	async leaveMatchmakingQueue(partyId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/matchmaking/leave`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.leaveMatchmakingQueue");
		return JSON.parse(req.body) as PartyResponse;
	}

	async setAccessibility(partyId: string, accessibility: "OPEN" | "CLOSED"): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/accessibility`, {
			method: "POST", headers: this.h, body: JSON.stringify({ accessibility }),
		});
		assertOk(req, "party.setAccessibility");
		return JSON.parse(req.body) as PartyResponse;
	}

	async setCustomGameSettings(partyId: string, settings: SetCustomGameSettingsBody): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/customgamesettings`, {
			method: "POST", headers: this.h, body: JSON.stringify(settings),
		});
		assertOk(req, "party.setCustomGameSettings");
		return JSON.parse(req.body) as PartyResponse;
	}

	async invite(partyId: string, name: string, tagline: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/invites/name/${encodeURIComponent(name)}/tag/${encodeURIComponent(tagline)}`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.invite");
		return JSON.parse(req.body) as PartyResponse;
	}

	async request(partyId: string): Promise<unknown> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/request`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.request");
		return JSON.parse(req.body);
	}

	async decline(partyId: string, requestId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/request/${requestId}/decline`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.decline");
		return JSON.parse(req.body) as PartyResponse;
	}

	async getChatToken(partyId: string): Promise<PartyTokenResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/muctoken`, { headers: this.h });
		assertOk(req, "party.getChatToken");
		return JSON.parse(req.body) as PartyTokenResponse;
	}

	async getVoiceToken(partyId: string): Promise<PartyTokenResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/voicetoken`, { headers: this.h });
		assertOk(req, "party.getVoiceToken");
		return JSON.parse(req.body) as PartyTokenResponse;
	}

	async disableCode(partyId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/invitecode`, {
			method: "DELETE", headers: this.h,
		});
		assertOk(req, "party.disableCode");
		return JSON.parse(req.body) as PartyResponse;
	}

	async generateCode(partyId: string): Promise<PartyResponse> {
		const req = await fetch(this.glz + `/parties/v1/parties/${partyId}/invitecode`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.generateCode");
		return JSON.parse(req.body) as PartyResponse;
	}

	async joinByCode(code: string): Promise<PartyPlayerResponse> {
		const req = await fetch(this.glz + `/parties/v1/players/joinbycode/${code}`, {
			method: "POST", headers: this.h,
		});
		assertOk(req, "party.joinByCode");
		return JSON.parse(req.body) as PartyPlayerResponse;
	}
}

class EsportsNamespace extends Namespace {
	async getUpcomingMatches(leagueIDs: string[], locale?: string, sport: string = "val"): Promise<EsportsUpcomingMatchesResponse> {
		const params = new URLSearchParams({ leagueID: leagueIDs.join(","), sport });
		if (locale) params.set("locale", locale);
		const req = await fetch(this.pd + `/esports-service/v2/upcomingMatches?${params}`, { headers: this.h });
		assertOk(req, "esport.getUpcomingMatches");
		return JSON.parse(req.body) as EsportsUpcomingMatchesResponse;
	}

	async getMatches(matchIds: string[], locale?: string, sport: string = "val"): Promise<EsportsMatchesResponse> {
		const params = new URLSearchParams({ sport });
		if (locale) params.set("locale", locale);
		const req = await fetch(this.pd + `/esports-service/v2/matches?${params}`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify({ MATCHIDS: matchIds } satisfies EsportsMatchesBody),
		});
		assertOk(req, "esport.getMatches");
		return JSON.parse(req.body) as EsportsMatchesResponse;
	}
}

class PremierNamespace extends Namespace {
	async getPlayer(puuid: string): Promise<PremierPlayerResponse> {
		const req = await fetch(this.pd + `/premier/v2/players/${puuid}`, { headers: this.h });
		assertOk(req, "premier.getPlayer");
		return JSON.parse(req.body) as PremierPlayerResponse;
	}

	async getPlayerCrests(puuid: string): Promise<PremierPlayerCrestsResponse> {
		const req = await fetch(this.pd + `/premier/v2/players/${puuid}/crests`, { headers: this.h });
		assertOk(req, "premier.getPlayerCrests");
		return JSON.parse(req.body) as PremierPlayerCrestsResponse;
	}

	async getEligibility(): Promise<PremierEligibilityResponse> {
		const req = await fetch(this.pd + `/premier/v1/player/eligibility`, { headers: this.h });
		assertOk(req, "premier.getEligibility");
		return JSON.parse(req.body) as PremierEligibilityResponse;
	}

	async getSeasons(affinity: string = this.api.region as string): Promise<PremierSeasonsResponse> {
		const req = await fetch(this.pd + `/premier/v1/affinities/${affinity}/premier-seasons`, { headers: this.h });
		assertOk(req, "premier.getSeasons");
		return JSON.parse(req.body) as PremierSeasonsResponse;
	}

	async getActiveSeason(affinity: string = this.api.region as string): Promise<PremierSeasonActiveResponse> {
		const req = await fetch(this.pd + `/premier/v1/affinities/${affinity}/premier-seasons/active`, { headers: this.h });
		assertOk(req, "premier.getActiveSeason");
		return JSON.parse(req.body) as PremierSeasonActiveResponse;
	}

	async getConferences(affinity: string = this.api.region as string): Promise<PremierConferencesResponse> {
		const req = await fetch(this.pd + `/premier/v1/affinities/${affinity}/conferences`, { headers: this.h });
		assertOk(req, "premier.getConferences");
		return JSON.parse(req.body) as PremierConferencesResponse;
	}

	async getRoster(rosterId: string): Promise<PremierRosterResponse> {
		const req = await fetch(this.pd + `/premier/v2/rosters/${rosterId}`, { headers: this.h });
		assertOk(req, "premier.getRoster");
		return JSON.parse(req.body) as PremierRosterResponse;
	}

	async getRosterMatchHistory(rosterId: string): Promise<PremierRosterMatchHistoryResponse> {
		const req = await fetch(this.pd + `/premier/v1/rosters/${rosterId}/matchhistory`, { headers: this.h });
		assertOk(req, "premier.getRosterMatchHistory");
		return JSON.parse(req.body) as PremierRosterMatchHistoryResponse;
	}

	async getRosterPublicInfo(rosterId: string): Promise<PremierRosterPublicInfoResponse> {
		const req = await fetch(this.pd + `/premier/v2/rosters/${rosterId}/publicInfo`, { headers: this.h });
		assertOk(req, "premier.getRosterPublicInfo");
		return JSON.parse(req.body) as PremierRosterPublicInfoResponse;
	}

	async setRosterCustomization(rosterId: string, body: SetPremierRosterCustomizationBody): Promise<unknown> {
		const req = await fetch(this.pd + `/premier/v1/rosters/${rosterId}/customization`, {
			method: "PUT",
			headers: this.h,
			body: JSON.stringify(body),
		});
		assertOk(req, "premier.setRosterCustomization");
		return JSON.parse(req.body);
	}
}

class RestrictionsNamespace extends Namespace {
	async getPenalties(): Promise<PenaltiesResponse> {
		const req = await fetch(this.pd + `/restrictions/v3/penalties`, { headers: this.h });
		assertOk(req, "restrictions.getPenalties");
		return JSON.parse(req.body) as PenaltiesResponse;
	}

	async getPlayerInterventions(): Promise<PlayerInterventionsResponse> {
		const req = await fetch(this.pd + `/restrictions/v1/activeFutureInterventions`, { headers: this.h });
		assertOk(req, "restrictions.getPlayerInterventions");
		return JSON.parse(req.body) as PlayerInterventionsResponse;
	}

	async getPlayerReportToken(matchId: string, offenderPuuid: string): Promise<PlayerReportTokenResponse> {
		const req = await fetch(this.pd + `/restrictions/v1/playerReportToken/${matchId}/${offenderPuuid}`, { headers: this.h });
		assertOk(req, "restrictions.getPlayerReportToken");
		return JSON.parse(req.body) as PlayerReportTokenResponse;
	}

	async getPlayerAvoidList(): Promise<PlayerAvoidListResponse> {
		const req = await fetch(this.pd + `/restrictions/v1/avoidList`, { headers: this.h });
		assertOk(req, "restrictions.getPlayerAvoidList");
		return JSON.parse(req.body) as PlayerAvoidListResponse;
	}
}

class GoldstarsNamespace extends Namespace {
	/** Every goldstar (post-match medal) definition. Same for all players; safe to cache long-term. */
	async getAll(): Promise<GoldstarsResponse> {
		const req = await fetch(this.pd + `/goldstars/v1/goldstars`, { headers: this.h });
		assertOk(req, "goldstars.getAll");
		return JSON.parse(req.body) as GoldstarsResponse;
	}

	/** Per-act goldstar summaries and recent match goldstars for any player. */
	async getPlayer(puuid: string): Promise<PlayerGoldstarsResponse> {
		const req = await fetch(this.pd + `/goldstars/v1/players/${puuid}`, { headers: this.h });
		assertOk(req, "goldstars.getPlayer");
		return JSON.parse(req.body) as PlayerGoldstarsResponse;
	}
}

class ActivitiesNamespace extends Namespace {
	/** Resolve a party's activity ID (needed for join links). */
	async lookup(partyId: string): Promise<ActivityLookupResponse> {
		const body: ActivityLookupBody = { product: "valorant", party: partyId };
		const req = await fetch(this.sgp + `/activities/v1/lookup`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify(body),
		});
		assertOk(req, "activities.lookup");
		return JSON.parse(req.body) as ActivityLookupResponse;
	}

	/** Create a shareable join code / `smartUrl` for an activity. */
	async createJoinLink(activityId: string): Promise<SharedJoinLinkResponse> {
		const req = await fetch(this.sgp + `/activities/v1/${activityId}/join-codes/shared`, { method: "POST", headers: this.h });
		assertOk(req, "activities.createJoinLink", [200, 201]);
		return JSON.parse(req.body) as SharedJoinLinkResponse;
	}

	/** Revoke an activity's shared join code. */
	async disableJoinLink(activityId: string): Promise<void> {
		const req = await fetch(this.sgp + `/activities/v1/${activityId}/join-codes/shared`, { method: "DELETE", headers: this.h });
		assertOk(req, "activities.disableJoinLink", [200, 204]);
	}
}

class MailboxNamespace extends Namespace {
	/** In-game mail for the authenticated player (`puuid` must be your own). */
	async getAll(puuid: string, query: MailboxQuery = {}): Promise<MailboxResponse> {
		const params = new URLSearchParams();
		if (query.count !== undefined) params.set("count", String(query.count));
		if (query.startIndex !== undefined) params.set("startIndex", String(query.startIndex));
		for (const state of query.includedStates ?? []) params.append("includedStates", state);
		const qs = params.toString();
		const req = await fetch(this.sgp + `/mailbox/v1/${puuid}/product/valorant${qs ? `?${qs}` : ""}`, { headers: this.h });
		assertOk(req, "mailbox.getAll");
		return JSON.parse(req.body) as MailboxResponse;
	}

	async get(puuid: string, mailId: string): Promise<Mail> {
		const req = await fetch(this.sgp + `/mailbox/v1/${puuid}/mail/${mailId}`, { headers: this.h });
		assertOk(req, "mailbox.get");
		return JSON.parse(req.body) as Mail;
	}

	async delete(puuid: string, mailId: string): Promise<void> {
		const req = await fetch(this.sgp + `/mailbox/v1/${puuid}/mail/${mailId}`, { method: "DELETE", headers: this.h });
		assertOk(req, "mailbox.delete", [200, 204]);
	}
}

/** Bloomline expects IDs as uppercase hex with no dashes. */
const toBloomlineId = (id: string) => id.replace(/-/g, "").toUpperCase();

class BloomlineNamespace extends Namespace {
	/** Bloomline (agent progression) for every agent. `BonsaiID` is the agent UUID. */
	async getPlayer(puuid: string): Promise<BloomlinePlayerResponse> {
		const req = await fetch(this.pd + `/bloomline/v0/players/${puuid}`, { headers: this.h });
		assertOk(req, "bloomline.getPlayer");
		return JSON.parse(req.body) as BloomlinePlayerResponse;
	}

	/** Bloomline for one agent, including `NumberModules` (agent stats). */
	async getBonsai(puuid: string, agentId: string): Promise<BloomlinePlayerResponse> {
		const req = await fetch(this.pd + `/bloomline/v0/players/${puuid}/bonsai/${agentId}`, { headers: this.h });
		assertOk(req, "bloomline.getBonsai");
		return JSON.parse(req.body) as BloomlinePlayerResponse;
	}

	/** Update an agent's Bloomline cosmetics and stat modules. UUIDs may be passed in either format. */
	async updateBonsai(puuid: string, agentId: string, body: UpdateBloomlineBonsaiBody): Promise<BloomlinePlayerResponse> {
		const normalized: UpdateBloomlineBonsaiBody = {
			bonsaiId: toBloomlineId(body.bonsaiId),
			hypeId: toBloomlineId(body.hypeId),
			backgroundId: toBloomlineId(body.backgroundId),
			clipId: toBloomlineId(body.clipId),
			borderId: toBloomlineId(body.borderId),
			moduleUpdates: body.moduleUpdates.map((m) => ({ iD: toBloomlineId(m.iD), type: toBloomlineId(m.type), item: toBloomlineId(m.item) })),
		};
		const req = await fetch(this.pd + `/bloomline/v0/players/${puuid}/bonsai/${agentId}`, {
			method: "POST",
			headers: this.h,
			body: JSON.stringify(normalized),
		});
		assertOk(req, "bloomline.updateBonsai");
		return JSON.parse(req.body) as BloomlinePlayerResponse;
	}

	/** Queues that progress Bloomline / track a performance score. */
	async getValidQueues(): Promise<BloomlineValidQueuesResponse> {
		const req = await fetch(this.pd + `/bloomline/v0/config/valid-queues`, { headers: this.h });
		assertOk(req, "bloomline.getValidQueues");
		return JSON.parse(req.body) as BloomlineValidQueuesResponse;
	}
}

class QRCodeNamespace {
	private qr: QRAuth;
	constructor(private api: API) {
		this.qr = new QRAuth();
	}

	/** Step 1 — create a QR session. Use the returned `login_url` to display the QR code. */
	create() {
		return this.qr.create();
	}

	/**
	 * High-level QR login — creates the session, calls `onQrCode` with the URL, polls until
	 * the user scans, then calls `api.auth.cookieReauth` so `api.data` and `api.region` are set.
	 *
	 * ```ts
	 * import qrcode from "qrcode";
	 * const countryCode = process.env.COUNTRY_CODE ?? "US";
	 * await api.qrcode.login(countryCode, url =>
	 *   qrcode.toString(url, { type: "terminal", small: true }).then(console.log)
	 * );
	 * ```
	 */
	async login(countryCode: string = process.env.COUNTRY_CODE ?? "US", onQrCode: (url: string) => Promise<void> | void, pollInterval = 2000): Promise<void> {
		const { loginUrl, sessionCookies, sdkSid } = await this.qr.create(countryCode);
		await onQrCode(loginUrl);

		while (true) {
			await new Promise<void>(r => setTimeout(r, pollInterval));
			const raw = await this.qr.poll(sdkSid, sessionCookies, countryCode);
			if (!raw) continue;

			const cookies = await this.qr.exchange(raw.success.login_token);
			const parsed = parseSetCookie(cookies);
			await this.api.auth.cookieReauth(`ssid=${parsed["ssid"]}`);
			break;
		}
	}
}

// node:zlib
export class API {
	private fetch: typeof fetch;
	public client_platform: ClientPlatform;
	public data: Data;
	public client_version: string;
	public region: string | null = null;
	public user_agent: string;

	public customgame: CustomGameNamespace;
	public pregame: PregameNamespace;
	public coregame: CoreGameNamespace;
	public matches: MatchesNamespace;
	public store: StoreNamespace;
	public player: PlayerNamespace;
	public party: PartyNamespace;
	public auth: AuthNamespace;
	public esport: EsportsNamespace;
	public premier: PremierNamespace;
	public restrictions: RestrictionsNamespace;
	public goldstars: GoldstarsNamespace;
	public activities: ActivitiesNamespace;
	public mailbox: MailboxNamespace;
	public bloomline: BloomlineNamespace;
	public qrcode: QRCodeNamespace;

	constructor() {
		this.fetch = fetch;
		this.data = {
			access_token: null,
			id_token: null,
			entitlements_token: null,
			puuid: null,
			userinfo: null,
		};
		this.client_platform = {
			platformType: "PC",
			platformOS: "Windows",
			platformOSVersion: "10.0.22000.1.256.64bit",
			platformChipset: "Unknown",
		};
		this.client_version = "";
		this.region = null;
		this.user_agent = `Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/114.0.0.0 Mobile Safari/537.36`;

		this.auth = new AuthNamespace(this);
		this.customgame = new CustomGameNamespace(this);
		this.pregame = new PregameNamespace(this);
		this.coregame = new CoreGameNamespace(this);
		this.matches = new MatchesNamespace(this);
		this.store = new StoreNamespace(this);
		this.player = new PlayerNamespace(this);
		this.party = new PartyNamespace(this);
		this.esport = new EsportsNamespace(this);
		this.premier = new PremierNamespace(this);
		this.restrictions = new RestrictionsNamespace(this);
		this.goldstars = new GoldstarsNamespace(this);
		this.activities = new ActivitiesNamespace(this);
		this.mailbox = new MailboxNamespace(this);
		this.bloomline = new BloomlineNamespace(this);
		this.qrcode = new QRCodeNamespace(this);
	}

	/**
	 * Initialize with pre-fetched tokens. Automatically fetches the client version.
	 *
	 * ```ts
	 * await api.init({ accessToken: "eyJ...", entitlementsToken: "eyJ...", puuid: "xxx", region: "na" });
	 * ```
	 */
	async init(tokens: { accessToken: string; entitlementsToken: string; puuid: string; region: string }): Promise<this> {
		this.data.access_token = tokens.accessToken;
		this.data.entitlements_token = tokens.entitlementsToken;
		this.data.puuid = tokens.puuid;
		this.region = tokens.region;
		await this.getClientVersion();
		return this;
	}

	getPlayerDataServiceUrl(region: region) {
		return `https://pd.${region}.a.pvp.net`;
	}

	getPartyServiceUrl(region: region) {
		return `https://glz-${region}-1.${region}.a.pvp.net`;
	}

	getSharedDataServiceUrl(region: region) {
		return `https://shared.${region}.a.pvp.net`;
	}

	getPlayerDataPregameURL(region: region) {
		return `https://glz-${region}-1.${region}.a.pvp.net/pregame`;
	}

	getCoreGameDataServiceURL(region: region) {
		return `https://glz-${region}-1.${region}.a.pvp.net/core-game`;
	}

	generateRequestHeaders(extraHeaders: Record<string, string> = {}) {
		if (!this.client_version) {
			throw new ValError({
				name: "CLIENT_VERSION_NOT_SET",
				message: "Client version is not set. Please set 'client_version' before making requests.",
				data: { client_version: null },
			});
		}
		return {
			"Content-Type": "application/json",
			Authorization: `Bearer ${this.data.access_token}`,
			"X-Riot-Entitlements-JWT": this.data.entitlements_token,
			"X-Riot-ClientVersion": this.client_version,
			"X-Riot-ClientPlatform": Buffer.from(JSON.stringify(this.client_platform)).toString("base64"),
			...extraHeaders,
		} as Record<string, string>;
	}

	async getClientVersion(): Promise<any> {
		return await this.fetch("https://valorant-api.com/v1/version").then((response) => {
			const res = JSON.parse(response.body) as ValorantApiVersion;
			this.client_version = res.data.riotClientVersion;
			return res.data;
		});
	}

	async getContent(): Promise<FetchContentResponse> {
		const req = await fetch(this.getSharedDataServiceUrl(this.region as region) + `/content-service/v3/content`, {
			headers: this.generateRequestHeaders(),
		});
		assertOk(req, "getContent");
		return JSON.parse(req.body) as FetchContentResponse;
	}

	async getConfig(region: string): Promise<ConfigResponse> {
		const req = await fetch(this.getSharedDataServiceUrl(this.region as region) + "/v1/config/" + region);
		assertOk(req, "getConfig");
		return JSON.parse(req.body) as ConfigResponse;
	}
}
