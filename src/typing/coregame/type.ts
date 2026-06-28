import type { PlayerIdentity, SeasonalBadgeInfo, SpraySelection, AESSelection, LoadoutItem } from "../shared/type";

export type CoreGamePlayerResponse = {
	Subject: string;
	MatchID: string;
	Version: number;
};

export type CoreGamePlayer = {
	Subject: string;
	TeamID: "Blue" | "Red" | string;
	CharacterID: string;
	PlayerIdentity: PlayerIdentity;
	SeasonalBadgeInfo: SeasonalBadgeInfo;
	IsCoach: boolean;
	IsAssociated: boolean;
};

export type CoreGameMatchResponse = {
	MatchID: string;
	Version: number;
	State: "IN_PROGRESS";
	MapID: string;
	ModeID: string;
	ProvisioningFlow: "Matchmaking" | "CustomGame";
	GamePodID: string;
	AllMUCName: string;
	TeamMUCName: string;
	TeamVoiceID: string;
	TeamMatchToken: string;
	IsReconnectable: boolean;
	ConnectionDetails: {
		GameServerHosts: string[];
		GameServerHost: string;
		GameServerPort: number;
		GameServerObfuscatedIP: number;
		GameClientHash: number;
		PlayerKey: string;
	};
	PostGameDetails: null;
	Players: CoreGamePlayer[];
	MatchmakingData: null;
};

export type CoreGameLoadout = {
	CharacterID: string;
	Loadout: {
		Subject: string;
		Sprays: { SpraySelections: SpraySelection[] };
		Expressions: { AESSelections: AESSelection[] };
		Items: Record<string, LoadoutItem>;
	};
};

export type CoreGameLoadoutsResponse = {
	Loadouts: CoreGameLoadout[];
};
