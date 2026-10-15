// ─── Activity Lookup ──────────────────────────────────────────────────────────

export type ActivityLookupBody = {
	product: "valorant";
	/** Party ID to look up the activity for */
	party: string;
};

export type ActivityLookupResponse = {
	activityId: string;
};

// ─── Shared Join Link ─────────────────────────────────────────────────────────

export type SharedJoinLinkResponse = {
	/** e.g. `0000-0000-0000` */
	joinCode: string;
	/** e.g. `https://gg.riotgames.com/VAL?joinCode=0000-0000-0000` */
	smartUrl: string;
	/** ISO 8601 */
	expiresAt: string;
	isActive: boolean;
};
