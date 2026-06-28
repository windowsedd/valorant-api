/**
 * Full XMPP handshake diagnostic — steps all the way through session setup.
 * Run: bun run test/test-xmpp-debug.ts
 */

import { LocalRiotClientAPI } from "../src/core/local";
import { API } from "../src/core/api";
import { XmppClient } from "../src/xmpp/client/xmpp";
import { XmppRegions } from "../src/xmpp/helpers/endpoints";
import type { XmppRegionObject } from "../src/xmpp/helpers/endpoints";
import {
    xmlDeclaration, mechanism, clientName, rxep,
    setupSession, fetchFriends,
} from "../src/xmpp/client/xml-objects";

function to<T>(ms: number, label: string): Promise<T> {
    return new Promise((_, rej) => setTimeout(() => rej(new Error(`[TIMEOUT ${ms}ms] ${label}`)), ms));
}

async function readFeatures(xmpp: XmppClient, label: string): Promise<string> {
    const c1 = await Promise.race([xmpp.read(), to<never>(8000, `${label} chunk1`)]);
    const s1 = c1.toString();
    console.log(`  chunk1: ${s1.slice(0, 200)}`);
    if (s1.includes("stream:features")) return s1;
    const c2 = await Promise.race([xmpp.read(), to<never>(8000, `${label} chunk2`)]);
    const s2 = c2.toString();
    console.log(`  chunk2: ${s2.slice(0, 200)}`);
    return s2;
}

async function main() {
    // ── Tokens ────────────────────────────────────────────────────────────────
    const local = LocalRiotClientAPI.initFromLockFile();
    const { data } = await local.getEntitlementsToken();
    const accessToken: string = data.accessToken;

    const api = new API();
    const pasToken = await Promise.race([
        api.auth.getPASToken(accessToken),
        to<never>(8000, "getPASToken"),
    ]);
    const pasPayload = JSON.parse(Buffer.from(pasToken.split(".")[1]!, "base64").toString());
    console.log(`[init] affinity: ${pasPayload.affinity}`);

    let region: XmppRegionObject | undefined;
    for (const key in XmppRegions) {
        const r = XmppRegions[key as keyof typeof XmppRegions] as XmppRegionObject;
        if (r?.lookupName === pasPayload.affinity) { region = r; break; }
    }
    if (!region) throw new Error(`No XMPP region for affinity "${pasPayload.affinity}"`);

    const host = `${region.affinity}.chat.si.riotgames.com`;
    console.log(`[init] XMPP host: ${host}:5223\n`);

    // ── Connect ───────────────────────────────────────────────────────────────
    console.log("[1] TLS connect...");
    const xmpp = new XmppClient();
    await Promise.race([
        xmpp.connect({ port: 5223, host, rejectUnauthorized: false }),
        to<never>(8000, "TLS connect"),
    ]);
    console.log("[1] OK\n");

    // ── Stream open #1 ────────────────────────────────────────────────────────
    console.log("[2] Sending stream declaration...");
    await Promise.race([xmpp.send(xmlDeclaration(region).replace(/\s\s+/gi, "")), to<never>(5000, "send decl")]);
    console.log("[2] Reading stream:features...");
    await readFeatures(xmpp, "features#1");
    console.log("[2] OK\n");

    // ── SASL ──────────────────────────────────────────────────────────────────
    console.log("[3] Sending SASL mechanism...");
    await Promise.race([xmpp.sendXml(mechanism(accessToken, pasToken)), to<never>(5000, "send mechanism")]);
    console.log("[3] Reading SASL result...");
    const sasl = await Promise.race([xmpp.readXml(), to<never>(8000, "SASL result")]);
    console.log("[3] SASL:", JSON.stringify(sasl).slice(0, 150));
    if (typeof sasl.success === "undefined") throw new Error("SASL failed");
    console.log("[3] OK\n");

    // ── Stream re-open ─────────────────────────────────────────────────────────
    console.log("[4] Re-opening stream after SASL...");
    await Promise.race([xmpp.send(xmlDeclaration(region).replace(/\s\s+/gi, "")), to<never>(5000, "send decl#2")]);
    console.log("[4] Reading stream:features #2...");
    await readFeatures(xmpp, "features#2");
    console.log("[4] OK\n");

    // ── Resource bind ─────────────────────────────────────────────────────────
    console.log("[5] Sending bind...");
    await Promise.race([xmpp.sendXml(clientName()), to<never>(5000, "send bind")]);
    console.log("[5] Reading bind result...");
    const bindRes = await Promise.race([xmpp.readXml(), to<never>(8000, "bind result")]);
    console.log("[5] bind:", JSON.stringify(bindRes).slice(0, 300));
    const jid: string = bindRes?.iq?.bind?.jid;
    if (!jid) throw new Error(`bind result missing jid: ${JSON.stringify(bindRes)}`);
    console.log("[5] JID:", jid, "\n");

    // ── RXEP ──────────────────────────────────────────────────────────────────
    console.log("[6] Sending rxep...");
    await Promise.race([xmpp.sendXml(rxep()), to<never>(5000, "send rxep")]);
    const rxepRes = await Promise.race([xmpp.readXml(), to<never>(8000, "rxep result")]);
    console.log("[6] rxep:", JSON.stringify(rxepRes).slice(0, 200), "\n");

    // ── Session ───────────────────────────────────────────────────────────────
    console.log("[7] Sending session...");
    await Promise.race([xmpp.sendXml(setupSession()), to<never>(5000, "send session")]);
    const sessRes = await Promise.race([xmpp.readXml(), to<never>(8000, "session result")]);
    console.log("[7] session:", JSON.stringify(sessRes).slice(0, 300));
    console.log("[7] Name:", sessRes?.iq?.session?.id?.name, "#", sessRes?.iq?.session?.id?.tagline, "\n");

    // ── Fetch roster ──────────────────────────────────────────────────────────
    console.log("[8] Sending fetchFriends...");
    await Promise.race([xmpp.sendXml(fetchFriends()), to<never>(5000, "send fetchFriends")]);
    const roster = await Promise.race([xmpp.readXml(), to<never>(8000, "roster")]);
    const friends = roster?.iq?.query?.item;
    const count = Array.isArray(friends) ? friends.length : friends ? 1 : 0;
    console.log(`[8] Roster: ${count} friends\n`);

    xmpp.destroy();
    console.log("=== Full handshake complete! ===");
}

main().catch((err) => {
    console.error("\nFatal:", err instanceof Error ? err.message : err);
    process.exit(1);
});
