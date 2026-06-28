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
