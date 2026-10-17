export type PlayerInfoResponse = {
	country: string;
	sub: string;
	email_verified: boolean;
	player_plocale?: unknown | null;
	country_at: number | null;
	pw: {
		cng_at: number;
		reset: boolean;
		must_reset: boolean;
	};
	phone_number_verified: boolean;
	account_verified: boolean;
	ppid?: unknown | null;
	federated_identity_providers: string[];
	player_locale: string | null;
	acct: {
		type: number;
		state: string;
		adm: boolean;
		game_name: string;
		tag_line: string;
		created_at: number;
	};
	age: number;
	jti: string;
	affinity: Record<string, string>;
};

export type getPlayersNameResponse = {
	DisplayName: string;
	Subject: string;
	GameName: string;
	TagLine: string;
};

export type GetAliasResponse = {
	puuid: string;
	alias: {
		game_name: string;
		tag_line: string;
	};
}[];

export type getPlayerSettings = {
	type: string;
	data: string;
	modified: number;
};

export type PlayerLoadoutResponse = {
	Subject: string;
	Version: number;
	Guns: {
		ID: string;
		CharmInstanceID?: string | undefined;
		CharmID?: string | undefined;
		CharmLevelID?: string | undefined;
		SkinID: string;
		SkinLevelID: string;
		ChromaID: string;
		Attachments: unknown[];
	}[];
	ActiveExpressions: {
		TypeID: string;
		AssetID: string;
	}[];
	DynamicOptions: unknown;
	Identity: {
		PlayerCardID: string;
		PlayerTitleID: string;
		AccountLevel: number;
		PreferredLevelBorderID: string;
		HideAccountLevel: boolean;
	};
	Incognito: boolean;
};

type GunLoadout = {
	ID: string;
	CharmInstanceID?: string | undefined;
	CharmID?: string | undefined;
	CharmLevelID?: string | undefined;
	SkinID: string;
	SkinLevelID: string;
	ChromaID: string;
	Attachments: unknown[];
};

type SprayLoadout = {
	EquipSlotID: string;
	SprayID: string;
	SprayLevelID: null;
};

type IdentityLoadout = {
	PlayerCardID: string;
	PlayerTitleID: string;
	AccountLevel: number;
	PreferredLevelBorderID: string;
	HideAccountLevel: boolean;
};

export type SetPlayerLoadoutBody = {
	Guns: GunLoadout[];
	Sprays: SprayLoadout[];
	Identity: IdentityLoadout;
	Incognito: boolean;
};

export type SetPlayerLoadoutResponse = {
	Subject: string;
	Version: number;
	Guns: GunLoadout[];
	Sprays: SprayLoadout[];
	Identity: IdentityLoadout;
	Incognito: boolean;
};

export type AccountXPResponse = {
	Version: number;
	Subject: string;
	Progress: {
		Level: number;
		XP: number;
	};
	History: {
		ID: string;
		MatchStart: string;
		StartProgress: { Level: number; XP: number };
		EndProgress: { Level: number; XP: number };
		XPDelta: number;
		XPSources: {
			ID: "time-played" | "match-win" | "first-win-of-the-day";
			Amount: number;
		}[];
		XPMultipliers: unknown[];
	}[];
	LastTimeGrantedFirstWin: string;
	NextTimeFirstWinAvailable: string;
};

export type PlayerMMRResponse = {
	Version: number;
	Subject: string;
	NewPlayerExperienceFinished: boolean;
	QueueSkills: Record<string, {
		TotalGamesNeededForRating: number;
		TotalGamesNeededForLeaderboard: number;
		CurrentSeasonGamesNeededForRating: number;
		SeasonalInfoBySeasonID: Record<string, {
			SeasonID: string;
			NumberOfWins: number;
			NumberOfWinsWithPlacements: number;
			NumberOfGames: number;
			Rank: number;
			CapstoneWins: number;
			LeaderboardRank: number;
			CompetitiveTier: number;
			RankedRating: number;
			WinsByTier: Record<string, number> | null;
			GamesNeededForRating: number;
			TotalWinsNeededForRank: number;
		}>;
	}>;
	LatestCompetitiveUpdate: {
		MatchID: string;
		MapID: string;
		SeasonID: string;
		MatchStartTime: number;
		TierAfterUpdate: number;
		TierBeforeUpdate: number;
		RankedRatingAfterUpdate: number;
		RankedRatingBeforeUpdate: number;
		RankedRatingEarned: number;
		RankedRatingPerformanceBonus: number;
		CompetitiveMovement: "MOVEMENT_UNKNOWN";
		AFKPenalty: number;
	};
	IsLeaderboardAnonymized: boolean;
	IsActRankBadgeHidden: boolean;
};

export type CompetitiveUpdatesResponse = {
	Version: number;
	Subject: string;
	Matches: {
		MatchID: string;
		MapID: string;
		SeasonID: string;
		MatchStartTime: number;
		TierAfterUpdate: number;
		TierBeforeUpdate: number;
		RankedRatingAfterUpdate: number;
		RankedRatingBeforeUpdate: number;
		RankedRatingEarned: number;
		RankedRatingPerformanceBonus: number;
		CompetitiveMovement: "MOVEMENT_UNKNOWN";
		AFKPenalty: number;
	}[];
};

// ─── Region Index (map ratings) ───────────────────────────────────────────────

export type RegionIndexValues = {
	/** Weighted, 0–1 */
	winRate: number;
	/** Weighted, 0–1 */
	attackWinRate: number;
	/** Weighted, 0–1 */
	defenseWinRate: number;
	/** Weighted performance score */
	tempValueF: number;
	/** Map rating, observed range 0–500 */
	regionIndex: number;
	totalGames: number;
	computedFromValidSeasons: boolean;
};

export type RegionIndexMatch = {
	matchId: string;
	agentId: string;
	/** 0 on the first match of the act */
	actIndexBefore: number;
	actIndexAfter: number;
	tempValueF: number;
	attackWinRate: number;
	defenseWinRate: number;
	outcome: "Win" | "Lose" | "Draw";
};

export type PlayerRegionIndexResponse = {
	subject: string;
	/** `"pc"` on PC */
	platformGroup: string;
	seasonId: string;
	/** Keyed by map UUID (valorant-api.com `uuid`); only maps played this season */
	regionData: Record<string, {
		regionId: string;
		values: RegionIndexValues;
		/** Observed as all zeros */
		deltaValues: RegionIndexValues;
		/** `matchHistory` entry with the highest `tempValueF` */
		bestMatch: RegionIndexMatch;
		/** Newest first */
		matchHistory: RegionIndexMatch[];
		topAgents: { agentId: string }[];
		version: number;
	}>;
};
