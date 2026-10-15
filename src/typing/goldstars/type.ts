// ─── Goldstars ────────────────────────────────────────────────────────────────
// Response keys are obfuscated by Riot (`tempX`) and may change between client builds.

export type Goldstar = {
	/** Goldstar UUID */
	id: string;
	/** Internal name, e.g. `TopFrag`, `MVP`, `Kills` */
	tempT: string;
};

export type GoldstarsResponse = Goldstar[];

// ─── Player Goldstars ─────────────────────────────────────────────────────────

export type PlayerGoldstarActStat = {
	/** Goldstar UUID */
	id: string;
	/** Times earned in this act */
	tempC: number;
	/** Best value in this act */
	tempB: number;
};

export type PlayerGoldstarActSummary = {
	/** Act ID (the all-zero ID is the all-time summary) */
	tempS: string;
	/** Keyed by goldstar UUID */
	tempA: Record<string, PlayerGoldstarActStat>;
};

export type PlayerGoldstarMatchStat = {
	/** Goldstar UUID */
	id: string;
	/** Value in that match (float32 — round for display) */
	tempV: number;
	/** Whether this value is an act record */
	tempB: boolean;
};

export type PlayerGoldstarMatch = {
	/** Always empty — link to match history via `tempG` */
	id: string;
	/** Match start time, epoch milliseconds */
	tempG: number;
	/** Keyed by player UUID */
	tempP: Record<string, { tempA: Record<string, PlayerGoldstarMatchStat> }>;
};

export type PlayerGoldstarsResponse = {
	puuid: string;
	/** Response format version (31: some values per-round, 32: match totals) */
	version: number;
	/** Keyed by act ID */
	tempS: Record<string, PlayerGoldstarActSummary>;
	/** Recent matches */
	tempM: PlayerGoldstarMatch[];
};
