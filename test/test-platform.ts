import { LocalRiotClientAPI } from "../src/core/local";
import { ValorantXmppClient } from "../src/xmpp/client/client";

const local = LocalRiotClientAPI.initFromLockFile();
const { data } = await local.getEntitlementsToken();

const xmpp = new ValorantXmppClient({ autoReconnect: false });
xmpp.on("error", (e) => { console.error(e.message); process.exit(1); });

await new Promise<void>((r) => { xmpp.on("ready", r); xmpp.login({ accessToken: data.accessToken }); });

const platforms = new Set<string>();
let seen = 0;

const done = () => {
    console.log(`After ${seen} presence events, platforms seen: [${[...platforms].join(", ")}]`);
    xmpp.end();
    process.exit(0);
};

setTimeout(done, 10_000);

xmpp.on("presence", (p) => {
    if (p.platform) platforms.add(p.platform);
    seen++;
    if (seen >= 10) done();
});
