/**
 * Smoke test for the vlr.gg scraper. No Riot auth required — hits the live vlr.gg site.
 * Run: bun run test/test-vlr.ts
 *
 * Because vlr.gg is scraped HTML, a method returning an empty array usually means the
 * site's markup changed and the selectors in src/vlr/index.ts need updating.
 */
import { VLR } from "../src/vlr/index";

const vlr = new VLR();

function header(title: string) {
	console.log(`\n=== ${title} ===`);
}

async function run<T>(label: string, fn: () => Promise<T>, summarize: (data: T) => void): Promise<void> {
	header(label);
	try {
		const data = await fn();
		summarize(data);
	} catch (err) {
		console.error(`[FAIL] ${label}:`, err instanceof Error ? err.message : err);
	}
}

await run("getUpcomingMatches", () => vlr.getUpcomingMatches(), ({ matches }) => {
	console.log(`matches: ${matches.length}`);
	console.log(matches.slice(0, 3));
});

await run("getMatchResults", () => vlr.getMatchResults(), ({ matches }) => {
	console.log(`matches: ${matches.length}`);
	console.log(matches.slice(0, 3));
});

await run("getEvents", () => vlr.getEvents(), ({ events }) => {
	console.log(`events: ${events.length}`);
	console.log(events.slice(0, 3));
});

await run("getRankings(na)", () => vlr.getRankings("na"), ({ teams }) => {
	console.log(`teams: ${teams.length}`);
	console.log(teams.slice(0, 3));
});

await run("getPlayers", () => vlr.getPlayers(), ({ players }) => {
	console.log(`players: ${players.length}`);
	console.log(players.slice(0, 3));
});

// Detail endpoints reuse a URL discovered above so the test stays self-contained.
const firstEvent = (await vlr.getEvents().catch(() => ({ events: [] }))).events[0];
if (firstEvent?.event_url) {
	await run(`getEvent(${firstEvent.event_url})`, () => vlr.getEvent(firstEvent.event_url), (event) => {
		console.log({ ...event, teams: `${event.teams.length} teams` });
	});
}

const firstMatch = (await vlr.getMatchResults().catch(() => ({ matches: [] }))).matches[0];
if (firstMatch?.match_url) {
	await run(`getMatch(${firstMatch.match_url})`, () => vlr.getMatch(firstMatch.match_url), (match) => {
		console.log({ ...match, maps: `${match.maps.length} maps` });
		for (const map of match.maps) {
			console.log(`\n  ${map.map_name}  ${map.team_one_score}-${map.team_two_score}  (picked by ${map.picked_by || "n/a"})  — ${map.players.length} players`);
		}
		console.log("\n  First map, first 2 players:");
		console.log(match.maps[0]?.players.slice(0, 2));
	});
}

console.log("\nDone.");
