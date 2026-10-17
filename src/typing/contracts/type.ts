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

// ─── Contract Match ───────────────────────────────────────────────────────────

export type ContractMatchResponse = {
	/** Match UUID */
	ID: string;
	/** When the contracts service processed the match */
	CreatedAt: string;
	/** Epoch milliseconds */
	StartTime: number;
	XPGrants: {
		GamePlayed: number;
		GameWon: number;
		RoundPlayed: number;
		RoundWon: number;
		Missions: Record<string, number> | null;
		Modifier: {
			Value: number;
			BaseMultiplierValue: number;
			Modifiers: {
				Value: number;
				/** e.g. `RESTRICTIONS_XP`, `PREMIUM_CONTRACT_XP`, `SOCIAL_XP` */
				Name: string;
				BaseOnly: boolean;
			}[];
		};
		NumAFKRounds: number;
	} | null;
	/** Kingdom Credits */
	DoughGrants: {
		GamePlayed: number;
		RoundPlayed: number;
		RoundWon: number;
	} | null;
	/** Keyed by contract ID */
	RewardGrants: Record<string, {
		EntitlementRewards: { ItemTypeID: string; ItemID: string; Amount: number }[] | null;
		ItemRewards: unknown[] | null;
		WalletRewards: { CurrencyID: string; Amount: number }[] | null;
		CounterRewards: unknown[] | null;
		ProgressionRewards: unknown[] | null;
	}> | null;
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
	MatchSummary: { RoundsTotal: number; RoundsWon: number };
	/** Deterministic UUIDv5, purpose unknown */
	XID: string;
};

// ─── Item Upgrades ────────────────────────────────────────────────────────────

export type ItemUpgradeReward = { Amount: number; ItemTypeID: string; ItemID: string };

export type ItemUpgradesResponse = {
	Definitions: {
		ID: string;
		Item: { ItemTypeID: string; ItemID: string };
		RequiredEntitlement: { ItemTypeID: string; ItemID: string };
		ProgressionSchedule: {
			Name: string;
			ProgressionCurrencyID: string;
			ProgressionDeltaPerLevel: number[] | null;
		};
		RewardSchedule: {
			ID: string;
			Name: string;
			Prerequisites: null;
			RewardsPerLevel: {
				EntitlementRewards: ItemUpgradeReward[];
				WalletRewards: null;
				CounterRewards: null;
			}[] | null;
		};
		Sidegrades: {
			SidegradeID: string;
			Options: {
				OptionID: string;
				Cost: { WalletCosts: { CurrencyID: string; AmountToDeduct: number }[] };
				Rewards: ItemUpgradeReward[];
			}[];
			Prerequisites: {
				RequiredEntitlements: { ItemTypeID: string; ItemID: string }[];
			};
		}[] | null;
	}[];
};
