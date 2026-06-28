import axios from "axios";
import { v4 as uuid } from "uuid";
import { ValError } from "./error";

export interface QRSession {
	loginUrl: string;
	sessionCookies: string[];
	sdkSid: string;
	suuid: string;
	cluster: string;
	timestamp: string;
}

export interface QRPollResult {
	type: "success";
	success: {
		login_token: string;
		puuid: string;
		redirect_url: string;
	};
}

const UA_CONFIG    = "RiotGamesApi/24.9.1.4445 client-config (Windows;10;;Professional, x64) riot_client/0";
const UA_AUTH      = "RiotGamesApi/24.9.1.4445 rso-auth (Windows;10;;Professional, x64) riot_client/0";
const UA_AUTHN     = "RiotGamesApi/24.9.1.4445 rso-authenticator (Windows;10;;Professional, x64) riot_client/0";
const UA_AUTH_EXCH = "RiotGamesApi/24.10.1.4471 rso-auth (Windows;10;;Professional, x64) riot_client/0";

function traceHeaders(sdkSid: string, countryCode?: string) {
	const traceId   = uuid().replace(/-/g, "").slice(0, 32);
	const parentId  = uuid().replace(/-/g, "").slice(0, 16);
	return {
		"Accept-Encoding": "deflate, gzip, zstd",
		"Accept":          "application/json",
		"Connection":      "keep-alive",
		"baggage":         `sdksid=${sdkSid}`,
		"traceparent":     `00-${traceId}-${parentId}-00`,
		...(countryCode ? { "country-code": countryCode } : {}),
	};
}

export class QRAuth {
	/**
	 * Start a QR login session. Display `loginUrl` as a QR code for the user to scan
	 * with the Riot Mobile app.
	 */
	async create(countryCode = "US"): Promise<QRSession> {
		const sdkSid  = uuid();
		const trace   = traceHeaders(sdkSid, countryCode);

		await axios.get("https://clientconfig.rpg.riotgames.com/api/v1/config/public", {
			headers: { ...trace, "Host": "clientconfig.rpg.riotgames.com", "user-agent": UA_CONFIG },
			params: { os: "windows", region: "en", app: "Riot Client", version: "97.0.1.2366", patchline: "KeystoneFoundationLiveWin" },
		});

		await axios.get("https://auth.riotgames.com/.well-known/openid-configuration", {
			headers: { ...trace, "Host": "auth.riotgames.com", "user-agent": UA_AUTH },
		});

		const { data, headers } = await axios.post(
			"https://authenticate.riotgames.com/api/v1/login",
			{ client_id: "riot-client", language: "en", platform: "windows", remember: true, type: "auth", qrcode: {} },
			{ headers: { ...trace, "Host": "authenticate.riotgames.com", "Content-Type": "application/json", "user-agent": UA_AUTHN } },
		);

		const { cluster, suuid, timestamp } = data;
		if (!cluster || !suuid || !timestamp) {
			throw new ValError({ name: "QR_CREATE_ERROR", message: "Invalid QR session response", data });
		}

		return {
			loginUrl: `https://qrlogin.riotgames.com/riotmobile?cluster=${cluster}&suuid=${suuid}&timestamp=${timestamp}&utm_source=riotclient&utm_medium=client&utm_campaign=qrlogin-riotmobile`,
			sessionCookies: headers["set-cookie"] ?? [],
			sdkSid,
			suuid,
			cluster,
			timestamp,
		};
	}

	/**
	 * Poll for scan confirmation. Returns the result when the user has scanned and approved,
	 * or `null` if not yet scanned. Call in a loop until non-null.
	 */
	async poll(sdkSid: string, sessionCookies: string[], countryCode = "US"): Promise<QRPollResult | null> {
		try {
			const { data, status } = await axios.get("https://authenticate.riotgames.com/api/v1/login", {
				headers: {
					...traceHeaders(sdkSid, countryCode),
					"Host":         "authenticate.riotgames.com",
					"Content-Type": "application/json",
					"user-agent":   UA_AUTHN,
					"Cookie":       sessionCookies.join("; "),
				},
			});

			if (status === 200 && data?.type === "success") return data as QRPollResult;
			return null;
		} catch {
			return null;
		}
	}

	/**
	 * Exchange a login token (from `poll`) for a set of Riot session cookies.
	 * Pass the returned cookies to `api.auth.cookieReauth`.
	 */
	async exchange(loginToken: string): Promise<string[]> {
		const sdkSid  = uuid();
		const headers = {
			...traceHeaders(sdkSid),
			"Host":         "auth.riotgames.com",
			"Content-Type": "application/json",
			"user-agent":   UA_AUTH_EXCH,
		};

		const tokenRes = await axios.post(
			"https://auth.riotgames.com/api/v1/login-token",
			{ authentication_type: null, code_verifier: "", login_token: loginToken, persist_login: false },
			{ headers },
		);

		if (tokenRes.status !== 204) {
			throw new ValError({ name: "QR_EXCHANGE_ERROR", message: "Login token submission failed", data: tokenRes.data });
		}

		await axios.post(
			"https://auth.riotgames.com/api/v1/authorization",
			{
				acr_values: "", claims: "", client_id: "riot-client",
				code_challenge: "", code_challenge_method: "",
				nonce: uuid(), redirect_uri: "http://localhost/redirect",
				response_type: "token id_token",
				scope: "openid link ban lol_region account",
			},
			{ headers },
		);

		const cookies = tokenRes.headers["set-cookie"];
		if (!cookies?.length) {
			throw new ValError({ name: "QR_EXCHANGE_ERROR", message: "No cookies in exchange response", data: tokenRes.data });
		}

		return cookies;
	}
}
