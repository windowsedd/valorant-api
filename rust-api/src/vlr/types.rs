//! Port of `src/vlr/type.ts`. vlr.gg is an unofficial community esports site, so these shapes
//! mirror scraped HTML and may change if the site's markup changes. Every stat field is kept as
//! `String`, exactly like TS — vlr.gg's markup gives no type guarantees, and TS deliberately
//! doesn't parse numerics either.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VlrRegion {
    NorthAmerica,
    Europe,
    AsiaPacific,
    SouthAsia,
    Japan,
    Oceania,
    Mena,
    GameChangers,
    Brazil,
    Korea,
    China,
    LatinAmerica,
    LatinAmericaSouth,
    LatinAmericaNorth,
}

impl VlrRegion {
    pub fn as_str(self) -> &'static str {
        match self {
            VlrRegion::NorthAmerica => "na",
            VlrRegion::Europe => "eu",
            VlrRegion::AsiaPacific => "ap",
            VlrRegion::SouthAsia => "sa",
            VlrRegion::Japan => "jp",
            VlrRegion::Oceania => "oce",
            VlrRegion::Mena => "mn",
            VlrRegion::GameChangers => "gc",
            VlrRegion::Brazil => "br",
            VlrRegion::Korea => "kr",
            VlrRegion::China => "cn",
            VlrRegion::LatinAmerica => "la",
            VlrRegion::LatinAmericaSouth => "la-s",
            VlrRegion::LatinAmericaNorth => "la-n",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct VlrPlayerStat {
    pub player_name: String,
    pub player_link: String,
    pub team: String,
    pub rounds_played: String,
    pub rating: String,
    pub average_combat_score: String,
    pub kill_deaths: String,
    pub kill_assist_trade_survive_percentage: String,
    pub average_damage_per_round: String,
    pub kills_per_round: String,
    pub assists_per_round: String,
    pub first_kills_per_round: String,
    pub first_deaths_per_round: String,
    pub headshot_percentage: String,
    pub clutch_success_percentage: String,
}

#[derive(Debug, Clone, Default)]
pub struct VlrRankedTeam {
    pub rank: String,
    pub team_name: String,
    pub team_url: String,
    pub team_logo: String,
    pub country: String,
    pub rating: String,
}

#[derive(Debug, Clone, Default)]
pub struct VlrEvent {
    pub event_name: String,
    pub event_url: String,
    pub event_logo: String,
    pub status: String,
    pub prize_pool: String,
    pub dates: String,
    pub region: String,
}

#[derive(Debug, Clone, Default)]
pub struct VlrEventTeam {
    pub team_name: String,
    pub team_logo: String,
    pub team_url: String,
}

#[derive(Debug, Clone, Default)]
pub struct VlrEventDetail {
    pub event_name: String,
    pub event_url: String,
    pub event_logo: String,
    pub dates: String,
    pub prize_pool: String,
    pub location: String,
    pub teams: Vec<VlrEventTeam>,
}

#[derive(Debug, Clone, Default)]
pub struct VlrMatchPreview {
    pub team_one_name: String,
    pub team_two_name: String,
    pub team_one_score: Option<String>,
    pub team_two_score: Option<String>,
    pub match_url: String,
    pub event_name: String,
    pub event_series: String,
    pub match_time: String,
    pub eta: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, Default)]
pub struct VlrMatchPlayer {
    pub player_name: String,
    pub player_link: String,
    pub team: String,
    /// The agent played on this map.
    pub agent: String,
    /// Rating (R column).
    pub rating: String,
    /// Average combat score (ACS).
    pub acs: String,
    pub kills: String,
    pub deaths: String,
    pub assists: String,
    /// Kills minus deaths (+/- column).
    pub kd_diff: String,
    /// Kill, assist, trade, survive % (KAST).
    pub kast: String,
    /// Average damage per round (ADR).
    pub adr: String,
    /// Headshot % (HS%).
    pub hs: String,
    /// First kills (FK).
    pub first_kills: String,
    /// First deaths (FD).
    pub first_deaths: String,
    /// First kills minus first deaths (FK/FD +/- column).
    pub fk_diff: String,
}

#[derive(Debug, Clone, Default)]
pub struct VlrRound {
    /// Round number (1-based).
    pub round: i64,
    /// Name of the team that won the round.
    pub winner: String,
    /// Side the winning team played: "attack", "defend", or "" if unknown.
    pub side: String,
    /// How the round was won: "elim", "bomb" (spike detonated), "defuse", or "time".
    pub win_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct VlrMatchMap {
    pub map_name: String,
    pub team_one_score: String,
    pub team_two_score: String,
    /// Name of the team that picked this map, or "" if neither (e.g. a decider).
    pub picked_by: String,
    /// Round-by-round history in play order. Empty for live maps that haven't started.
    pub rounds: Vec<VlrRound>,
    /// All players across both teams; the `team` field on each row identifies the side.
    pub players: Vec<VlrMatchPlayer>,
}

#[derive(Debug, Clone, Default)]
pub struct VlrMatchDetail {
    pub event_name: String,
    pub event_series: String,
    pub event_logo: String,
    pub match_url: String,
    pub date: String,
    pub team_one_name: String,
    pub team_one_logo: String,
    /// Series score (maps won).
    pub team_one_score: String,
    pub team_two_name: String,
    pub team_two_logo: String,
    /// Series score (maps won).
    pub team_two_score: String,
    /// Per-map breakdown with full player stat tables.
    pub maps: Vec<VlrMatchMap>,
}
