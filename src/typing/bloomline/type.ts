// ─── Bloomline (agent progression) ────────────────────────────────────────────

export type BloomlineFlourish = {
	FlourishID?: string;
	ShortLevel?: number;
	PreviousShortLevel?: number;
	LongLevel?: number;
	Points?: number;
	PointsVersion?: number;
};

export type BloomlineNumberModule = {
	/** Module slot the number is shown in */
	ModuleID?: string;
	/** Stat ID — all zeros for an empty slot */
	NumberID: string;
	Value: number;
};

export type BloomlineTrackProgress = {
	TrackID: string;
	TrackLevel?: number;
};

export type BloomlineBonsai = {
	/** Same as the agent UUID */
	BonsaiID: string;
	HypeID?: string;
	BackgroundID?: string;
	ClipID?: string;
	BorderID?: string;
	/** Empty for agents without progress */
	Flourish: BloomlineFlourish;
	/** Agent stats — only returned when fetching a single bonsai */
	NumberModules?: BloomlineNumberModule[];
	TrackProgressList?: BloomlineTrackProgress[];
};

export type BloomlinePlayerResponse = {
	/** Player UUID */
	Subject: string;
	/** One entry per agent */
	Bonsais: BloomlineBonsai[];
	LongGroupVersion?: number;
};

export type BloomlineModuleUpdate = {
	/** Module slot ID */
	iD: string;
	type: string;
	/** Stat ID for the slot */
	item: string;
};

/**
 * IDs are uppercase 32-char hex without dashes (`api.bloomline.updateBonsai` converts UUIDs for you).
 * An all-zero ID (`00000000000000000000000000000000`) clears a slot.
 */
export type UpdateBloomlineBonsaiBody = {
	bonsaiId: string;
	hypeId: string;
	backgroundId: string;
	clipId: string;
	borderId: string;
	moduleUpdates: BloomlineModuleUpdate[];
};

export type BloomlineValidQueuesResponse = {
	/** Queues that progress Bloomline */
	ProcessedQueues: string[];
	/** Queues that track a performance score */
	PerformanceScoreQueues: string[];
};
