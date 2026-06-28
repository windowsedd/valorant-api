import type { PlayerIdentity, SeasonalBadgeInfo, SpraySelection, AESSelection, LoadoutItem } from "../shared/type";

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
