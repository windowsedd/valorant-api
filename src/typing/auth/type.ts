import type { AxiosRequestConfig } from "axios";
import type { LocalRiotClientAPI } from "../../core/local";
import type { XmppRegionObject } from "../../xmpp/helpers/endpoints";

// ─── Riot auth endpoints ──────────────────────────────────────────────────────

export type AuthRequestResponse = {
	type: "success" | "multifactor";
	success?: {
		login_token: string;
		redirect_url: string;
		is_console_link_session: boolean;
		auth_method: string;
		puuid: string;
	};
	multifactor?: {
		method: string;
		methods: string[];
		email: string;
		mode: string;
		auth_method: string;
	};
	country: string;
	platform: string;
	error?: string;
};

export type EntitlementTokenResponse = {
	entitlements_token: string;
};

export type PASTokenResponse = string;

// ─── XMPP / ValorantAuth options ─────────────────────────────────────────────

export interface TokenStorage {
	accessToken?: string;
	pasToken?: string;
	entitlementsToken?: string;
	puuid?: string;
	region?: XmppRegionObject;
	ssidCookie?: string;
}

export interface TokenAuth {
	accessToken: string;
	pasToken?: string;
	entitlementsToken?: string;
}

export interface CookieAuth {
	ssidCookie: string;
}

export interface QrAuth {
	onQrCode: (url: string) => void | Promise<void>;
	pollInterval?: number;
	countryCode?: string;
}

export interface PasswordAuth {
	username: string;
	password: string;
}

export interface LocalAuth {
	local: true | LocalRiotClientAPI;
}

export interface ValorantAuthConfig {
	region?: XmppRegionObject;
	custom2faLogic?: Function;
	sessionAuthBody?: SessionAuthBody;
	axiosConfig?: AxiosRequestConfig;
	automaticReauth?: boolean;
}

interface SessionAuthBody {
	acr_values: "";
	claims: "";
	client_id: "riot-client" | (string & {});
	nonce: string | number;
	code_challenge: "";
	code_challenge_method: "";
	redirect_uri: "http://localhost/redirect" | (string & {});
	response_mode?: ("query" | "fragment") | (string & {});
	response_type: ("code" | "token" | "id_token" | "token id_token" | "code id_token" | "code id_token token") | (string & {});
	scope?: "openid link ban lol_region lol summoner offline_access" | (string & {});
	[propName: string]: any;
}

// ─── Client-side auth helpers ─────────────────────────────────────────────────

export interface ClientPlatform {
	platformType: string;
	platformOS: string;
	platformOSVersion: string;
	platformChipset: string;
}

export type region = "eu" | "ap" | "na" | "br" | "kr" | "latam";
