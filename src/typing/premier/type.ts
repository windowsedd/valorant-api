export type PremierPlayerResponse = {
	puuid: string;
	rosterId: string;
	invites: unknown[];
	version: number;
	createdAt: number;
	updatedAt: number;
};

export type PremierPlayerCrestsResponse = {
	puuid: string;
	contenderEligibilityExpiry: string;
	seasons: Record<string, {
		seasonId: string;
		rosterId: string;
		rosterName: string;
		rosterTag: string;
		conference: string;
		division: number;
		points: number;
		crest: string;
		championshipPointRequirement: number;
		gamesPlayedByEventType: Record<string, number>;
	}>;
};

export type PremierEligibilityResponse = {
	subject: string;
	accountVerificationStatus: boolean;
	rankedPlacementCompletionStatus: boolean;
	matchLimitReached: boolean;
	isOnProvidedRoster: boolean;
	playerRestrictions?: unknown | null;
};

export type PremierSeasonEvent = {
	ID: string;
	Type: "LEAGUE" | "TOURNAMENT" | "SCRIM";
	StartDateTime: string;
	EndDateTime: string;
	SchedulePerConference?: unknown | null;
	MapSelectionStrategy: "RANDOM" | "PICKBAN";
	MapPoolMapIDs: string[];
	PointsRequiredToParticipate: number;
};

export type PremierSeasonConference = {
	id: string;
	key: string;
	isSuper: boolean;
	gamePods: string[];
	timezone: string;
	superConference: string;
	leaderboardPlayoffQualificationDateTime: string;
	leaderboardPromotionFinalizationDateTime: string;
};

export type PremierSeason = {
	ID: string;
	Name: string;
	CompetitiveSeasonID: string;
	PreviousPremierSeasonID: string;
	NextPremierSeasonID: string;
	IsActive: boolean;
	StartTime: string;
	EndTime: string;
	Events: PremierSeasonEvent[];
	ScheduledEvents: unknown[];
	Conferences: PremierSeasonConference[];
	Divisions: Array<{
		Division: number;
		DivisionName: string;
		DivisionGroup: string;
		EventPresetName: string;
	}>;
	DivisionThresholds: unknown[];
	EventPresets: Record<string, unknown>;
	FlawlessPointRequirement: number;
	ChampionshipPointRequirement: number;
	ChampionshipEventID: string;
	EnrollmentPhaseStartDateTime: string;
	EnrollmentPhaseEndDateTime: string;
	LeaderboardPlayoffQualificationDateTime: string;
	LeaderboardPromotionFinalizationDateTime: string;
	LeaderboardFinalizationDateTime: string;
	ContenderEligibilityExpiryDateTime: string;
	StageLockTime: string;
	ParticipationRewardsActIDs: string[];
	ParticipationRewards?: unknown;
	TournamentWinnerRewards?: unknown;
	DivisionWinnerRewards?: unknown;
};

export type PremierSeasonsResponse = {
	PremierSeasons: PremierSeason[];
};

export type PremierSeasonActiveResponse = PremierSeason;

export type PremierConference = {
	id: string;
	key: string;
	isSuper: boolean;
	gamePods: string[];
	timezone: string;
	superConference?: string;
	leaderboardPlayoffQualificationDateTime: string;
	leaderboardPromotionFinalizationDateTime: string;
};

export type PremierConferencesResponse = {
	PremierConferences: PremierConference[];
};

export type PremierRosterCustomization = {
	icon: string;
	primaryColor: string;
	secondaryColor: string;
	tertiaryColor: string;
};

export type SetPremierRosterCustomizationBody = PremierRosterCustomization;

export type PremierRosterMember = {
	puuid: string;
	role: "OWNER" | "MEMBER";
	roleId: number;
	createdAt: number;
};

export type PremierRosterSeason = {
	id: string;
	isEnrolled: boolean;
	conference: string;
	division: number;
	isProvisionalDivision: boolean;
	promotionApplied: boolean;
	points: number;
	wins: number;
	gamesPlayed: number;
	seasonMatchRoundWins: number;
	seasonMatchRoundsPlayed: number;
	crest: string;
	hasEarnedPromotionForNextSeason: boolean;
	hasEarnedPrestige: boolean;
};

export type PremierRosterResponse = {
	rosterId: string;
	affinity: string;
	name: string;
	tag: string;
	customization: PremierRosterCustomization;
	members: PremierRosterMember[];
	invites: unknown[];
	locks: unknown[];
	season: PremierRosterSeason;
	minimumRequiredMembersForEnrollment: number;
	matchesSinceReset: number;
	tournamentsSinceReset: number;
	version: { socialVersion: number; premierVersion: number };
	updatedAt: number;
	createdAt: number;
	seasonalInfoBySeasonID: Record<string, PremierRosterSeason>;
	prestige: { earnedPrestige: boolean; plating: string };
};

export type PremierRosterPublicInfoResponse = PremierRosterResponse;

export type PremierRosterMatchHistoryResponse = {
	id: string;
	leagueMatchHistory: {
		matchId: string;
		leaguePointsBefore: number;
		leaguePointsAfter: number;
		leaguePointsEarned: number;
		startTime: number;
	}[];
	tournamentMatchHistory: {
		tournamentId: string;
		finalPlacement: number;
		finalPlacementLeaguePointsBonus: number;
		leaguePointsBefore: number;
		leaguePointsAfter: number;
		leaguePointsEarned: number;
		startTime: number;
		matchEntries: Record<string, number>;
		tournamentMatchData: Record<string, {
			points: number;
			roundNumber: number;
			totalRounds: number;
			bracketType: string;
		}>;
	}[];
};
