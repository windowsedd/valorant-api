import type { PlayerInfoResponse } from "./riot";

export interface ClientPlatform {
	platformType: string;
	platformOS: string;
	platformOSVersion: string;
	platformChipset: string;
}

export interface Data {
	access_token: string | null;
	id_token: string | null;
	entitlements_token: string | null;
	puuid: string | null;
	userinfo: PlayerInfoResponse | null;
}

export interface CookiesAuthResponse {
	success: boolean;
	data: Data;
}

export type region = "eu" | "ap" | "na" | "br" | "kr" | "latam";
