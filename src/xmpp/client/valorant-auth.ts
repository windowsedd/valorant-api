import { API } from "../../core/api";
import { LocalRiotClientAPI } from "../../core/local";
import { QRAuth } from "../../core/qr-auth";
import type { CookieAuth, LocalAuth, PasswordAuth, QrAuth, TokenAuth, TokenStorage, ValorantAuthConfig } from "../../typing/auth/type";
import { XmppRegionObject, XmppRegions } from "../helpers/endpoints";
import { ValorantXmppClient } from "./valorant-xmpp";

export type { CookieAuth, LocalAuth, QrAuth, TokenAuth, TokenStorage, ValorantAuthConfig };

const defaultOptions: ValorantAuthConfig = {
	sessionAuthBody: {
		acr_values: "",
		claims: "",
		client_id: "riot-client",
		nonce: "1",
		code_challenge: "",
		code_challenge_method: "",
		redirect_uri: "http://localhost/redirect",
		response_type: "token id_token",
		response_mode: "query",
		scope: "openid link ban lol_region lol summoner offline_access",
	},
	automaticReauth: true,
};

const buildOptions = (options: ValorantAuthConfig) => new Object({ ...defaultOptions, ...options });

const isTokenAuth = (options: PasswordAuth | TokenAuth | CookieAuth | QrAuth | LocalAuth): options is TokenAuth =>
	(options as TokenAuth).accessToken !== undefined;

const isCookieAuth = (options: PasswordAuth | TokenAuth | CookieAuth | QrAuth | LocalAuth): options is CookieAuth =>
	(options as CookieAuth).ssidCookie !== undefined;

const isQrAuth = (options: PasswordAuth | TokenAuth | CookieAuth | QrAuth | LocalAuth): options is QrAuth =>
	(options as QrAuth).onQrCode !== undefined;

const isLocalAuth = (options: PasswordAuth | TokenAuth | CookieAuth | QrAuth | LocalAuth): options is LocalAuth =>
	"local" in options;

export class ValorantAuth {
	_xmppClientInstance: ValorantXmppClient;
	_config: ValorantAuthConfig;
	_reauthInterval: NodeJS.Timer | undefined;
	private _api: API;

	get tokenStorage(): {
		accessToken?: string;
		pasToken?: string;
		entitlementsToken?: string;
		puuid?: string;
		region?: XmppRegionObject;
		ssidCookie?: string;
	} {
		return this._xmppClientInstance.tokenStorage;
	}

	set tokenStorage(tokenStorage) {
		this._xmppClientInstance.tokenStorage = { ...this.tokenStorage, ...tokenStorage };
	}

	constructor(client: ValorantXmppClient, config?: ValorantAuthConfig) {
		this._xmppClientInstance = client;
		this._config = buildOptions(config ?? {});
		this._api = new API();
		return this;
	}

	_initWithAccessToken = async ({ accessToken, pasToken, entitlementsToken }: TokenAuth): Promise<void> => {
		this.tokenStorage = {
			accessToken,
			pasToken: pasToken ?? await this._api.auth.getPASToken(accessToken),
			entitlementsToken: entitlementsToken ?? await this._api.auth.getEntitlementToken(accessToken),
		};

		const decodedJwt = JSON.parse(Buffer.from(this.tokenStorage.pasToken!.split(".")[1]!, "base64").toString());
		this.tokenStorage = { puuid: decodedJwt.sub };

		if (typeof this._config.region === "undefined") {
			for (const region in XmppRegions) {
				const regionObj = XmppRegions[region as keyof typeof XmppRegions] as XmppRegionObject;
				if (regionObj?.lookupName === decodedJwt.affinity) {
					this.tokenStorage = { region: regionObj };
					break;
				}
			}
			if (typeof this.tokenStorage.region === "undefined") throw new Error(`InvalidRegion: ${JSON.stringify(decodedJwt)}`);
		} else {
			this.tokenStorage = { region: this._config.region };
		}
	};

	_initWithCookie = async ({ ssidCookie }: CookieAuth): Promise<void> => {
		const { data } = await this._api.auth.cookieReauth(ssidCookie);
		this.tokenStorage = { ssidCookie };
		await this._initWithAccessToken({
			accessToken: data.access_token!,
			entitlementsToken: data.entitlements_token!,
		});
	};

	_initWithQr = async ({ onQrCode, pollInterval = 2000, countryCode }: QrAuth): Promise<void> => {
		const qr = new QRAuth();
		const { loginUrl, sessionCookies, sdkSid } = await qr.create(countryCode ?? "US");

		await onQrCode(loginUrl);

		let cookies: string[] | null = null;
		while (!cookies) {
			await new Promise<void>(r => setTimeout(r, pollInterval));
			const raw = await qr.poll(sdkSid, sessionCookies, countryCode ?? "US");
			if (raw) cookies = await qr.exchange(raw.success.login_token);
		}

		return await this._initWithCookie({ ssidCookie: cookies.join("; ") });
	};

	_initWithLocal = async ({ local }: LocalAuth): Promise<void> => {
		const client = local === true ? LocalRiotClientAPI.initFromLockFile() : local;
		const { data } = await client.getEntitlementsToken();
		await this._initWithAccessToken({
			accessToken: data.accessToken,
			entitlementsToken: data.token,
		});
	};

	_reauth = async (): Promise<void> => {
		const { data } = await this._api.auth.cookieReauth(this.tokenStorage.ssidCookie!);
		this.tokenStorage = {
			accessToken: data.access_token!,
			entitlementsToken: data.entitlements_token!,
			pasToken: await this._api.auth.getPASToken(data.access_token!),
		};
	};

	async login(options?: TokenAuth | CookieAuth | QrAuth | LocalAuth): Promise<this> {
		if (typeof options !== "undefined") {
			if (isLocalAuth(options)) await this._initWithLocal(options);
			else if (isQrAuth(options)) await this._initWithQr(options);
			else if (isCookieAuth(options)) await this._initWithCookie(options);
			else if (isTokenAuth(options)) await this._initWithAccessToken(options);
			else throw new Error(`Invalid arguments! ${options}`);
		}

		if (this._config.automaticReauth) this._reauthInterval = setInterval(async () => await this._reauth(), (3600 - 300) * 1000) as NodeJS.Timer;

		return this;
	}

	destroy(): void {
		clearInterval(this._reauthInterval as NodeJS.Timeout);
	}
}
