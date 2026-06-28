export interface ClientPlatformInfo {
	platformType: string;
	platformOS: string;
	platformOSVersion: string;
	platformChipset: string;
	platformDevice: string;
}

export interface getSessionResponse {
	subject: string;
	cxnState: string;
	cxnCloseReason: string;
	clientID: string;
	clientVersion: string;
	loopState: string;
	loopStateMetadata: string;
	version: number;
	lastHeartbeatTime: Date;
	expiredTime: Date;
	heartbeatIntervalMillis: number;
	playtimeNotification: string;
	playtimeMinutes: number;
	isRestricted: boolean;
	userinfoValidTime: Date;
	restrictionType: string;
	clientPlatformInfo: ClientPlatformInfo;
	connectionTime: Date;
	shouldForceInvalidate: boolean;
}
