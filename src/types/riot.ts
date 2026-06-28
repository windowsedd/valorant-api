// ─── Shared in-game types ────────────────────────────────────────────────────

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

// ─── Pregame ──────────────────────────────────────────────────────────────────

export type PregamePlayerResponse = {
	Subject: string;
	MatchID: string;
	Version: number;
};

export type PregameMatchPlayer = {
	Subject: string;
	CharacterID: string;
	CharacterSelectionState: "" | "selected" | "locked";
	PregamePlayerState: "joined";
	CompetitiveTier: number;
	PlayerIdentity: PlayerIdentity;
	SeasonalBadgeInfo: SeasonalBadgeInfo;
	IsCaptain: boolean;
};

export type PregameTeam = {
	TeamID: "Blue" | "Red" | string;
	Players: PregameMatchPlayer[];
};

/** Shared schema for getMatch, selectCharacter, and lockCharacter responses */
export type PregameMatchResponse = {
	ID: string;
	Version: number;
	Teams: PregameTeam[];
	AllyTeam: PregameTeam | null;
	EnemyTeam: PregameTeam | null;
	ObserverSubjects: unknown[];
	MatchCoaches: unknown[];
	EnemyTeamSize: number;
	EnemyTeamLockCount: number;
	PregameState: "character_select_active" | "provisioned";
	LastUpdated: string;
	MapID: string;
	MapSelectPool: unknown[];
	BannedMapIDs: unknown[];
	MapSelectSteps: unknown[];
	MapSelectStep: number;
	Team1: string;
	GamePodID: string;
	Mode: string;
	VoiceSessionID: string;
	MUCName: string;
	TeamMatchToken: string;
	QueueID: string;
	ProvisioningFlowID: "Matchmaking" | "CustomGame";
	IsRanked: boolean;
	PhaseTimeRemainingNS: number;
	StepTimeRemainingNS: number;
	altModesFlagADA: boolean;
	TournamentMetadata: null;
	RosterMetadata: null;
};

export type PregameLoadout = {
	Subject: string;
	Sprays: { SpraySelections: SpraySelection[] };
	Expressions: { AESSelections: AESSelection[] };
	Items: Record<string, LoadoutItem>;
};

export type PregameLoadoutsResponse = {
	Loadouts: PregameLoadout[];
	LoadoutsValid: boolean;
};

// ─── CoreGame ─────────────────────────────────────────────────────────────────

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

// ─── Auth ─────────────────────────────────────────────────────────────────────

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
		/** Partially obscured email address */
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

export type RiotClientConfigResponse = {
	"chat.affinities": Record<string, string>;
	"chat.affinity_domains": Record<string, string>;
	"chat.port": number;
} & Record<string, unknown>;

// ─── Premier ─────────────────────────────────────────────────────────────────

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

export type PremierRosterMatchHistoryResponse = {
	id: string;
	leagueMatchHistory: {
		matchId: string;
		leaguePointsBefore: number;
		leaguePointsAfter: number;
		leaguePointsEarned: number;
		/** Milliseconds since epoch */
		startTime: number;
	}[];
	tournamentMatchHistory: {
		tournamentId: string;
		finalPlacement: number;
		finalPlacementLeaguePointsBonus: number;
		leaguePointsBefore: number;
		leaguePointsAfter: number;
		leaguePointsEarned: number;
		/** Unix timestamp (seconds) */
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

export type PremierRosterPublicInfoResponse = PremierRosterResponse;

export type SetPremierRosterCustomizationBody = PremierRosterCustomization;

// ─── Custom Game ─────────────────────────────────────────────────────────────

export type CustomGameConfigsResponse = {
	Enabled: boolean;
	EnabledMaps: string[];
	EnabledModes: string[];
	Queues: {
		QueueID: string;
		Enabled: boolean;
		TeamSize: number;
		NumTeams: number;
		MaxPartySize: number;
		MinPartySize: number;
		InvalidPartySizes: number[];
		Mode: string;
		IsRanked: boolean;
		IsTournament: boolean;
		IsPatient: boolean;
		Priority: number;
		/** Format: "mapId:weight" */
		MapWeights: string[];
		MapPool: string[];
		GameRules: Record<string, string>;
	}[];
	GamePodPingServiceInfo: Record<string, {
		SecurityHash: number;
		ObfuscatedIP: number;
		PingProxyAddress: string;
		PingProxyAddresses: string[];
	}>;
};

export type SetCustomGameSettingsBody = {
	Map: string;
	Mode: string;
	UseBots: boolean;
	GamePod: string;
	GameRules: {
		AllowGameModifiers: "true" | "false";
		PlayOutAllRounds: "true" | "false";
		SkipMatchHistory: "true" | "false";
		TournamentMode: "true" | "false";
		IsOvertimeWinByTwo: "true" | "false";
	};
};

// ─── Esports ──────────────────────────────────────────────────────────────────

export type EsportsUpcomingMatchesResponse = {
	Leagues: {
		ID: string;
		Name: string;
		ImageURL: string;
		TournamentIDs: string[];
		TeamIDs: string[] | null;
	}[];
	Tournaments: {
		ID: string;
		Name: string;
		LeagueID: string;
		LeagueName: string;
		StartTime: string;
		EndTime: string;
		StageIDs: string[];
		TeamIDs: string[];
	}[];
	Teams: {
		ID: string;
		Name: string;
		Code: string;
		BaseImageURL: string;
		HighResImageURL: string;
		LowResImageURL: string;
		HomeLeagueID: string;
		TeamMemberIDs: string[] | null;
		BundleID: string;
		BundleDataAssetID: string;
		DataAssetID: string;
	}[];
	Seasons: null;
	Splits: null;
};

export type EsportsMatchesBody = {
	MATCHIDS: string[];
};

export type EsportsMatchesResponse = {
	Matches: {
		ID: string;
		LeagueID: string;
		TournamentID: string;
		StageID: string;
		StageName: string;
		StructuralID: string;
		StartTime: string;
		State: "unstarted" | "inprogress" | "completed";
		Destinations: Record<string, {
			StructuralID: string;
			Type: string;
			Slot: number;
		}>;
		MatchTeams: {
			TeamID: string;
			OriginStructuralID: string;
			OriginType: string;
			OriginSlot: number;
			Result: "win" | "loss" | "";
			GameWins: number;
		}[];
		Streams: unknown[];
	}[];
};

// ─── Match Replay ─────────────────────────────────────────────────────────────

export type MatchReplayInfoType = "SUMMARY" | "REPLAY";

export type MatchReplayInfoResponse = {
	total: number;
	/** Signed URLs keyed by match ID */
	matchFileUrlsMap: Record<string, string>;
};

export type RiotGeoResponse = {
	token: string;
	/** The region IDs for PBE and live servers */
	affinities: {
		pbe: string;
		live: string;
	};
};

export type PlayerInfoResponse = {
	country: string;
	/** Player UUID */
	sub: string;
	email_verified: boolean;
	player_plocale?: unknown | null;
	/** Milliseconds since epoch */
	country_at: number | null;
	pw: {
		/** Milliseconds since epoch */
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
		/** Milliseconds since epoch */
		created_at: number;
	};
	age: number;
	jti: string;
	affinity: {
		[x: string]: string;
	};
};

export type FetchContentResponse = {
	DisabledIDs: unknown[];
	Seasons: {
		/** UUID */
		ID: string;
		Name: string;
		Type: "episode" | "act";
		/** Date in ISO 8601 format */
		StartTime: string;
		/** Date in ISO 8601 format */
		EndTime: string;
		IsActive: boolean;
	}[];
	Events: {
		/** UUID */
		ID: string;
		Name: string;
		/** Date in ISO 8601 format */
		StartTime: string;
		/** Date in ISO 8601 format */
		EndTime: string;
		IsActive: boolean;
	}[];
};

export type OwnedItemsResponse = {
	ItemTypeID: string;
	Entitlements: {
		/** UUID */
		TypeID: string;
		/** Item ID */
		ItemID: string;
	}[];
};

export type getEntitlementResponse = {
	EntitlementsByTypes: {
		ItemTypeID: string;
		Entitlements: {
			/** Type ID */
			TypeID: string;
			/** Item ID */
			ItemID: string;
			InstanceID?: string;
		}[];
	}[];
};

export type getFavoritesResponse = {
	Subject: string;
	FavoritedContent: {
		[key: string]: {
			/** UUID */
			FavoriteID: string;
			/** Item ID */
			ItemID: string;
		};
	};
};

export type getPlayerSettings = {
	type: string;
	data: string;
	modified: number;
};

export type PenaltiesResponse = {
	/** Player UUID */
	Subject: string;
	Penalties: unknown[];
	Version: number;
};

export interface getSessionResponse {
	subject: string;
	cxnState: string;
	cxnCloseReason: string;
	clientID: string;
	clientVersion: string;
	loopState: string;
	loopStateMetadata: string;
	version: number;
	lastHeartbeatTime: Date;
	expiredTime: Date;
	heartbeatIntervalMillis: number;
	playtimeNotification: string;
	playtimeMinutes: number;
	isRestricted: boolean;
	userinfoValidTime: Date;
	restrictionType: string;
	clientPlatformInfo: ClientPlatformInfo;
	connectionTime: Date;
	shouldForceInvalidate: boolean;
}

export interface ClientPlatformInfo {
	platformType: string;
	platformOS: string;
	platformOSVersion: string;
	platformChipset: string;
	platformDevice: string;
}

export type getPlayersNameResponse = {
	DisplayName: string;
	Subject: string;
	GameName: string;
	TagLine: string;
};

export type PartyPlayerResponse = {
	/** Player UUID */
	Subject: string;
	Version: number;
	/** Party ID */
	CurrentPartyID: string;
	Invites: null;
	Requests: {
		ID: string;
		/** Party ID */
		PartyID: string;
		/** Player UUID */
		RequestedBySubject: string;
		Subjects: string[];
		/** Date in ISO 8601 format */
		CreatedAt: string;
		/** Date in ISO 8601 format */
		RefreshedAt: string;
		ExpiresIn: number;
	}[];
	PlatformInfo: {
		platformType: "PC";
		platformOS: "Windows";
		platformOSVersion: string;
		platformChipset: "Unknown";
	};
};

export type PartyResponse = {
	/** Party ID */
	ID: string;
	MUCName: string;
	VoiceRoomID: string;
	Version: number;
	ClientVersion: string;
	Members: {
		/** Player UUID */
		Subject: string;
		CompetitiveTier: number;
		PlayerIdentity: {
			/** Player UUID */
			Subject: string;
			/** Card ID */
			PlayerCardID: string;
			/** Title ID */
			PlayerTitleID: string;
			AccountLevel: number;
			/** Preferred Level Border ID */
			PreferredLevelBorderID: string | "";
			Incognito: boolean;
			HideAccountLevel: boolean;
		};
		SeasonalBadgeInfo: null;
		IsOwner?: boolean | undefined;
		QueueEligibleRemainingAccountLevels: number;
		Pings: {
			Ping: number;
			GamePodID: string;
		}[];
		IsReady: boolean;
		IsModerator: boolean;
		UseBroadcastHUD: boolean;
		PlatformType: "PC";
	}[];
	State: string;
	PreviousState: string;
	StateTransitionReason: string;
	Accessibility: "OPEN" | "CLOSED";
	CustomGameData: {
		Settings: {
			/** Map ID */
			Map: string;
			/** Game Mode */
			Mode: string;
			UseBots: boolean;
			GamePod: string;
			GameRules: {
				AllowGameModifiers?: string | undefined;
				IsOvertimeWinByTwo?: string | undefined;
				PlayOutAllRounds?: string | undefined;
				SkipMatchHistory?: string | undefined;
				TournamentMode?: string | undefined;
			} | null;
		};
		Membership: {
			teamOne:
				| {
						/** Player UUID */
						Subject: string;
				  }[]
				| null;
			teamTwo:
				| {
						/** Player UUID */
						Subject: string;
				  }[]
				| null;
			teamSpectate:
				| {
						/** Player UUID */
						Subject: string;
				  }[]
				| null;
			teamOneCoaches:
				| {
						/** Player UUID */
						Subject: string;
				  }[]
				| null;
			teamTwoCoaches:
				| {
						/** Player UUID */
						Subject: string;
				  }[]
				| null;
		};
		MaxPartySize: number;
		AutobalanceEnabled: boolean;
		AutobalanceMinPlayers: number;
		HasRecoveryData: boolean;
	};
	MatchmakingData: {
		/** Queue ID */
		QueueID: string;
		PreferredGamePods: string[];
		SkillDisparityRRPenalty: number;
	};
	Invites: null;
	Requests: unknown[];
	/** Date in ISO 8601 format */
	QueueEntryTime: string;
	ErrorNotification: {
		ErrorType: string;
		ErroredPlayers:
			| {
					/** Player UUID */
					Subject: string;
			  }[]
			| null;
	};
	RestrictedSeconds: number;
	EligibleQueues: string[];
	QueueIneligibilities: string[];
	CheatData: {
		GamePodOverride: string;
		ForcePostGameProcessing: boolean;
	};
	XPBonuses: unknown[];
	/** Empty string when there is no invite code */
	InviteCode: string;
};

export type getPurchaseHistoryResponse = {
	account: {
		billing: {
			paymentHistory: {
				storefrontAccountCode: unknown;
				dateCreatedStr: Date;
				paymentMethodId: unknown;
				amount: string;
				currency: unknown;
			}[];
		};
		ares: {
			walletTransactions: {
				deltas: {
					amount: number;
					type: string;
				}[];
				createdTime: string;
			}[];
		};
	};
};

export type GetAliasResponse = {
	/** Player UUID */

	puuid: string;
	alias: {
		game_name: string;
		tag_line: string;
	};
}[];

export type PlayerLoadoutResponse = {
	/** Player UUID */
	Subject: string;
	Version: number;
	Guns: {
		/** UUID */
		ID: string;
		/** UUID */
		CharmInstanceID?: string | undefined;
		/** UUID */
		CharmID?: string | undefined;
		/** UUID */
		CharmLevelID?: string | undefined;
		/** UUID */
		SkinID: string;
		/** UUID */
		SkinLevelID: string;
		/** UUID */
		ChromaID: string;
		Attachments: unknown[];
	}[];
	ActiveExpressions: {
		TypeID: string;
		AssetID: string;
	}[];
	DynamicOptions: unknown;
	Identity: {
		/** UUID */
		PlayerCardID: string;
		/** UUID */
		PlayerTitleID: string;
		AccountLevel: number;
		/** UUID */
		PreferredLevelBorderID: string;
		HideAccountLevel: boolean;
	};
	Incognito: boolean;
};

export type AccountXPResponse = {
	Version: number;
	/** Player UUID */
	Subject: string;
	Progress: {
		Level: number;
		XP: number;
	};
	History: {
		/** Match ID */
		ID: string;
		/** Date in ISO 8601 format */
		MatchStart: string;
		StartProgress: {
			Level: number;
			XP: number;
		};
		EndProgress: {
			Level: number;
			XP: number;
		};
		XPDelta: number;
		XPSources: {
			ID: "time-played" | "match-win" | "first-win-of-the-day";
			Amount: number;
		}[];
		XPMultipliers: unknown[];
	}[];
	/** Date in ISO 8601 format */
	LastTimeGrantedFirstWin: string;
	/** Date in ISO 8601 format */
	NextTimeFirstWinAvailable: string;
};

export type SetPlayerLoadoutBody = {
	Guns: {
		/** UUID */
		ID: string;
		/** UUID */
		CharmInstanceID?: string | undefined;
		/** UUID */
		CharmID?: string | undefined;
		/** UUID */
		CharmLevelID?: string | undefined;
		/** UUID */
		SkinID: string;
		/** UUID */
		SkinLevelID: string;
		/** UUID */
		ChromaID: string;
		Attachments: unknown[];
	}[];
	Sprays: {
		/** UUID */
		EquipSlotID: string;
		/** UUID */
		SprayID: string;
		SprayLevelID: null;
	}[];
	Identity: {
		/** UUID */
		PlayerCardID: string;
		/** UUID */
		PlayerTitleID: string;
		AccountLevel: number;
		/** UUID */
		PreferredLevelBorderID: string;
		HideAccountLevel: boolean;
	};
	Incognito: boolean;
};

export type SetPlayerLoadoutResponse = {
	/** Player UUID */
	Subject: string;
	Version: number;
	Guns: {
		/** UUID */
		ID: string;
		/** UUID */
		CharmInstanceID?: string | undefined;
		/** UUID */
		CharmID?: string | undefined;
		/** UUID */
		CharmLevelID?: string | undefined;
		/** UUID */
		SkinID: string;
		/** UUID */
		SkinLevelID: string;
		/** UUID */
		ChromaID: string;
		Attachments: unknown[];
	}[];
	Sprays: {
		/** UUID */
		EquipSlotID: string;
		/** UUID */
		SprayID: string;
		SprayLevelID: null;
	}[];
	Identity: {
		/** UUID */
		PlayerCardID: string;
		/** UUID */
		PlayerTitleID: string;
		AccountLevel: number;
		/** UUID */
		PreferredLevelBorderID: string;
		HideAccountLevel: boolean;
	};
	Incognito: boolean;
};

export type PlayerMMRResponse = {
	Version: number;
	/** Player UUID */
	Subject: string;
	NewPlayerExperienceFinished: boolean;
	QueueSkills: {
		[x: string]: {
			TotalGamesNeededForRating: number;
			TotalGamesNeededForLeaderboard: number;
			CurrentSeasonGamesNeededForRating: number;
			SeasonalInfoBySeasonID: {
				[x: string]: {
					/** Season ID */
					SeasonID: string;
					NumberOfWins: number;
					NumberOfWinsWithPlacements: number;
					NumberOfGames: number;
					Rank: number;
					CapstoneWins: number;
					LeaderboardRank: number;
					CompetitiveTier: number;
					RankedRating: number;
					WinsByTier: {
						[x: string]: number;
					} | null;
					GamesNeededForRating: number;
					TotalWinsNeededForRank: number;
				};
			};
		};
	};
	LatestCompetitiveUpdate: {
		/** Match ID */
		MatchID: string;
		/** Map ID */
		MapID: string;
		/** Season ID */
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
	/** Player UUID */
	Subject: string;
	Matches: {
		/** Match ID */
		MatchID: string;
		/** Map ID */
		MapID: string;
		/** Season ID */
		SeasonID: string;
		/** Milliseconds since epoch */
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

export type WalletResponse = {
	Balances: {
		[x: string]: number;
	};
};

export type LeaderboardResponse = {
	Deployment: string;
	/** Queue ID */
	QueueID: string;
	/** Season ID */
	SeasonID: string;
	Players: {
		/** Card ID */
		PlayerCardID: string;
		/** Title ID */
		TitleID: string;
		IsBanned: boolean;
		IsAnonymized: boolean;
		/** Player UUID */
		puuid: string;
		gameName: string;
		tagLine: string;
		leaderboardRank: number;
		rankedRating: number;
		numberOfWins: number;
		competitiveTier: number;
	}[];
	totalPlayers: number;
	immortalStartingPage: number;
	immortalStartingIndex: number;
	topTierRRThreshold: number;
	tierDetails: {
		[x: string]: {
			rankedRatingThreshold: number;
			startingPage: number;
			startingIndex: number;
		};
	};
	startIndex: number;
	query: string;
};

export type ConfigResponse = {
	/** Date in ISO 8601 format with sub-second precision */
	LastApplication: string;
	Collapsed: {
		ARES_MOC_ENTITLEMENT: string;
		"CLIENT.ICONS.ENABLED": string;
		CLIENT_LEADERBOARDS_ENABLED: string;
		GAME_ALLOW_CONSOLE: string;
		GAME_ALLOW_DEVELOPER_MENU: string;
		GAME_DISABLED_DEATHCAM: string;
		GAME_DISABLED_SKINS_WEAPONS: string;
		GAME_PERFREPORTING_ENABLED: string;
		GAME_REMOTE_MOVE_INTERP_ENABLED: string;
		GAME_ROAMINGSETTINGS_ENABLED: string;
		GAME_ROAMINGSETTINGS_KEY: string;
		GAME_ROAMINGSETTINGS_STORAGEURL: string;
		MAP_PRELOADING_ENABLED: string;
		NAMECHECK_PLATFORM_REGION: string;
		NAMECHECK_PLATFORM_URL: string;
		ROSTER_REALM: string;
		SECURITY_WATERMARK_ENABLED: string;
		SECURITY_WATERMARK_MAX_OPACITY: string;
		SECURITY_WATERMARK_MIN_OPACITY: string;
		SECURITY_WATERMARK_TILING_FACTOR: string;
		SERVICEURL_ACCOUNT_XP: string;
		SERVICEURL_AGGSTATS: string;
		SERVICEURL_AVS: string;
		SERVICEURL_CONTENT: string;
		SERVICEURL_CONTRACTS: string;
		SERVICEURL_CONTRACT_DEFINITIONS: string;
		SERVICEURL_COREGAME: string;
		SERVICEURL_DAILY_TICKET: string;
		SERVICEURL_FAVORITES: string;
		SERVICEURL_GALBS_QUERY: string;
		SERVICEURL_LATENCY: string;
		SERVICEURL_LOGINQUEUE: string;
		SERVICEURL_MASS_REWARDS: string;
		SERVICEURL_MATCHDETAILS: string;
		SERVICEURL_MATCHHISTORY: string;
		SERVICEURL_MATCHMAKING: string;
		SERVICEURL_MMR: string;
		SERVICEURL_NAME: string;
		SERVICEURL_PARTY: string;
		SERVICEURL_PATCHNOTES: string;
		SERVICEURL_PERSONALIZATION: string;
		SERVICEURL_PLAYERFEEDBACK: string;
		SERVICEURL_PREGAME: string;
		SERVICEURL_PREMIER: string;
		SERVICEURL_PROGRESSION: string;
		SERVICEURL_PURCHASEMERCHANT: string;
		SERVICEURL_REPLAY_CATALOG: string;
		SERVICEURL_RESTRICTIONS: string;
		SERVICEURL_SESSION: string;
		SERVICEURL_STORE: string;
		SERVICEURL_TOURNAMENTS: string;
		SERVICE_TICKER_MESSAGE: string;
		"SERVICE_TICKER_MESSAGE.de-DE": string;
		"SERVICE_TICKER_MESSAGE.es-MX": string;
		"SERVICE_TICKER_MESSAGE.fr-FR": string;
		"SERVICE_TICKER_MESSAGE.it-IT": string;
		"SERVICE_TICKER_MESSAGE.pl-PL": string;
		"SERVICE_TICKER_MESSAGE.pt-BR": string;
		"SERVICE_TICKER_MESSAGE.ru-RU": string;
		"SERVICE_TICKER_MESSAGE.tr-TR": string;
		SERVICE_TICKER_SEVERITY: string;
		STORESCREEN_OFFERREFRESH_MAXDELAY_MILLISECONDS: string;
		"avs.enabled": string;
		"cap.location": string;
		"characterselect.debugwidgets.hide": string;
		"chat.mutedwords.enabled": string;
		"chat.v3.enabled": string;
		"collection.characters.enabled": string;
		competitiveSeasonOffsetEndTime: string;
		"config.client.telemetry.samplerate": string;
		"content.filter.enabled": string;
		"content.maps.disabled": string;
		"eog.wip": string;
		"friends.enabled": string;
		"game.umgchat.enabled": string;
		"homescreen.featuredQueues": string;
		"homescreen.patchnotes.baseURL": string;
		"homescreen.promo.enabled": string;
		"homescreen.promo.key": string;
		"homescreen.webtile.baseURL": string;
		"loginqueue.region": string;
		"mainmenubar.collections.enabled": string;
		"mainmenubar.debug.enabled": string;
		"mainmenubar.profile.enabled": string;
		"mainmenubar.progression.enabled": string;
		"mainmenubar.shootingrange.enabled": string;
		"mainmenubar.store.enabled": string;
		"match.details.delay": string;
		"notifications.enabled": string;
		"parties.auto.balance.enabled": string;
		"party.observers.enabled": string;
		"partyinvites.enabled": string;
		"patchavailability.enabled": string;
		"personalization.equipAnyLevel.enabled": string;
		"personalization.useWidePlayerIdentityV2": string;
		"ping.update.interval": string;
		"ping.useGamePodsFromParties": string;
		"platformFaulted.level": string;
		"playerfeedbacktool.accessurl": string;
		"playerfeedbacktool.locale": string;
		"playerfeedbacktool.shard": string;
		"playerfeedbacktool.show": string;
		"playerfeedbacktool.survey_request_rate_float": string;
		"playscreen.partywidget.enabled": string;
		"playscreen.partywidget.matchmaking.maxsize": string;
		"playscreen.premier.enabled": string;
		"premier.conferences.fetch.enabled": string;
		"premier.leaderboardTab.enabled": string;
		"premier.matchHistoryTab.enabled": string;
		"premier.playscreenflow.enabled": string;
		"premier.rosterEligibilityCheck.enabled": string;
		"premier.seasons.activeseason.enabled": string;
		"premier.seasons.fetch.enabled": string;
		"queue.status.enabled": string;
		"rchat.ingame.enabled": string;
		"reporterfeedback.fetch.enabled": string;
		"reporterfeedback.notifications.enabled": string;
		"restrictions.v2.fetch.enabled": string;
		"restrictions.v2.warnings.enabled": string;
		"riotwarning.fetch.enabled": string;
		"riotwarning.notifications.enabled": string;
		"rnet.useAuthenticatedVoice": string;
		"russia.voice.enabled": string;
		/** Comma separated list of PUUIDs */
		"settings.livediagnostics.allowedplayers": string;
		"shootingtest.enabled": string;
		"skillrating.enabled": string;
		"skillrating.inGame.enabled": string;
		"skillrating.preGame.enabled": string;
		"social.panel.v6.enabled": string;
		"socialviewcontroller.enabled": string;
		"socialviewcontroller.v2.enabled": string;
		"store.isXgpDisabled": string;
		"store.use_currency_inventory_models": string;
		"store.use_platform_bundle_discounted_prices": string;
		"telemetry.rtp.eventendpoint": string;
		"telemetry.rtp.rfc190scope": string;
		"temp.voice.allowmuting": string;
		"tournaments.enabled": string;
		"tournaments.pregame.enabled": string;
		"vanguard.accessurl": string;
		"vanguard.netrequired": string;
		"voice.clutchmute.enabled": string;
		"voice.clutchmute.prompt.enabled": string;
		"voice.provider": string;
		"whisper.enabled": string;
	};
};

export interface RiotConfigResponse {
	"chat.affinities": {
		[key: string]: string;
	};
	"chat.affinity_domains": {
		[key: string]: string;
	};
}

export type ContractsResponse = {
	Version: number;
	/** Player UUID */
	Subject: string;
	Contracts: {
		/** UUID */
		ContractDefinitionID: string;
		ContractProgression: {
			TotalProgressionEarned: number;
			TotalProgressionEarnedVersion: number;
			HighestRewardedLevel: {
				[x: string]: {
					Amount: number;
					Version: number;
				};
			};
		};
		ProgressionLevelReached: number;
		ProgressionTowardsNextLevel: number;
	}[];
	ProcessedMatches: {
		/** Match ID */
		ID: string;
		/** Milliseconds since epoch */
		StartTime: number;
		XPGrants: {
			GamePlayed: number;
			GameWon: number;
			RoundPlayed: number;
			RoundWon: number;
			Missions: {};
			Modifier: {
				Value: number;
				BaseMultiplierValue: number;
				Modifiers: {
					Value: number;
					Name: "RESTRICTIONS_XP" | "PREMIUM_CONTRACT_XP";
					BaseOnly: boolean;
				}[];
			};
			NumAFKRounds: number;
		} | null;
		RewardGrants: {} | null;
		MissionDeltas: {
			[x: string]: {
				/** UUID */
				ID: string;
				Objectives: {
					[x: string]: number;
				};
				ObjectiveDeltas: {
					[x: string]: {
						/** UUID */
						ID: string;
						ProgressBefore: number;
						ProgressAfter: number;
					};
				};
			};
		} | null;
		ContractDeltas: {
			[x: string]: {
				/** UUID */
				ID: string;
				TotalXPBefore: number;
				TotalXPAfter: number;
			};
		} | null;
		CouldProgressMissions: boolean;
	}[];
	/** UUID */
	ActiveSpecialContract: string;
	Missions: {
		/** UUID */
		ID: string;
		Objectives: {
			[x: string]: number;
		};
		Complete: boolean;
		/** Date in ISO 8601 format */
		ExpirationTime: string;
	}[];
	MissionMetadata: {
		NPECompleted: boolean;
		/** Date in ISO 8601 format */
		WeeklyCheckpoint: string;
		/** Date in ISO 8601 format */
		WeeklyRefillTime: string;
	};
};

export type StorefrontResponse = {
	FeaturedBundle: {
		Bundle: {
			/** UUID */
			ID: string;
			/** UUID */
			DataAssetID: string;
			/** Currency ID */
			CurrencyID: string;
			Items: {
				Item: {
					/** Item Type ID */
					ItemTypeID: string;
					/** Item ID */
					ItemID: string;
					Amount: number;
				};
				BasePrice: number;
				/** Currency ID */
				CurrencyID: string;
				DiscountPercent: number;
				DiscountedPrice: number;
				IsPromoItem: boolean;
			}[];
			ItemOffers:
				| {
						/** UUID */
						BundleItemOfferID: string;
						Offer: {
							OfferID: string;
							IsDirectPurchase: boolean;
							/** Date in ISO 8601 format */
							StartDate: string;
							Cost: {
								[x: string]: number;
							};
							Rewards: {
								/** Item Type ID */
								ItemTypeID: string;
								/** Item ID */
								ItemID: string;
								Quantity: number;
							}[];
						};
						DiscountPercent: number;
						DiscountedCost: {
							[x: string]: number;
						};
				  }[]
				| null;
			TotalBaseCost: {
				[x: string]: number;
			} | null;
			TotalDiscountedCost: {
				[x: string]: number;
			} | null;
			TotalDiscountPercent: number;
			DurationRemainingInSeconds: number;
			WholesaleOnly: boolean;
		};
		Bundles: {
			/** UUID */
			ID: string;
			/** UUID */
			DataAssetID: string;
			/** Currency ID */
			CurrencyID: string;
			Items: {
				Item: {
					/** Item Type ID */
					ItemTypeID: string;
					/** Item ID */
					ItemID: string;
					Amount: number;
				};
				BasePrice: number;
				/** Currency ID */
				CurrencyID: string;
				DiscountPercent: number;
				DiscountedPrice: number;
				IsPromoItem: boolean;
			}[];
			ItemOffers:
				| {
						/** UUID */
						BundleItemOfferID: string;
						Offer: {
							OfferID: string;
							IsDirectPurchase: boolean;
							/** Date in ISO 8601 format */
							StartDate: string;
							Cost: {
								[x: string]: number;
							};
							Rewards: {
								/** Item Type ID */
								ItemTypeID: string;
								/** Item ID */
								ItemID: string;
								Quantity: number;
							}[];
						};
						DiscountPercent: number;
						DiscountedCost: {
							[x: string]: number;
						};
				  }[]
				| null;
			TotalBaseCost: {
				[x: string]: number;
			} | null;
			TotalDiscountedCost: {
				[x: string]: number;
			} | null;
			TotalDiscountPercent: number;
			DurationRemainingInSeconds: number;
			WholesaleOnly: boolean;
		}[];
		BundleRemainingDurationInSeconds: number;
	};
	SkinsPanelLayout: {
		SingleItemOffers: string[];
		SingleItemStoreOffers: {
			OfferID: string;
			IsDirectPurchase: boolean;
			/** Date in ISO 8601 format */
			StartDate: string;
			Cost: {
				[x: string]: number;
			};
			Rewards: {
				/** Item Type ID */
				ItemTypeID: string;
				/** Item ID */
				ItemID: string;
				Quantity: number;
			}[];
		}[];
		SingleItemOffersRemainingDurationInSeconds: number;
	};
	UpgradeCurrencyStore: {
		UpgradeCurrencyOffers: {
			/** UUID */
			OfferID: string;
			/** Item ID */
			StorefrontItemID: string;
			Offer: {
				OfferID: string;
				IsDirectPurchase: boolean;
				/** Date in ISO 8601 format */
				StartDate: string;
				Cost: {
					[x: string]: number;
				};
				Rewards: {
					/** Item Type ID */
					ItemTypeID: string;
					/** Item ID */
					ItemID: string;
					Quantity: number;
				}[];
			};
			DiscountedPercent: number;
		}[];
	};
	AccessoryStore: {
		AccessoryStoreOffers: {
			Offer: {
				OfferID: string;
				IsDirectPurchase: boolean;
				/** Date in ISO 8601 format */
				StartDate: string;
				Cost: {
					[x: string]: number;
				};
				Rewards: {
					/** Item Type ID */
					ItemTypeID: string;
					/** Item ID */
					ItemID: string;
					Quantity: number;
				}[];
			};
			/** UUID */
			ContractID: string;
		}[];
		AccessoryStoreRemainingDurationInSeconds: number;
		/** UUID */
		StorefrontID: string;
	};
	/** Night market */
	BonusStore?:
		| {
				BonusStoreOffers: {
					/** UUID */
					BonusOfferID: string;
					Offer: {
						OfferID: string;
						IsDirectPurchase: boolean;
						/** Date in ISO 8601 format */
						StartDate: string;
						Cost: {
							[x: string]: number;
						};
						Rewards: {
							/** Item Type ID */
							ItemTypeID: string;
							/** Item ID */
							ItemID: string;
							Quantity: number;
						}[];
					};
					DiscountPercent: number;
					DiscountCosts: {
						[x: string]: number;
					};
					IsSeen: boolean;
				}[];
				BonusStoreRemainingDurationInSeconds: number;
		  }
		| undefined;
};
