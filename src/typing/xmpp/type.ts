import type { PresenceOutput } from "../../xmpp/client/presence/presence";
import type { RosterOutput } from "../../xmpp/client/friends/friends";

// ─── JID ─────────────────────────────────────────────────────────────────────

export interface JidObject {
	jid: string;
	local?: string;
	domain?: string;
	resource?: string;
}

// ─── Chat messages ────────────────────────────────────────────────────────────

export interface messageOutput {
	body: string;
	from: any;
	to: string;
	stamp: string;
	roster: any;
	id: string;
	type: string;
}

export interface matchMessageOutput {
	body: string;
	/** Full MUC JID, e.g. "matchId-blue@ares-coregame.jp1.pvp.net" */
	room: string;
	/** Sender nick (PUUID) within the MUC */
	senderNick: string;
	id: string;
	type: "groupchat";
}

// ─── Friend / roster ─────────────────────────────────────────────────────────

export interface RiotID {
	name: string;
	tagline: string;
}

export interface sendFriendRequestResponse {
	id: RiotID;
	platforms: {
		riot: RiotID;
	};
	jid: string;
	subscription: string;
	puuid: string;
}

export interface Friend {
	jid?: JidObject;
	puuid?: string;
	name?: string;
	tagline?: string;
	lolName?: string;
	preferredName?: string;
	note?: string;
	group?: string;
	isFriend?: boolean;
	isIncoming?: boolean;
	isOutgoing?: boolean;
}

// ─── Re-exports for convenience ───────────────────────────────────────────────

export type { PresenceOutput, RosterOutput };
