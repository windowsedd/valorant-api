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
