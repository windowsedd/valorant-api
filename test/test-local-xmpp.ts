/**
 * Test XMPP connection using tokens pulled from the local running Riot Client.
 *
 * Prerequisites:
 *   - VALORANT / Riot Client must be running and logged in
 *   - Run from the project root: bun run test/test-local-xmpp.ts
 */

import { ValorantXmppClient } from "../src/xmpp/client/client";

function withTimeout<T>(promise: Promise<T>, ms: number, label: string): Promise<T> {
    return Promise.race([
        promise,
        new Promise<T>((_, reject) =>
            setTimeout(() => reject(new Error(`Timeout after ${ms}ms: ${label}`)), ms)
        ),
    ]);
}

async function main() {
    const xmpp = new ValorantXmppClient({ autoReconnect: false });

    xmpp.on("ready", () => {
        console.log("\n[xmpp] Connected and ready!");
        console.log(`[xmpp] Account: ${xmpp.account.name}#${xmpp.account.tagline}`);
        console.log(`[xmpp] JID: ${xmpp.account.jid?.jid}`);
    });

    xmpp.on("roster", (roster) => {
        const friends = Array.isArray(roster) ? roster : [];
        console.log(`\n[xmpp] Roster — ${friends.length} contacts`);
        console.log(`  Friends:  ${friends.filter((f) => f.isFriend).length}`);
        console.log(`  Pending:  ${friends.filter((f) => f.isIncoming).length}`);
    });

    xmpp.on("presence", (presence) => {
        console.log(`[xmpp] Presence from ${(presence as any).from ?? "?"}`);
    });

    xmpp.on("error", (err) => {
        console.error("[xmpp] Error:", err.message);
        process.exit(1);
    });

    console.log("Logging in via local Riot Client lockfile...");
    await withTimeout(
        xmpp.login({ local: true }),
        20_000,
        "xmpp.login"
    );
    console.log("OK — logged in");

    console.log("Fetching friends...");
    const friends = await withTimeout(xmpp.fetchFriends(), 5_000, "fetchFriends");
    console.log(`OK — ${friends.length} contacts`);

    console.log("\nListening for events — press Ctrl+C to exit.\n");
    process.on("SIGINT", () => {
        console.log("\nClosing...");
        xmpp.end();
        process.exit(0);
    });
}

main().catch((err) => {
    console.error("Fatal:", err instanceof Error ? err.message : err);
    if (err instanceof Error && err.stack) console.error(err.stack);
    process.exit(1);
});
