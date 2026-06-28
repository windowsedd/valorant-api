/**
 * Focused test for VLR.getMatch — handles live/in-progress matches where some stat
 * columns (R, ACS, ADR, …) are still empty.
 *
 * Run against a specific match:   bun run test/test-vlr-match.ts <match-url>
 * Or let it pick the top live/upcoming match:   bun run test/test-vlr-match.ts
 */
import { VLR } from "../src/vlr/index";

const vlr = new VLR();

async function resolveMatchUrl(): Promise<string | undefined> {
	const arg = process.argv[2];
	if (arg) return arg;
	// Prefer a LIVE match (empty stat columns exercise the live path), else the first upcoming.
	const { matches } = await vlr.getUpcomingMatches();
	const live = matches.find((m) => m.status.toUpperCase() === "LIVE");
	return (live ?? matches[0])?.match_url;
}

const matchUrl = await resolveMatchUrl();
if (!matchUrl) {
	console.error("No match URL available.");
	process.exit(1);
}

console.log(`Fetching: ${matchUrl}\n`);
const match = await vlr.getMatch(matchUrl);

console.log("=== Series ===");
console.log(`${match.event_name} — ${match.event_series}`);
console.log(`${match.date}`);
console.log(`${match.team_one_name} ${match.team_one_score} : ${match.team_two_score} ${match.team_two_name}`);
console.log(`maps played: ${match.maps.length}`);

for (const map of match.maps) {
	console.log(`\n=== ${map.map_name}  ${map.team_one_score}-${map.team_two_score}  (picked by ${map.picked_by || "n/a"}) ===`);
	if (map.rounds.length) {
		const summary = map.rounds.map((r) => `${r.round}:${r.winner.slice(0, 3)}/${r.side[0] ?? "?"}/${r.win_type}`).join("  ");
		console.log(`  rounds (${map.rounds.length}): ${summary}`);
	}
	for (const p of map.players) {
		// Flag any stat that came back empty — expected for a live match, suspicious for a finished one.
		const empties = (["rating", "acs", "adr"] as const).filter((k) => !p[k]);
		const flag = empties.length ? `  [empty: ${empties.join(", ")}]` : "";
		console.log(
			`  ${p.team.padEnd(4)} ${p.player_name.padEnd(14)} ${p.agent.padEnd(10)} ` +
			`R:${p.rating || "-"} ACS:${p.acs || "-"} K/D/A:${p.kills}/${p.deaths}/${p.assists} ` +
			`+/-:${p.kd_diff} KAST:${p.kast || "-"} ADR:${p.adr || "-"} HS:${p.hs} FK:${p.first_kills} FD:${p.first_deaths}${flag}`,
		);
	}
}

console.log("\nDone.");
