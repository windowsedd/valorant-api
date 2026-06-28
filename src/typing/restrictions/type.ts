// ─── Penalties ────────────────────────────────────────────────────────────────

export type PenaltyWarningEffect = {
	WarningType: string;
	WarningTier: number;
	ParentCentralRecordID: string;
};

export type Penalty = {
	ID: string;
	IssuingGameStartUnixMillis: number;
	IssuingMatchID: string;
	Expiry: string;
	GamesRemaining: number;
	ApplyToAllPlatforms: boolean;
	ApplyToPlatforms: string[];
	ApplyToPlatformGroups: string[];
	InfractionID: string;
	Origin: string;
	ForgivenessIneligible: boolean;
	IsAutomatedDetection: boolean;
	WarningEffect: PenaltyWarningEffect | null;
};

export type PenaltyInfraction = {
	ID: string;
	Name: string;
	RatingName: string;
};

export type PenaltiesResponse = {
	Subject: string;
	Penalties: Penalty[];
	Infractions: PenaltyInfraction[];
	Version: number;
};

// ─── Player Interventions ─────────────────────────────────────────────────────

export type ActiveIntervention = {
	InterventionName: string;
	Expiry: string;
	IssuingTime: string;
	OriginInfraction: string;
};

export type AppliedInfractionEntry = {
	InfractionName: string;
	Severity: string;
	AppliedInterventions: ActiveIntervention[];
};

export type InterventionCategory = {
	BehaviorCategory: string;
	BehaviorRatingName: string;
	LastRatingReduction: string;
	ActiveInterventions: ActiveIntervention[];
	NextInterventionNames: string[];
	AppliedInfractions: Record<string, AppliedInfractionEntry>;
};

export type PlayerInterventionsResponse = {
	Subject: string;
	InterventionsByCategory: InterventionCategory[];
};

// ─── Player Report Token ──────────────────────────────────────────────────────

export type PlayerReportTokenResponse = {
	Token: string;
};

// ─── Player Avoid List ────────────────────────────────────────────────────────

export type PlayerAvoidListResponse = {
	Subject: string;
	AvoidList: unknown[];
};
