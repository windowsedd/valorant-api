export type ContractsResponse = {
	Version: number;
	Subject: string;
	Contracts: {
		ContractDefinitionID: string;
		ContractProgression: {
			TotalProgressionEarned: number;
			TotalProgressionEarnedVersion: number;
			HighestRewardedLevel: Record<string, {
				Amount: number;
				Version: number;
			}>;
		};
		ProgressionLevelReached: number;
		ProgressionTowardsNextLevel: number;
	}[];
	ProcessedMatches: {
		ID: string;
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
		MissionDeltas: Record<string, {
			ID: string;
			Objectives: Record<string, number>;
			ObjectiveDeltas: Record<string, {
				ID: string;
				ProgressBefore: number;
				ProgressAfter: number;
			}>;
		}> | null;
		ContractDeltas: Record<string, {
			ID: string;
			TotalXPBefore: number;
			TotalXPAfter: number;
		}> | null;
		CouldProgressMissions: boolean;
	}[];
	ActiveSpecialContract: string;
	Missions: {
		ID: string;
		Objectives: Record<string, number>;
		Complete: boolean;
		ExpirationTime: string;
	}[];
	MissionMetadata: {
		NPECompleted: boolean;
		WeeklyCheckpoint: string;
		WeeklyRefillTime: string;
	};
};
