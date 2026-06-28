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
