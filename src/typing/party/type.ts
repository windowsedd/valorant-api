export type PartyPlayerResponse = {
	Subject: string;
	Version: number;
	CurrentPartyID: string;
	Invites: null;
	Requests: {
		ID: string;
		PartyID: string;
		RequestedBySubject: string;
		Subjects: string[];
		CreatedAt: string;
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
	ID: string;
	MUCName: string;
	VoiceRoomID: string;
	Version: number;
	ClientVersion: string;
	Members: {
		Subject: string;
		CompetitiveTier: number;
		PlayerIdentity: {
			Subject: string;
			PlayerCardID: string;
			PlayerTitleID: string;
			AccountLevel: number;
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
			Map: string;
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
			teamOne: { Subject: string }[] | null;
			teamTwo: { Subject: string }[] | null;
			teamSpectate: { Subject: string }[] | null;
			teamOneCoaches: { Subject: string }[] | null;
			teamTwoCoaches: { Subject: string }[] | null;
		};
		MaxPartySize: number;
		AutobalanceEnabled: boolean;
		AutobalanceMinPlayers: number;
		HasRecoveryData: boolean;
	};
	MatchmakingData: {
		QueueID: string;
		PreferredGamePods: string[];
		SkillDisparityRRPenalty: number;
	};
	Invites: null;
	Requests: unknown[];
	QueueEntryTime: string;
	ErrorNotification: {
		ErrorType: string;
		ErroredPlayers: { Subject: string }[] | null;
	};
	RestrictedSeconds: number;
	EligibleQueues: string[];
	QueueIneligibilities: string[];
	CheatData: {
		GamePodOverride: string;
		ForcePostGameProcessing: boolean;
	};
	XPBonuses: unknown[];
	InviteCode: string;
};

export type PartyTokenResponse = {
	Token: string;
	Room: string;
};

export type SoloExperienceGameType = "BotTrainingMatch" | "ShootingRange" | "NewPlayerExperience" | "WatchReplay" | "ReplayNewPlayerExperience";

export type StartSoloExperienceBody = {
	gameType: SoloExperienceGameType;
	/** Empty for most game types, e.g. `Aimbots_spawn` for `ShootingRange` */
	module: string;
};

/** `TeamOne` = attackers, `TeamTwo` = defenders */
export type CustomGameTeam = "TeamOne" | "TeamTwo" | "TeamSpectate" | "TeamOneCoaches" | "TeamTwoCoaches";
