// ─── Mailbox ──────────────────────────────────────────────────────────────────

export type MailState = "NEW" | "READ" | "ACKNOWLEDGED" | (string & {});

export type Mail = {
	mailId: string;
	/** Recipient player */
	puuid: string;
	/** JSON-encoded content; keys vary by mail type (e.g. `category`, `offenderRiotId`) */
	message: string;
	product: string;
	region: string | null;
	/** e.g. `["ga-reporter-feedback-notification"]` */
	tags: string[];
	/** e.g. `ACK_REQUIRED` */
	mailType: string;
	state: MailState;
	/** Epoch milliseconds */
	createdAt: number;
};

export type MailboxResponse = Mail[];

export type MailboxQuery = {
	/** Max mails to return */
	count?: number;
	/** Index of the first mail, for pagination */
	startIndex?: number;
	/** Only include mails in these states */
	includedStates?: MailState[];
};
