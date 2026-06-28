/** Types for the vlr.gg scraper. vlr.gg is an unofficial community esports site, so these
 *  shapes mirror the scraped HTML and may change if the site's markup changes. */

export enum VlrRegion {
	NorthAmerica    = "na",
	Europe          = "eu",
	AsiaPacific     = "ap",
	SouthAsia       = "sa",
	Japan           = "jp",
	Oceania         = "oce",
	MENA            = "mn",
	GameChangers    = "gc",
	Brazil          = "br",
	Korea           = "kr",
	China           = "cn",
	LatinAmerica    = "la",
	LatinAmericaSouth = "la-s",
	LatinAmericaNorth = "la-n",
}

export interface VlrPlayerStat {
	player_name: string;
	player_link: string;
	team: string;
	rounds_played: string;
	rating: string;
	average_combat_score: string;
	kill_deaths: string;
	kill_assist_trade_survive_percentage: string;
	average_damage_per_round: string;
	kills_per_round: string;
	assists_per_round: string;
	first_kills_per_round: string;
	first_deaths_per_round: string;
	headshot_percentage: string;
	clutch_success_percentage: string;
}

export interface VlrRankedTeam {
	rank: string;
	team_name: string;
	team_url: string;
	team_logo: string;
	country: string;
	rating: string;
}

export interface VlrEvent {
	event_name: string;
	event_url: string;
	event_logo: string;
	status: string;
	prize_pool: string;
	dates: string;
	region: string;
}

export interface VlrEventDetail {
	event_name: string;
	event_url: string;
	event_logo: string;
	dates: string;
	prize_pool: string;
	location: string;
	teams: { team_name: string; team_logo: string; team_url: string }[];
}

export interface VlrMatchPreview {
	team_one_name: string;
	team_two_name: string;
	team_one_score?: string;
	team_two_score?: string;
	match_url: string;
	event_name: string;
	event_series: string;
	match_time: string;
	eta?: string;
	status: string;
}

export interface VlrMatchPlayer {
	player_name: string;
	player_link: string;
	team: string;
	/** The agent played on this map. */
	agent: string;
	/** Rating (R column). */
	rating: string;
	/** Average combat score (ACS). */
	acs: string;
	kills: string;
	deaths: string;
	assists: string;
	/** Kills minus deaths (+/- column). */
	kd_diff: string;
	/** Kill, assist, trade, survive % (KAST). */
	kast: string;
	/** Average damage per round (ADR). */
	adr: string;
	/** Headshot % (HS%). */
	hs: string;
	/** First kills (FK). */
	first_kills: string;
	/** First deaths (FD). */
	first_deaths: string;
	/** First kills minus first deaths (FK/FD +/- column). */
	fk_diff: string;
}

export interface VlrRound {
	/** Round number (1-based). */
	round: number;
	/** Name of the team that won the round. */
	winner: string;
	/** Side the winning team played: attack, defend, or "" if unknown. */
	side: "attack" | "defend" | "";
	/** How the round was won: "elim", "bomb" (spike detonated), "defuse", or "time". */
	win_type: string;
}

export interface VlrMatchMap {
	map_name: string;
	team_one_score: string;
	team_two_score: string;
	/** Name of the team that picked this map, or "" if neither (e.g. a decider). */
	picked_by: string;
	/** Round-by-round history in play order. Empty for live maps that haven't started. */
	rounds: VlrRound[];
	/** All players across both teams; the `team` field on each row identifies the side. */
	players: VlrMatchPlayer[];
}

export interface VlrMatchDetail {
	event_name: string;
	event_series: string;
	event_logo: string;
	match_url: string;
	date: string;
	team_one_name: string;
	team_one_logo: string;
	/** Series score (maps won). */
	team_one_score: string;
	team_two_name: string;
	team_two_logo: string;
	/** Series score (maps won). */
	team_two_score: string;
	/** Per-map breakdown with full player stat tables. */
	maps: VlrMatchMap[];
}
