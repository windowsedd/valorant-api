export type PlayerIdentity = {
	Subject: string;
	PlayerCardID: string;
	PlayerTitleID: string;
	AccountLevel: number;
	PreferredLevelBorderID: string;
	Incognito: boolean;
	HideAccountLevel: boolean;
};

export type SeasonalBadgeInfo = {
	SeasonID: string;
	NumberOfWins: number;
	WinsByTier: null;
	Rank: number;
	LeaderboardRank: number;
};

export type SpraySelection = {
	SocketID: string;
	SprayID: string;
	LevelID: string;
};

export type AESSelection = {
	SocketID: string;
	AssetID: string;
	TypeID: string;
};

export type LoadoutItem = {
	ID: string;
	TypeID: string;
	Sockets: Record<string, {
		ID: string;
		Item: { ID: string; TypeID: string };
	}>;
};
