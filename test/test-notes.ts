/**
 * Verify note + group fields appear on Friend objects.
 * Run: bun run test/test-notes.ts
 */
import { LocalRiotClientAPI } from "../src/core/local";
import { ValorantXmppClient } from "../src/xmpp/client/client";

const local = LocalRiotClientAPI.initFromLockFile();
const { data } = await local.getEntitlementsToken();

const xmpp = new ValorantXmppClient({ autoReconnect: false });
xmpp.on("error", (e) => { console.error("XMPP error:", e.message); process.exit(1); });

await new Promise<void>((resolve) => {
    xmpp.on("ready", resolve);
    xmpp.login({ accessToken: data.accessToken });
});

// roster is populated after login; sendXml(fetchFriends) is already called
// Wait for the roster event to arrive
const friends = await new Promise<any[]>((resolve) => {
    xmpp.on("roster", (roster) => resolve(roster as any[]));
});

const withNotes = friends.filter((f: any) => f.note);
console.log(`Friends with notes: ${withNotes.length} / ${friends.length} total`);
for (const f of withNotes) {
    console.log(`  ${f.name}#${f.tagline}  note="${f.note}"  group="${f.group}"`);
}

if (withNotes.length === 0) {
    console.log("(no friends have notes set — add a note in Riot client and re-run)");
}

xmpp.end();
process.exit(0);
