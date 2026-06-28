/**
 * Log every raw stanza to find uncaptured presence fields.
 * Run: bun run test/test-presence-other.ts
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
import { KeystonePresenceBuilder, PresenceBuilder } from "../src/xmpp/builders/builders";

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

const xmpp = new XmppClient();
await xmpp.connect({ port: 5223, host: `${region.affinity}.chat.si.riotgames.com`, rejectUnauthorized: false });

async function readFeatures() {
    const c = await xmpp.read();
    if (!c.toString().includes("stream:features")) await xmpp.read();
}

await xmpp.send(xmlDeclaration(region).replace(/\s\s+/gi, ""));
await readFeatures();
await xmpp.sendXml(mechanism(accessToken, pasToken));
const sasl = await xmpp.readXml();
if (!sasl.success) throw new Error("SASL failed");
await xmpp.send(xmlDeclaration(region).replace(/\s\s+/gi, ""));
await readFeatures();
await xmpp.sendXml(clientName());
await xmpp.readXml(); // bind
await xmpp.sendXml(rxep());
await xmpp.readXml(); // rxep
await xmpp.sendXml(setupSession());
await xmpp.readXml(); // session

const presenceXml = XmppClient.buildXml(
    new PresenceBuilder().addKeystonePresence(new KeystonePresenceBuilder())._toXmlObject()
);
await xmpp.send(presenceXml);
console.log("Sent presence — fetching friends...\n");

await xmpp.sendXml(fetchFriends());

const KNOWN = new Set(["from", "to", "show", "type", "games", "status", "last_online", "id"]);
let count = 0;
let withOther = 0;
const MAX = 200;

while (count < MAX) {
    const raw = await xmpp.readXml().catch(() => null);
    if (!raw) continue;
    count++;

    process.stdout.write(`[${count}] ${Object.keys(raw).join(",")}  `);

    for (const [topKey, val] of Object.entries(raw)) {
        const items: any[] = Array.isArray(val) ? val : [val];
        for (const item of items) {
            if (typeof item !== "object" || item === null) continue;
            const extra = Object.keys(item).filter(k => !KNOWN.has(k));
            if (topKey === "presence" && extra.length > 0) {
                withOther++;
                process.stdout.write(`  *** EXTRA KEYS: ${extra.join(",")} ***`);
                console.log();
                console.log("  full presence:", JSON.stringify(item, null, 4));
            }
        }
    }
    console.log();
}

console.log(`\nDone — ${count} stanzas, ${withOther} had extra presence fields.`);
xmpp.end();
process.exit(0);
