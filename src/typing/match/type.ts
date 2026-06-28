export type MatchReplayInfoType = "SUMMARY" | "REPLAY";

export type MatchReplayInfoResponse = {
	total: number;
	matchFileUrlsMap: Record<string, string>;
};

// ─── Match Details ────────────────────────────────────────────────────────────

export type MatchDetailsPlayerStats = {
	subject: string;
	kills: number;
	deaths: number;
	assists: number;
	roundsPlayed: number;
	score: number;
	playtimeMillis: number;
	abilityCasts: {
		grenadeCasts: number;
		ability1Casts: number;
		ability2Casts: number;
		ultimateCasts: number;
	} | null;
};

export type MatchDetailsPlayer = {
	subject: string;
	gameName: string;
	tagLine: string;
	platformInfo: {
		platformType: string;
		platformOS: string;
		platformOSVersion: string;
		platformChipset: string;
	};
	teamId: string;
	partyId: string;
	characterId: string;
	stats: MatchDetailsPlayerStats;
	roundDamage: {
		round: number;
		receiver: string;
		damage: number;
	}[];
	competitiveTier: number;
	isObserver: boolean;
	playerCard: string;
	playerTitle: string;
	preferredLevelBorder: string;
	accountLevel: number;
	sessionPlaytimeMinutes: number | null;
	behaviorFactors: {
		afkRounds: number;
		collisions: number;
		damageParticipationOutgoing: number;
		friendlyFireIncoming: number;
		friendlyFireOutgoing: number;
		mouseMovement: number;
		stayedInSpawnRounds: number;
	} | null;
	newPlayerExperienceDetails: unknown | null;
};

export type MatchDetailsKill = {
	timeSinceGameStartMillis: number;
	timeSinceRoundStartMillis: number;
	killer: string;
	victim: string;
	victimLocation: { x: number; y: number };
	assistants: string[];
	playerLocations: {
		subject: string;
		viewRadians: number;
		location: { x: number; y: number };
	}[];
	finishingDamage: {
		damageType: string;
		damageItem: string;
		isSecondaryFireMode: boolean;
	};
	round: number;
};

export type MatchDetailsRoundResult = {
	roundNum: number;
	roundResult: string;
	roundCeremony: string;
	winningTeam: string;
	bombPlanter: string | null;
	bombDefuser: string | null;
	plantRoundTime: number;
	plantPlayerLocations: unknown[] | null;
	plantLocation: { x: number; y: number };
	plantSite: string;
	defuseRoundTime: number;
	defusePlayerLocations: unknown[] | null;
	defuseLocation: { x: number; y: number };
	playerStats: {
		subject: string;
		kills: MatchDetailsKill[];
		damage: { receiver: string; damage: number; legshots: number; bodyshots: number; headshots: number }[];
		score: number;
		economy: { loadoutValue: number; weapon: string; armor: string; remaining: number; spent: number };
		ability: { grenadeEffects: null; ability1Effects: null; ability2Effects: null; ultimateEffects: null };
		wasAfk: boolean;
		wasPenalized: boolean;
		stayedInSpawn: boolean;
	}[];
	roundResultCode: string;
	playerEconomies: unknown[] | null;
	playerScores: unknown[] | null;
};

export type MatchDetailsTeam = {
	teamId: string;
	won: boolean;
	roundsPlayed: number;
	roundsWon: number;
	numPoints: number;
};

export type MatchDetailsResponse = {
	matchInfo: {
		matchId: string;
		mapId: string;
		gamePodId: string;
		gameLoopZone: string;
		gameServerAddress: string;
		gameVersion: string;
		gameLengthMillis: number;
		gameStartMillis: number;
		provisioningFlowID: string;
		isCompleted: boolean;
		customGameName: string;
		forcePostProcessing: boolean;
		queueID: string;
		gameMode: string;
		isRanked: boolean;
		isMatchSampled: boolean;
		seasonId: string;
		completionState: string;
		platformType: string;
		partyRRPenalties: Record<string, number>;
		shouldMatchDisablePenalties: boolean;
	};
	players: MatchDetailsPlayer[];
	coaches: { subject: string; teamId: string }[];
	teams: MatchDetailsTeam[];
	roundResults: MatchDetailsRoundResult[];
	kills: MatchDetailsKill[];
};
