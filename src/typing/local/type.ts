// ─── Chat conversation ────────────────────────────────────────────────────────

export interface ChatUiState {
	changedSinceHidden: boolean;
	hidden: boolean;
}

export interface ChatConversation {
	cid: string;
	type: "chat" | "groupchat" | (string & {});
	muted: boolean;
	unread_count: number;
	direct_messages?: boolean;
	global_readership?: boolean;
	message_history?: boolean;
	mid?: string;
	mutedRestriction?: boolean;
	uiState?: ChatUiState;
}

export interface ChatConversationsResponse {
	conversations: ChatConversation[];
}

// ─── Chat participants ────────────────────────────────────────────────────────

export interface ChatParticipant {
	activePlatform: string;
	cid: string;
	game_name: string;
	game_tag: string;
	muted: boolean;
	name: string;
	pid: string;
	puuid: string;
	region: string;
}

export interface ChatParticipantsResponse {
	participants: ChatParticipant[];
}

// ─── Chat messages ────────────────────────────────────────────────────────────

export type ChatMessageType = "chat" | "groupchat" | "system" | (string & {});

export interface ChatMessage {
	body: string;
	cid: string;
	game_name: string;
	game_tag: string;
	id: string;
	mid: string;
	name: string;
	pid: string;
	puuid: string;
	read: boolean;
	region: string;
	time: number;
	type: ChatMessageType;
}

export interface ChatHistoryResponse {
	messages: ChatMessage[];
}

export interface SendChatBody {
	cid: string;
	message: string;
	type: ChatMessageType;
}

/** `GET /product-session/v1/external-sessions` — keyed by session ID */
export type SessionsResponse = Record<string, {
	exitCode: number;
	exitReason: null;
	isInternal: boolean;
	launchConfiguration: {
		/** Parse for shard, region and PUUID */
		arguments: string[];
		executable: string;
		locale: string | null;
		voiceLocale: null;
		workingDirectory: string;
	};
	patchlineFullName: "VALORANT" | "riot_client" | (string & {});
	patchlineId: "" | "live" | "pbe" | (string & {});
	phase: string;
	productId: "valorant" | "riot_client" | (string & {});
	version: string;
}>;

export interface RSOUserInfoResponse {
	/** JSON-encoded user info */
	userInfo: string;
}

export interface ClientRegionResponse {
	locale: string;
	region: string;
	webLanguage: string;
	webRegion: string;
}

export interface AccountAliasResponse {
	active: boolean;
	/** Epoch milliseconds */
	created_datetime: number;
	game_name: string;
	summoner: boolean;
	tag_line: string;
}

export interface ChatSessionResponse {
	federated: boolean;
	game_name: string;
	game_tag: string;
	loaded: boolean;
	name: string;
	pid: string;
	puuid: string;
	region: string;
	resource: string;
	state: string;
}

export interface LocalPresence {
	actor?: unknown;
	basic: string;
	details?: unknown;
	game_name: string;
	game_tag: string;
	location?: unknown;
	msg?: unknown;
	name: string;
	patchline?: unknown;
	pid: string;
	platform?: unknown;
	/** Base64-encoded JSON (VALORANT only) — party, in-progress score, etc. */
	private: string | null;
	privateJwt?: unknown;
	product: "valorant" | "league_of_legends" | (string & {});
	puuid: string;
	region: string;
	resource: string;
	state: "mobile" | "dnd" | "away" | "chat" | (string & {});
	summary: string;
	/** Epoch milliseconds */
	time: number;
}

export interface PresencesResponse {
	presences: LocalPresence[];
}
