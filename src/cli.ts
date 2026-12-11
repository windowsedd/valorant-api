#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { cp, mkdir, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import qrcode from "qrcode";
import { API } from "./core/api";
import { QRAuth } from "./core/qr-auth";
import { parseSetCookie } from "./utils";

const CRED_FILE = process.env.VALORANT_API_CREDENTIALS ?? join(homedir(), ".valorant-api", "credentials.json");

const HELP = `Usage: valorant-api <command> [options]

Commands:
  login                         Log in by scanning a QR code with the Riot Mobile app
  login --cookie <ssid>         Log in with an existing Riot ssid cookie (cookie reauth)
  login start [--qr-png <file>] Start a QR login and exit: prints the link (for agents/bots)
  login wait [--timeout <sec>]  Finish a started login once approved (exit 2 = not yet)
  logout                        Delete saved credentials
  whoami                        Show the saved account (refreshes tokens if expired)
  list [namespace]              List callable endpoints and their parameters
  skill install [--dir <path>]  Install the AI-agent skill (Muse.ai, Claude Code, Codex)
  <namespace> <method> [args]   Call api.<namespace>.<method>(...args) and print JSON
  <method> [args]               Call a root method, e.g. getContent

Arguments are parsed as JSON when possible (numbers, true/false, ["a","b"], {...}),
otherwise passed as strings. Use "me" for your own PUUID.

Examples:
  valorant-api player getMMR me
  valorant-api matches getHistory me 0 5 competitive
  valorant-api player getNames '["<puuid>"]'
  valorant-api store getStorefront me

Login options:
  --country <CC>   Country code sent to Riot (default: $COUNTRY_CODE or US)
  --no-qr          Print only the login link (open it on your phone)
  --cookie <value> Skip QR and reauth with a cookie: the ssid value, "ssid=...", or a
                   full cookie header. Use "-" to read it from stdin (keeps it out of
                   shell history). $VALORANT_COOKIE works too.
  --json           Print credentials as JSON

Credentials are stored in ${CRED_FILE}
(override with $VALORANT_API_CREDENTIALS). Keep this file private.`;

interface Creds {
	riotId: string | null;
	puuid: string;
	region: string;
	ssid: string;
	accessToken: string;
	entitlementsToken: string;
}

function flag(args: string[], name: string): string | undefined {
	const i = args.indexOf(name);
	return i === -1 ? undefined : args[i + 1];
}

async function saveFromApi(api: API, ssid: string): Promise<Creds> {
	const acct = api.data.userinfo?.acct;
	const creds: Creds = {
		riotId: acct ? `${acct.game_name}#${acct.tag_line}` : null,
		puuid: api.data.puuid!,
		region: api.region!,
		ssid,
		accessToken: api.data.access_token!,
		entitlementsToken: api.data.entitlements_token!,
	};
	await mkdir(dirname(CRED_FILE), { recursive: true });
	await writeFile(CRED_FILE, JSON.stringify(creds, null, 2), { mode: 0o600 });
	return creds;
}

/** Accepts a bare ssid value, `ssid=...`, or a full `a=b; ssid=...` cookie header. */
function extractSsid(raw: string): string | undefined {
	const value = raw.trim();
	if (!value.includes("=")) return value || undefined;
	return value.match(/(?:^|;\s*)ssid=([^;]+)/)?.[1];
}

async function readStdin(): Promise<string> {
	let data = "";
	for await (const chunk of process.stdin) data += chunk;
	return data;
}

async function finishLogin(ssid: string | undefined, viaCookie: boolean, args: string[]) {
	if (!ssid) throw new Error("No ssid cookie found. Pass the ssid value, `ssid=...`, or a cookie header containing ssid.");
	const api = new API();
	try {
		await api.auth.cookieReauth(`ssid=${ssid}`);
	} catch {
		throw new Error(viaCookie ? "Cookie rejected by Riot (expired or invalid ssid)." : "Riot rejected the login.");
	}
	const creds = await saveFromApi(api, ssid);

	if (args.includes("--json")) console.log(JSON.stringify(creds, null, 2));
	else console.error(`Logged in as ${creds.riotId ?? creds.puuid} (${creds.region}). Saved to ${CRED_FILE}`);
}

async function login(args: string[]) {
	const sub = args[0];
	if (sub === "start") return loginStart(args.slice(1));
	if (sub === "wait") return loginWait(args.slice(1));

	let cookie = flag(args, "--cookie") ?? process.env.VALORANT_COOKIE;
	if (cookie !== undefined) {
		if (cookie === "-") cookie = await readStdin();
		return finishLogin(extractSsid(cookie), true, args);
	}

	// Interactive: show the QR code in this terminal and wait.
	const pending = await createPending(args);
	if (!args.includes("--no-qr")) {
		console.error(await qrcode.toString(pending.loginUrl, { type: "terminal", small: true }));
		console.error("Scan this QR code with the Riot Mobile app, or open the link below on your phone:\n");
	} else {
		console.error("Open this link on the phone that has Riot Mobile installed:\n");
	}
	console.error(`  ${pending.loginUrl}\n`);
	console.error("Then approve the login in Riot Mobile. Waiting...");
	await finishLogin((await pollPending(pending, pending.expiresAt)) ?? undefined, false, args);
}

// ── Two-step QR login, for agents and scripts that can't hold a terminal open ──

interface Pending {
	loginUrl: string;
	sessionCookies: string[];
	sdkSid: string;
	country: string;
	expiresAt: number;
}

const PENDING_FILE = join(dirname(CRED_FILE), "pending-login.json");
const QR_TTL_MS = 5 * 60_000;

async function createPending(args: string[]): Promise<Pending> {
	const country = (flag(args, "--country") ?? process.env.COUNTRY_CODE ?? "US").toUpperCase();
	const { loginUrl, sessionCookies, sdkSid } = await new QRAuth().create(country);
	return { loginUrl, sessionCookies, sdkSid, country, expiresAt: Date.now() + QR_TTL_MS };
}

/** Polls until approved (returns ssid) or `until` passes (returns null). Throws once the QR session expires. */
async function pollPending(p: Pending, until: number): Promise<string | undefined | null> {
	const qr = new QRAuth();
	while (true) {
		const now = Date.now();
		if (now > p.expiresAt) throw new Error("QR code expired. Start a new login.");
		if (now > until) return null;
		await new Promise(r => setTimeout(r, 2000));
		const res = await qr.poll(p.sdkSid, p.sessionCookies, p.country);
		if (res) return parseSetCookie(await qr.exchange(res.success.login_token))["ssid"];
	}
}

/** `login start`: create a QR session, save it, print the link (and optional PNG), exit immediately. */
async function loginStart(args: string[]) {
	const pending = await createPending(args);
	await mkdir(dirname(PENDING_FILE), { recursive: true });
	await writeFile(PENDING_FILE, JSON.stringify(pending), { mode: 0o600 });

	const png = flag(args, "--qr-png");
	if (png) await qrcode.toFile(png, pending.loginUrl, { width: 512, margin: 2 });

	console.log(JSON.stringify({
		loginUrl: pending.loginUrl,
		qrPng: png ?? null,
		expiresAt: new Date(pending.expiresAt).toISOString(),
		next: "Send the link/QR to the user, then run: valorant-api login wait",
	}, null, 2));
}

/** `login wait`: poll the saved QR session until approved. Exit code 2 = not approved yet (run again). */
async function loginWait(args: string[]) {
	let pending: Pending;
	try {
		pending = JSON.parse(await readFile(PENDING_FILE, "utf8"));
	} catch {
		throw new Error("No pending login. Run: valorant-api login start");
	}
	const timeoutSec = Number(flag(args, "--timeout") ?? 0);
	const until = timeoutSec > 0 ? Date.now() + timeoutSec * 1000 : pending.expiresAt;

	let ssid: string | undefined | null;
	try {
		ssid = await pollPending(pending, until);
	} catch (err) {
		await rm(PENDING_FILE, { force: true });
		throw err;
	}
	if (ssid === null) {
		console.error("Not approved yet. Run `valorant-api login wait` again.");
		process.exit(2);
	}
	await rm(PENDING_FILE, { force: true });
	await finishLogin(ssid, false, args);
}

function tokenExpired(jwt: string): boolean {
	try {
		const payload = JSON.parse(Buffer.from(jwt.split(".")[1]!, "base64url").toString());
		return Date.now() / 1000 > payload.exp - 60;
	} catch {
		return true;
	}
}

/** Load saved credentials into an API instance, re-authenticating with the ssid cookie if the token expired. */
async function authedApi(): Promise<{ api: API; creds: Creds }> {
	let creds: Creds;
	try {
		creds = JSON.parse(await readFile(CRED_FILE, "utf8"));
	} catch {
		throw new Error("Not logged in. Run: valorant-api login");
	}

	const api = new API();
	if (tokenExpired(creds.accessToken)) {
		try {
			await api.auth.cookieReauth(`ssid=${creds.ssid}`);
		} catch {
			throw new Error("Session expired. Run: valorant-api login");
		}
		creds = await saveFromApi(api, creds.ssid);
	} else {
		await api.init(creds);
	}
	return { api, creds };
}

/** Public async methods on an object's prototype, with their parameter list. */
function methodsOf(obj: object): { name: string; params: string }[] {
	const proto = Object.getPrototypeOf(obj);
	return Object.getOwnPropertyNames(proto)
		.filter(n => n !== "constructor" && typeof proto[n] === "function")
		.map(name => ({ name, params: paramsOf(proto[name]) }));
}

function paramsOf(fn: Function): string {
	const src = fn.toString();
	const start = src.indexOf("(");
	let depth = 0;
	for (let i = start; i < src.length; i++) {
		if (src[i] === "(") depth++;
		else if (src[i] === ")" && --depth === 0) return src.slice(start + 1, i).replace(/\s+/g, " ").trim();
	}
	return "";
}

const ROOT_METHODS = ["getContent", "getConfig"];

function namespaces(api: API): string[] {
	return Object.keys(api).filter(k => {
		const v = (api as any)[k];
		// qrcode is skipped: its methods take callbacks, which can't come from the shell (use `login`).
		return k !== "qrcode" && v && typeof v === "object" && v.constructor?.name?.endsWith("Namespace");
	});
}

function list(args: string[]) {
	const api = new API();
	const only = args[0];
	const names = only ? [only] : namespaces(api);
	for (const ns of names) {
		const obj = (api as any)[ns];
		if (!obj || !namespaces(api).includes(ns)) throw new Error(`Unknown namespace "${ns}". Namespaces: ${namespaces(api).join(", ")}`);
		console.log(`${ns}`);
		for (const m of methodsOf(obj)) console.log(`  ${m.name}(${m.params})`);
	}
	if (!only) {
		console.log("(root)");
		for (const name of ROOT_METHODS) console.log(`  ${name}(${paramsOf((api as any)[name])})`);
	}
}

function parseArg(raw: string, puuid: string): unknown {
	if (raw === "me") return puuid;
	try {
		return JSON.parse(raw);
	} catch {
		return raw;
	}
}

async function call(args: string[]) {
	const probe = new API();
	const [first, second, ...rest] = args as [string, string | undefined, ...string[]];

	let target: string[];
	let rawArgs: string[];
	if (namespaces(probe).includes(first)) {
		if (!second) throw new Error(`Missing method. Run: valorant-api list ${first}`);
		if (!methodsOf((probe as any)[first]).some(m => m.name === second)) {
			throw new Error(`Unknown method "${first}.${second}". Run: valorant-api list ${first}`);
		}
		target = [first, second];
		rawArgs = rest;
	} else if (ROOT_METHODS.includes(first)) {
		target = [first];
		rawArgs = args.slice(1);
	} else {
		throw new Error(`Unknown command "${first}". Run: valorant-api --help`);
	}

	const { api, creds } = await authedApi();
	const callArgs = rawArgs.map(a => parseArg(a, creds.puuid));
	const owner = target.length === 2 ? (api as any)[target[0]!] : api;
	const result = await owner[target.at(-1)!](...callArgs);
	console.log(JSON.stringify(result ?? null, null, 2));
}

/** Copy the bundled agent skill into the agent's skills folder. */
async function installSkill(args: string[]) {
	const src = fileURLToPath(new URL("../.agents/skills/valorant-cli/", import.meta.url));
	// Muse.ai keeps custom skills in ~/workspace/custom-skills; most other agents read ~/.agents/skills.
	const museDir = join(homedir(), "workspace");
	const dest = flag(args, "--dir")
		?? join(existsSync(museDir) ? join(museDir, "custom-skills") : join(homedir(), ".agents", "skills"), "valorant-cli");
	await cp(src, dest, { recursive: true });
	console.log(JSON.stringify({ installed: dest, files: await readdir(dest) }, null, 2));
}

async function main() {
	const args = process.argv.slice(2);
	const cmd = args[0];

	if (!cmd || cmd === "-h" || cmd === "--help" || args.includes("--help")) {
		console.log(HELP);
		return;
	}

	switch (cmd) {
		case "login":
			return login(args.slice(1));
		case "logout":
			await rm(CRED_FILE, { force: true });
			console.error("Logged out.");
			return;
		case "whoami": {
			const { creds } = await authedApi();
			console.log(JSON.stringify({ riotId: creds.riotId, puuid: creds.puuid, region: creds.region }, null, 2));
			return;
		}
		case "list":
			return list(args.slice(1));
		case "skill":
			if (args[1] !== "install") throw new Error("Usage: valorant-api skill install [--dir <path>]");
			return installSkill(args.slice(2));
		default:
			return call(args);
	}
}

// Muse.ai VMs route HTTPS through an intercepting egress proxy whose CA Node doesn't trust.
// NODE_EXTRA_CA_CERTS is only read at startup, so re-run ourselves once with it set.
const MUSE_EGRESS_CA = "/run/hatch/egress-tls/hatch-egress-ca.pem";
if (!process.env.NODE_EXTRA_CA_CERTS && existsSync(MUSE_EGRESS_CA)) {
	const child = spawnSync(process.execPath, process.argv.slice(1), {
		stdio: "inherit",
		env: { ...process.env, NODE_EXTRA_CA_CERTS: MUSE_EGRESS_CA },
	});
	process.exit(child.status ?? 1);
}

main().catch(err => {
	console.error(`Error: ${err?.message ?? err}`);
	const body = err?.data?.body;
	if (typeof body === "string" && body) console.error(body.slice(0, 2000));
	process.exit(1);
});
