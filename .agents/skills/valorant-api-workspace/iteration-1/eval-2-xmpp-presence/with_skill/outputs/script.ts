import { xmpp } from "@windowsed1225/valorant-api";
import type { PresenceOutput } from "@windowsed1225/valorant-api";

const client = new xmpp.ValorantXmppClient({ autoReconnect: true });

client.on("ready", () => {
    console.log(`Connected as ${client.account.name}#${client.account.tagline}`);
    console.log("Listening for friend presence changes...");
});

client.on("presence", (presence: PresenceOutput) => {
    const sender = presence.sender;
    if (!sender) return;

    const senderLocal = sender.local;
    if (!senderLocal) return;

    const friend = client.friends.find(f => f.puuid === senderLocal);

    const displayName =
        friend?.name && friend?.tagline
            ? `${friend.name}#${friend.tagline}`
            : friend?.preferredName ?? sender.jid ?? senderLocal;

    let onlineStatus: string;
    if (presence.type === "unavailable") {
        onlineStatus = "offline";
    } else if (presence.status === null || presence.status === undefined) {
        onlineStatus = "online";
    } else {
        const showMap: Record<string, string> = {
            chat: "online (chat)",
            away: "away",
            dnd: "do not disturb",
            xa:   "extended away",
        };
        onlineStatus = showMap[presence.status] ?? presence.status;
    }

    let valorantInfo = "";
    if (presence.gamePresence) {
        const valorantPresence = (presence.gamePresence as any[]).find(
            (gp: any) => gp.type === "valorant"
        );
        if (valorantPresence?.presence) {
            const vp = valorantPresence.presence;
            const parts: string[] = [];

            if (vp.sessionLoopState) {
                const stateMap: Record<string, string> = {
                    MENUS:   "in menus",
                    PREGAME: "in agent select",
                    INGAME:  "in a match",
                };
                parts.push(stateMap[vp.sessionLoopState] ?? vp.sessionLoopState);
            }
            if (vp.queueId) parts.push(`queue: ${vp.queueId}`);
            if (typeof vp.partySize === "number" && typeof vp.maxPartySize === "number") {
                parts.push(`party ${vp.partySize}/${vp.maxPartySize}`);
            }
            if (parts.length > 0) valorantInfo = ` [${parts.join(", ")}]`;
        }
    }

    const timestamp = new Date().toLocaleTimeString();
    console.log(`[${timestamp}] ${displayName} is now ${onlineStatus}${valorantInfo}`);
});

client.on("error", (err: Error) => {
    console.error("XMPP error:", err.message);
});

await client.login({ local: true });
