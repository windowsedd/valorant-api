import { v4 } from "uuid";
import { CaptchaSolver } from "../slover/struct";
import { parseSetCookie, stringifyCookies } from "../utils";

const USER_AGENT = "RiotGamesApi/24.9.1.4445 client-config (Windows;10;;Professional, x64) riot_client/0";

/**
 * Read all Set-Cookie headers as an array. `headers.get("set-cookie")` comma-joins them
 * together with their attributes, which is unsafe to feed back into a Cookie header, so
 * prefer getSetCookie() (available in Bun/undici).
 */
function getSetCookies(res: Response): string[] {
	const headers = res.headers as Headers & { getSetCookie?: () => string[] };
	return typeof headers.getSetCookie === "function" ? headers.getSetCookie() : [];
}

export class Credentials {
	private username: string;
	private password: string;
	private solver: CaptchaSolver | null;

	constructor({ username, password, solver }: { username: string; password: string; solver?: CaptchaSolver }) {
		this.username = username;
		this.password = password;
		this.solver = solver ?? null;
	}

	async login(remember: boolean = true): Promise<any> {
		const sdk_sid = v4();
		// Cookie jar carried across all three requests — the Cloudflare __cf_bm cookie and the
		// clid/asid session cookies must persist or Riot rejects the captcha/session pairing.
		const jar: Record<string, string> = {};

		const authRes = await fetch("https://auth.riotgames.com/api/v1/authorization", {
			method: "POST",
			headers: { "Content-Type": "application/json", "User-Agent": USER_AGENT },
			body: JSON.stringify({
				client_id: "play-valorant-web-prod",
				nonce: "1",
				redirect_uri: "http://playvalorant.com/opt_in",
				response_type: "token id_token",
				scope: "account openid",
			}),
		});
		Object.assign(jar, parseSetCookie(getSetCookies(authRes)));

		const loginRes = await fetch("https://authenticate.riotgames.com/api/v1/login", {
			referrer: "https://authenticate.riotgames.com/?client_id=play-valorant-web-prod&method=riot_identity&platform=web&redirect_uri=https%3A%2F%2Fauth.riotgames.com%2Fauthorize%3Fclient_id%3Dplay-valorant-web-prod%26nonce%3D1%26redirect_uri%3Dhttps%3A%2F%2Fplayvalorant.com%2Fopt_in%26response_type%3Dtoken%20id_token%26scope%3Daccount%20openid",
			method: "POST",
			headers: {
				"Content-Type": "application/json",
				"User-Agent": USER_AGENT,
				Cookie: stringifyCookies(jar),
			},
			body: JSON.stringify({
				clientId: "play-valorant-web-prod",
				language: "en-GB",
				platform: "windows",
				remember,
				riot_identity: { language: "en_GB", state: "auth" },
				sdkVersion: sdk_sid,
				type: "auth",
			}),
		});
		Object.assign(jar, parseSetCookie(getSetCookies(loginRes)));

		const challenge = (await loginRes.json()) as any;

		if (challenge?.captcha?.type === "hcaptcha") {
			if (!this.solver) throw new Error("Captcha required but no solver provided");
			const { key, data } = challenge.captcha.hcaptcha;
			const captchaToken = await this.solver.token(data, key);
			return this.submitAuth(captchaToken, remember, jar);
		}

		return challenge;
	}

	private async submitAuth(captchaToken: string, remember: boolean, jar: Record<string, string>): Promise<any> {
		const res = await fetch("https://authenticate.riotgames.com/api/v1/login", {
			method: "PUT",
			headers: {
				"Content-Type": "application/json",
				"User-Agent": USER_AGENT,
				Host: "authenticate.riotgames.com",
				Cookie: stringifyCookies(jar),
			},
			body: JSON.stringify({
				type: "auth",
				riot_identity: {
					captcha: `hcaptcha ${captchaToken}`,
					language: "en_GB",
					password: this.password,
					remember,
					username: this.username,
				},
			}),
		});
		if (!res.ok) throw new Error(`Riot auth submit failed: HTTP ${res.status}`);

		const json = (await res.json()) as any;
		// Riot returns 200 with an `error` field (e.g. "auth_failure") on rejected credentials;
		// surface it instead of returning a success-shaped object with no tokens.
		if (json?.error) throw new Error(`Riot login rejected: ${json.error}`);
		return json;
	}
}
