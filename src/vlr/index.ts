import axios from "axios";
import { load, type CheerioAPI } from "cheerio";
import type { VlrEvent, VlrEventDetail, VlrMatchDetail, VlrMatchMap, VlrMatchPlayer, VlrMatchPreview, VlrPlayerStat, VlrRankedTeam, VlrRegion, VlrRound } from "./type";

const BASE_URL = "https://www.vlr.gg";

const clean = (s: string | undefined): string => (s ?? "").replace(/\s+/g, " ").trim();
const abs = (href: string | undefined): string => {
	const h = (href ?? "").trim();
	if (!h) return "";
	return h.startsWith("http") ? h : `${BASE_URL}${h.startsWith("/") ? "" : "/"}${h}`;
};
const fixProtocol = (src: string | undefined): string => {
	const s = (src ?? "").trim();
	if (!s) return "";
	if (s.startsWith("//")) return `https:${s}`;
	return abs(s);
};

/**
 * Scraper for vlr.gg — the community VALORANT esports site. Returns match, event, team,
 * and player data parsed from the public HTML. Unlike the rest of this package it does not
 * require authentication, but because it scrapes HTML the shapes can break if vlr.gg changes
 * its markup.
 *
 * ```ts
 * import { VLR } from "@windowsedd/valorant-api";
 * const vlr = new VLR();
 * const { matches } = await vlr.getUpcomingMatches();
 * ```
 */
export class VLR {
	private async load(url: string): Promise<CheerioAPI> {
		const res = await axios.get<string>(url, {
			// `abok=1` is vlr.gg's anti-bot cookie; without it pages like /stats redirect to
			// themselves indefinitely. It's harmless on every other page.
			headers: { "User-Agent": "Mozilla/5.0 (compatible; valorant-api/1.0)", Cookie: "abok=1" },
		});
		return load(res.data);
	}

	/** Player leaderboard from /stats. */
	async getPlayers(): Promise<{ players: VlrPlayerStat[] }> {
		const $ = await this.load(`${BASE_URL}/stats`);
		const players: VlrPlayerStat[] = [];

		$("table.wf-table tbody tr").each((_i, el) => {
			const $row = $(el);
			const $cells = $row.find("td");
			const cell = (n: number) => clean($cells.eq(n).text());

			const player_name = clean($row.find(".text-of").first().text());
			if (!player_name) return;

			players.push({
				player_name,
				player_link: abs($row.find("a").attr("href")),
				team: clean($row.find(".stats-player-country").text()) || clean($cells.eq(0).find(".ge-text-light").text()),
				rounds_played: cell(2),
				rating: cell(3),
				average_combat_score: cell(4),
				kill_deaths: cell(5),
				kill_assist_trade_survive_percentage: cell(6),
				average_damage_per_round: cell(7),
				kills_per_round: cell(8),
				assists_per_round: cell(9),
				first_kills_per_round: cell(10),
				first_deaths_per_round: cell(11),
				headshot_percentage: cell(12),
				clutch_success_percentage: cell(13),
			});
		});

		return { players };
	}

	/** Team rankings for a region from /rankings/:region. Use the `VlrRegion` enum. */
	async getRankings(region: VlrRegion | string): Promise<{ teams: VlrRankedTeam[] }> {
		const $ = await this.load(`${BASE_URL}/rankings/${region}`);
		const teams: VlrRankedTeam[] = [];

		$("table tbody tr").each((_i, el) => {
			const $row = $(el);
			const $team = $row.find("td.rank-item-team");
			const $link = $team.find("a");
			if (!$link.length) return;

			// The team cell holds "<name><div.rank-item-team-country>". Strip the country div to get the name.
			const team_name = clean($team.find("div").first().clone().children().remove().end().text());

			teams.push({
				rank: clean($row.find("td.rank-item-rank").text()),
				team_name,
				team_url: abs($link.attr("href")),
				team_logo: fixProtocol($team.find("img").attr("src")),
				country: clean($team.find(".rank-item-team-country").text()),
				rating: clean($row.find("td.rank-item-rating").text()),
			});
		});

		return { teams };
	}

	/** Event list from /events. */
	async getEvents(): Promise<{ events: VlrEvent[] }> {
		const $ = await this.load(`${BASE_URL}/events`);
		const events: VlrEvent[] = [];

		$("a.event-item").each((_i, el) => {
			const $card = $(el);
			events.push({
				event_name: clean($card.find(".event-item-title").text()),
				event_url: abs($card.attr("href")),
				event_logo: fixProtocol($card.find("img").attr("src")),
				status: clean($card.find(".event-item-desc-item-status").text()),
				prize_pool: clean($card.find(".mod-prize").text()),
				dates: clean($card.find(".mod-dates").text()),
				region: clean(
					$card
						.find(".mod-location .flag")
						.attr("class")
						?.replace(/flag|mod-|\s/g, ""),
				),
			});
		});

		return { events };
	}

	/** Details for a single event. Accepts a full URL or an event path/id. */
	async getEvent(eventUrl: string): Promise<VlrEventDetail> {
		const $ = await this.load(abs(eventUrl));
		const $header = $(".event-header, .wf-card.mod-event.mod-header").first();

		const teams: VlrEventDetail["teams"] = [];
		$(".event-team").each((_i, el) => {
			const $t = $(el);
			const name = clean($t.find(".event-team-name").text());
			if (!name) return;
			teams.push({
				team_name: name,
				team_logo: fixProtocol($t.find("img").attr("src")),
				team_url: abs($t.find("a").attr("href")),
			});
		});

		return {
			event_name: clean($header.find(".event-desc-title-text, h1").first().text()),
			event_url: abs(eventUrl),
			event_logo: fixProtocol($header.find("img").first().attr("src")),
			dates: clean($header.find(".event-desc-item-value").eq(0).text()),
			prize_pool: clean($header.find(".event-desc-item-value").eq(1).text()),
			location: clean($header.find(".event-desc-item-value").eq(2).text()),
			teams,
		};
	}

	/** Upcoming matches from /matches. */
	async getUpcomingMatches(): Promise<{ matches: VlrMatchPreview[] }> {
		return { matches: await this.scrapeMatchList(`${BASE_URL}/matches`) };
	}

	/** Completed matches from /matches/results. */
	async getMatchResults(): Promise<{ matches: VlrMatchPreview[] }> {
		return { matches: await this.scrapeMatchList(`${BASE_URL}/matches/results`) };
	}

	private async scrapeMatchList(url: string): Promise<VlrMatchPreview[]> {
		const $ = await this.load(url);
		const matches: VlrMatchPreview[] = [];

		$("a.match-item").each((_i, el) => {
			const $m = $(el);
			const teams = $m.find(".match-item-vs-team");
			const scores = $m.find(".match-item-vs-team-score");

			matches.push({
				team_one_name: clean(teams.eq(0).find(".match-item-vs-team-name .text-of").text()),
				team_two_name: clean(teams.eq(1).find(".match-item-vs-team-name .text-of").text()),
				team_one_score: clean(scores.eq(0).text()) || undefined,
				team_two_score: clean(scores.eq(1).text()) || undefined,
				match_url: abs($m.attr("href")),
				event_name: clean($m.find(".match-item-event").clone().children().remove().end().text()),
				event_series: clean($m.find(".match-item-event-series").text()),
				match_time: clean($m.find(".match-item-time").text()),
				eta: clean($m.find(".ml-eta").text()) || undefined,
				status: clean($m.find(".ml-status").text()),
			});
		});

		return matches;
	}

	/** Details for a single match, including a per-map breakdown of player stats. Accepts a full URL or a match path/id. */
	async getMatch(matchUrl: string): Promise<VlrMatchDetail> {
		const $ = await this.load(abs(matchUrl));
		const $header = $(".match-header");

		const teamNames = $header.find(".match-header-link-name .wf-title-med");
		const team_one_name = clean(teamNames.eq(0).text());
		const team_two_name = clean(teamNames.eq(1).text());
		// Score spans render left-to-right in team order (team one, colon, team two); drop the colon.
		const scores = $header.find(".match-header-vs-score .js-spoiler").first().find("span:not(.match-header-vs-score-colon)");
		// Event name is the event block minus the trailing series label.
		const event_name = clean($header.find(".match-header-event").clone().find(".match-header-event-series").remove().end().text());

		// Build a game-id -> map name lookup from the map nav ("1 Haven" -> "Haven").
		const mapNames = new Map<string, string>();
		$(".vm-stats-gamesnav-item").each((_i, el) => {
			const id = clean($(el).attr("data-game-id"));
			const label = clean($(el).text()).replace(/^\d+\s*/, "");
			if (id) mapNames.set(id, label);
		});

		const maps: VlrMatchMap[] = [];
		$(".vm-stats-game").each((_i, el) => {
			const $game = $(el);
			const gameId = clean($game.attr("data-game-id"));
			if (!gameId || gameId === "all") return; // skip the aggregated "All Maps" pane

			const gameScores = $game.find(".vm-stats-game-header .score");
			const players: VlrMatchPlayer[] = [];
			$game.find("table tbody tr").each((_j, row) => {
				const player = this.parseMatchPlayerRow($, row);
				if (player) players.push(player);
			});

			// The .picked marker carries mod-1 (team one) or mod-2 (team two).
			const $picked = $game.find(".vm-stats-game-header .picked");
			const picked_by = $picked.hasClass("mod-1") ? team_one_name : $picked.hasClass("mod-2") ? team_two_name : "";

			maps.push({
				map_name: mapNames.get(gameId) ?? "",
				team_one_score: clean(gameScores.eq(0).text()),
				team_two_score: clean(gameScores.eq(1).text()),
				picked_by,
				rounds: this.parseRounds($, $game, team_one_name, team_two_name),
				players,
			});
		});

		return {
			event_name,
			event_series: clean($header.find(".match-header-event-series").text()),
			event_logo: fixProtocol($header.find(".match-header-event img").attr("src")),
			match_url: abs(matchUrl),
			date: clean($header.find(".match-header-date").text()),
			team_one_name,
			team_one_logo: fixProtocol($header.find(".match-header-link.mod-1 img").attr("src")),
			team_one_score: clean(scores.eq(0).text()),
			team_two_name,
			team_two_logo: fixProtocol($header.find(".match-header-link.mod-2 img").attr("src")),
			team_two_score: clean(scores.eq(1).text()),
			maps,
		};
	}

	private parseRounds($: CheerioAPI, $game: ReturnType<CheerioAPI>, teamOne: string, teamTwo: string): VlrRound[] {
		const rounds: VlrRound[] = [];
		$game.find(".vlr-rounds-row-col").each((_i, el) => {
			const $col = $(el);
			const num = clean($col.find(".rnd-num").text());
			if (!num) return; // the leading column is a team-label spacer, not a round

			const sqs = $col.find(".rnd-sq");
			const teamOneWon = sqs.eq(0).hasClass("mod-win");
			const $win = teamOneWon ? sqs.eq(0) : sqs.eq(1).hasClass("mod-win") ? sqs.eq(1) : null;
			if (!$win) return; // round not played yet

			const file =
				($win.find("img").attr("src") ?? "")
					.split("/")
					.pop()
					?.replace(/\.\w+$/, "") ?? "";
			rounds.push({
				round: Number(num),
				winner: teamOneWon ? teamOne : teamTwo,
				side: $win.hasClass("mod-t") ? "attack" : $win.hasClass("mod-ct") ? "defend" : "",
				win_type: file === "boom" ? "bomb" : file, // elim | bomb | defuse | time
			});
		});
		return rounds;
	}

	private parseMatchPlayerRow($: CheerioAPI, el: any): VlrMatchPlayer | null {
		const $row = $(el);
		const player_name = clean($row.find(".text-of").first().text());
		if (!player_name) return null;

		const $cells = $row.find("td");
		// Each stat cell holds .mod-both (overall), .mod-t (attack) and .mod-ct (defend); we take the overall.
		const stat = (n: number) => clean($cells.eq(n).find(".mod-both").first().text()) || clean($cells.eq(n).text());

		const $agentImg = $row.find("td.mod-agents img").first();
		const agent = clean($agentImg.attr("title") || $agentImg.attr("alt"));

		return {
			player_name,
			player_link: abs($row.find("a").attr("href")),
			team: clean($row.find(".ge-text-light").text()),
			agent,
			rating: stat(2),
			acs: stat(3),
			kills: stat(4),
			deaths: stat(5),
			assists: stat(6),
			kd_diff: stat(7),
			kast: stat(8),
			adr: stat(9),
			hs: stat(10),
			first_kills: stat(11),
			first_deaths: stat(12),
			fk_diff: stat(13),
		};
	}
}

export * from "./type";
