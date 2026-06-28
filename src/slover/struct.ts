export abstract class CaptchaSolver {
    /** Solve the hCaptcha challenge and return the response token. */
    abstract token(rqdata: string, siteKey: string): Promise<string>;
}
