import { CaptchaSolver } from "./struct";
import { HCaptchaTimeoutException } from "./exceptions";

const POLL_INTERVAL = 3000;
const REQUEST_TIMEOUT = 15_000;

/** fetch + JSON parse with a network timeout and an HTTP status check. */
async function fetchJson<T>(url: string, init?: RequestInit): Promise<T> {
    const res = await fetch(url, { ...init, signal: AbortSignal.timeout(REQUEST_TIMEOUT) });
    if (!res.ok) throw new Error(`Request to ${new URL(url).host} failed: HTTP ${res.status}`);
    return (await res.json()) as T;
}

// ── 2Captcha ──────────────────────────────────────────────────────────────────
// https://2captcha.com — real human workers solve the captcha on their website

export class TwoCaptchaSolver extends CaptchaSolver {
    constructor(private apiKey: string, private pageUrl = "https://authenticate.riotgames.com") {
        super();
    }

    override async token(rqdata: string, siteKey: string): Promise<string> {
        const submitted = await fetchJson<{ status: number; request: string }>("https://2captcha.com/in.php", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({
                key:     this.apiKey,
                method:  "hcaptcha",
                sitekey: siteKey,
                pageurl: this.pageUrl,
                data:    rqdata,
                json:    1,
            }),
        });
        if (submitted.status !== 1) throw new Error(`2captcha submit failed: ${submitted.request}`);

        const taskId = submitted.request;

        for (let i = 0; i < 60; i++) {
            await sleep(POLL_INTERVAL);

            const polled = await fetchJson<{ status: number; request: string }>(
                `https://2captcha.com/res.php?key=${this.apiKey}&action=get&id=${taskId}&json=1`,
            );

            if (polled.status === 1) return polled.request;
            if (polled.request !== "CAPCHA_NOT_READY") throw new Error(`2captcha error: ${polled.request}`);
        }

        throw new HCaptchaTimeoutException("2captcha did not return a result in time");
    }
}

// ── CapSolver ─────────────────────────────────────────────────────────────────
// https://capsolver.com — human + AI hybrid workers

export class CapSolverSolver extends CaptchaSolver {
    constructor(private apiKey: string, private pageUrl = "https://authenticate.riotgames.com") {
        super();
    }

    override async token(rqdata: string, siteKey: string): Promise<string> {
        const created = await fetchJson<{ errorId: number; errorDescription?: string; taskId?: string }>(
            "https://api.capsolver.com/createTask",
            {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({
                    clientKey: this.apiKey,
                    task: {
                        type:               "HCaptchaTaskProxyLess",
                        websiteURL:         this.pageUrl,
                        websiteKey:         siteKey,
                        enterprisePayload:  { rqdata },
                    },
                }),
            },
        );
        if (created.errorId !== 0 || !created.taskId) {
            throw new Error(`CapSolver createTask failed: ${created.errorDescription}`);
        }

        const taskId = created.taskId;

        for (let i = 0; i < 60; i++) {
            await sleep(POLL_INTERVAL);

            const result = await fetchJson<{
                errorId: number;
                errorDescription?: string;
                status: "idle" | "processing" | "ready" | "failed";
                solution?: { gRecaptchaResponse: string };
            }>("https://api.capsolver.com/getTaskResult", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ clientKey: this.apiKey, taskId }),
            });

            if (result.errorId !== 0) throw new Error(`CapSolver error: ${result.errorDescription}`);
            if (result.status === "ready") {
                const token = result.solution?.gRecaptchaResponse;
                if (!token) throw new Error("CapSolver returned no token");
                return token;
            }
            if (result.status === "failed") throw new Error("CapSolver task failed");
        }

        throw new HCaptchaTimeoutException("CapSolver did not return a result in time");
    }
}

function sleep(ms: number) {
    return new Promise<void>((r) => setTimeout(r, ms));
}
