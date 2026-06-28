/**
 * Log every raw XMPP stanza to discover all available fields.
 * Run: bun run test/test-xmpp-raw.ts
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
    return new Promise((_, rej) =>
        setTimeout(() => rej(new Error(`[TIMEOUT] ${label}`)), ms)
    );
}

async function readFeatures(xmpp: XmppClient): Promise<void> {
    const c1 = await Promise.race([xmpp.read(), to<never>(8000, "features chunk1")]);
    if (!c1.toString().includes("stream:features")) {
        await Promise.race([xmpp.read(), to<never>(8000, "features chunk2")]);
    }
}

async function main() {
    // ── Tokens ────────────────────────────────────────────────────────────────
    const local = LocalRiotClientAPI.initFromLockFile();
    const { data } = await local.getEntitlementsToken();
    const accessToken: string = data.accessToken;

    const api = new API();
    const pasToken = await api.auth.getPASToken(accessToken);
    const pasPayload = JSON.parse(Buffer.from(pasToken.split(".")[1]!, "base64").toString());

    let region: XmppRegionObject | undefined;
    for (const key in XmppRegions) {
        const r = XmppRegions[key as keyof typeof XmppRegions] as XmppRegionObject;
        if (r?.lookupName === pasPayload.affinity) { region = r; break; }
    }
    if (!region) throw new Error(`No region for affinity "${pasPayload.affinity}"`);

    console.log(`Connecting to ${region.affinity}.chat.si.riotgames.com:5223 ...\n`);

    // ── Handshake ─────────────────────────────────────────────────────────────
    const xmpp = new XmppClient();
    await xmpp.connect({ port: 5223, host: `${region.affinity}.chat.si.riotgames.com`, rejectUnauthorized: false });

    await xmpp.send(xmlDeclaration(region).replace(/\s\s+/gi, ""));
    await readFeatures(xmpp);

    await xmpp.sendXml(mechanism(accessToken, pasToken));
    const sasl = await Promise.race([xmpp.readXml(), to<never>(8000, "SASL")]);
    if (!sasl.success) throw new Error("SASL failed");

    await xmpp.send(xmlDeclaration(region).replace(/\s\s+/gi, ""));
    await readFeatures(xmpp);

    await xmpp.sendXml(clientName());
    await Promise.race([xmpp.readXml(), to<never>(8000, "bind")]);

    await xmpp.sendXml(rxep());
    await Promise.race([xmpp.readXml(), to<never>(8000, "rxep")]);

    await xmpp.sendXml(setupSession());
    await Promise.race([xmpp.readXml(), to<never>(8000, "session")]);

    // ── Fetch roster and dump everything ─────────────────────────────────────
    console.log("=== Fetching roster ===\n");
    await xmpp.sendXml(fetchFriends());
    const roster = await Promise.race([xmpp.readXml(), to<never>(10000, "roster")]);

    console.log("=== RAW ROSTER RESPONSE ===");
    console.log(JSON.stringify(roster, null, 2));

    const items = roster?.iq?.query?.item;
    const list: any[] = Array.isArray(items) ? items : items ? [items] : [];

    console.log(`\n=== ${list.length} ROSTER ITEMS ===\n`);
    for (const item of list) {
        const name = item.id?.name ?? item.name ?? "?";
        const tag  = item.id?.tagline ?? item.tagline ?? "?";
        const note = item.note ?? item.notes ?? item["#text"] ?? null;
        console.log(`${name}#${tag}`);
        if (note) console.log(`  note: ${note}`);
        console.log(`  fields: ${Object.keys(item).join(", ")}`);
        console.log(`  raw: ${JSON.stringify(item)}\n`);
    }

    // ── Live stanzas ──────────────────────────────────────────────────────────
    console.log("=== Now logging all live stanzas — Ctrl+C to stop ===\n");
    let stanzaIndex = 0;
    while (true) {
        const raw = await Promise.race([
            xmpp.readXml(),
            to<never>(30000, "idle timeout"),
        ]).catch(() => null);
        if (!raw) { console.log("[idle — no stanzas for 30s]"); continue; }

        stanzaIndex++;
        console.log(`--- stanza #${stanzaIndex} [${Object.keys(raw).join(", ")}] ---`);
        console.log(JSON.stringify(raw, null, 2));
        console.log();
    }
}

main().catch((err) => {
    console.error("Fatal:", err instanceof Error ? err.message : err);
    process.exit(1);
});
