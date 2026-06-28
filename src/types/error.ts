export interface ValorantAPIErrorResponse {
	status: number;
	errors: {
		message: string;
		code: number;
		details: string;
	}[];
}