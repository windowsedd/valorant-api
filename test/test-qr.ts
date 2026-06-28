import qrcode from "qrcode";
import { readFileSync, writeFileSync } from "fs";
import { API, QRAuth, utils } from "../src/index";

const DATA_PATH = `${process.cwd()}/login_data.json`;
const COUNTRY   = "HK";

// Cookies worth persisting — skip short-lived Cloudflare tokens
const KEEP_COOKIES = ["ssid", "clid", "sub", "csid", "tdid"];

const api = new API();

function loadCookies(): string | null {
    try {
        const data = JSON.parse(readFileSync(DATA_PATH, "utf-8"));
        const saved: Record<string, string> | undefined = data.cookies;
        if (!saved || !saved["ssid"]) return null;
        return Object.entries(saved).map(([k, v]) => `${k}=${v}`).join("; ");
    } catch {
        return null;
    }
}

function saveCookies(setCookieHeaders: string[]): void {
    const parsed  = utils.parseSetCookie(setCookieHeaders);
    const cookies = Object.fromEntries(
        KEEP_COOKIES.filter(k => parsed[k]).map(k => [k, parsed[k]!])
    );
    let data: Record<string, unknown> = {};
    try { data = JSON.parse(readFileSync(DATA_PATH, "utf-8")); } catch {}
    writeFileSync(DATA_PATH, JSON.stringify({ ...data, cookies }, null, 2));
}

const saved = loadCookies();
let authed = false;

if (saved) {
    console.log("Trying saved cookies...");
    try {
        await api.auth.cookieReauth(saved);
        authed = true;
        console.log("Cookie reauth successful.");
    } catch {
        console.log("Saved cookies expired — falling back to QR login.");
    }
}

if (!authed) {
    console.log("Creating QR session...");
    const qr = new QRAuth();
    const { loginUrl, sessionCookies, sdkSid } = await qr.create(COUNTRY);

    console.log("\nScan this QR code with the Riot Mobile app:\n");
    console.log(await qrcode.toString(loginUrl, { type: "terminal", small: true }));
    console.log("URL:", loginUrl, "\n");
    console.log("Waiting for scan...");

    let result = null;
    while (!result) {
        await new Promise<void>(r => setTimeout(r, 2000));
        result = await qr.poll(sdkSid, sessionCookies, COUNTRY);
    }

    const rawCookies = await qr.exchange(result.success.login_token);
    saveCookies(rawCookies);

    const cookieStr = loadCookies()!;
    await api.auth.cookieReauth(cookieStr);
}

console.log("\nLogin successful!");
console.log("PUUID     :", api.data.puuid);
console.log("Game name :", api.data.userinfo?.acct.game_name + "#" + api.data.userinfo?.acct.tag_line);
console.log("Region    :", api.region);
