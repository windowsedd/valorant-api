//! Port of `src/vlr/index.ts` — a scraper for vlr.gg, the community VALORANT esports site.
//! Returns match, event, team, and player data parsed from public HTML. Unlike the rest of this
//! crate it needs no Riot auth, but because it scrapes HTML the shapes can break if vlr.gg
//! changes its markup.
//!
//! Uses a plain `reqwest::Client` (no Riot TLS/header requirements — this is a completely
//! separate, lower-trust concern from [`crate::http::RiotHttpClient`]) plus the `scraper` crate
//! for CSS-selector traversal (Rust's nearest equivalent to `cheerio`).

pub mod types;

pub use types::*;

use crate::error::ValError;
use scraper::{CaseSensitivity, ElementRef, Html, Selector};

const BASE_URL: &str = "https://www.vlr.gg";

fn sel(css: &str) -> Selector {
    Selector::parse(css).unwrap_or_else(|e| panic!("invalid built-in css selector {css:?}: {e}"))
}

fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn abs(href: &str) -> String {
    let h = href.trim();
    if h.is_empty() {
        return String::new();
    }
    if h.starts_with("http") {
        h.to_string()
    } else {
        format!("{BASE_URL}{}{h}", if h.starts_with('/') { "" } else { "/" })
    }
}

fn fix_protocol(src: &str) -> String {
    let s = src.trim();
    if s.is_empty() {
        String::new()
    } else if let Some(rest) = s.strip_prefix("//") {
        format!("https://{rest}")
    } else {
        abs(s)
    }
}

/// Port of the `region: clean($card.find(".mod-location .flag").attr("class")?.replace(/flag|mod-|\s/g, ""))`
/// one-liner: strips the `flag`/`mod-` substrings and all whitespace from a class attribute.
fn strip_flag_class(class: &str) -> String {
    class
        .replace("flag", "")
        .replace("mod-", "")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// All descendant text, concatenated (matches cheerio's `.text()`).
fn text(el: &ElementRef) -> String {
    el.text().collect::<Vec<_>>().join("")
}

/// Only `el`'s own direct text-node children (not descendants' text) — port of the
/// `.clone().children().remove().end().text()` cheerio idiom used to read an element's text while
/// excluding a nested child element's text (`scraper` has no DOM-mutation API, so this walks
/// direct child nodes and keeps only the text ones instead).
fn direct_text(el: &ElementRef) -> String {
    el.children()
        .filter_map(|node| node.value().as_text())
        .map(|t| t.as_ref())
        .collect::<Vec<_>>()
        .join("")
}

fn attr<'a>(el: &ElementRef<'a>, name: &str) -> Option<&'a str> {
    el.value().attr(name)
}

fn has_class(el: &ElementRef, class: &str) -> bool {
    el.value().has_class(class, CaseSensitivity::CaseSensitive)
}

pub struct Vlr {
    http: reqwest::Client,
}

impl Vlr {
    pub fn new() -> Result<Self, ValError> {
        Ok(Self {
            http: reqwest::Client::builder().build()?,
        })
    }

    async fn load(&self, url: &str) -> Result<Html, ValError> {
        // `abok=1` is vlr.gg's anti-bot cookie; without it pages like /stats redirect to
        // themselves indefinitely. It's harmless on every other page.
        let resp = self
            .http
            .get(url)
            .header(
                reqwest::header::USER_AGENT,
                "Mozilla/5.0 (compatible; valorant-api/1.0)",
            )
            .header(reqwest::header::COOKIE, "abok=1")
            .send()
            .await?;
        let body = resp.text().await?;
        Ok(Html::parse_document(&body))
    }

    /// Player leaderboard from `/stats`.
    pub async fn get_players(&self) -> Result<Vec<VlrPlayerStat>, ValError> {
        let doc = self.load(&format!("{BASE_URL}/stats")).await?;
        let row_sel = sel("table.wf-table tbody tr");
        let td_sel = sel("td");
        let text_of_sel = sel(".text-of");
        let country_sel = sel(".stats-player-country");
        let ge_text_light_sel = sel(".ge-text-light");
        let a_sel = sel("a");

        let mut players = Vec::new();
        for row in doc.select(&row_sel) {
            let cells: Vec<ElementRef> = row.select(&td_sel).collect();
            let cell = |n: usize| cells.get(n).map(|c| clean(&text(c))).unwrap_or_default();

            let player_name = row
                .select(&text_of_sel)
                .next()
                .map(|e| clean(&text(&e)))
                .unwrap_or_default();
            if player_name.is_empty() {
                continue;
            }

            let player_link = row
                .select(&a_sel)
                .next()
                .and_then(|e| attr(&e, "href"))
                .map(abs)
                .unwrap_or_default();
            let team_country = row
                .select(&country_sel)
                .next()
                .map(|e| clean(&text(&e)))
                .unwrap_or_default();
            let team = if !team_country.is_empty() {
                team_country
            } else {
                cells
                    .first()
                    .and_then(|c0| c0.select(&ge_text_light_sel).next())
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default()
            };

            players.push(VlrPlayerStat {
                player_name,
                player_link,
                team,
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
        }
        Ok(players)
    }

    /// Team rankings for a region from `/rankings/:region`.
    pub async fn get_rankings(&self, region: VlrRegion) -> Result<Vec<VlrRankedTeam>, ValError> {
        let doc = self
            .load(&format!("{BASE_URL}/rankings/{}", region.as_str()))
            .await?;
        let row_sel = sel("table tbody tr");
        let team_sel = sel("td.rank-item-team");
        let link_sel = sel("a");
        let div_sel = sel("div");
        let country_sel = sel(".rank-item-team-country");
        let rank_sel = sel("td.rank-item-rank");
        let rating_sel = sel("td.rank-item-rating");
        let img_sel = sel("img");

        let mut teams = Vec::new();
        for row in doc.select(&row_sel) {
            let Some(team_cell) = row.select(&team_sel).next() else {
                continue;
            };
            let Some(link) = team_cell.select(&link_sel).next() else {
                continue;
            };

            // The team cell holds "<name><div.rank-item-team-country>". The first inner div's
            // *direct* text (excluding the nested country div) is the team name.
            let team_name = team_cell
                .select(&div_sel)
                .next()
                .map(|d| clean(&direct_text(&d)))
                .unwrap_or_default();

            teams.push(VlrRankedTeam {
                rank: row
                    .select(&rank_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                team_name,
                team_url: attr(&link, "href").map(abs).unwrap_or_default(),
                team_logo: team_cell
                    .select(&img_sel)
                    .next()
                    .and_then(|e| attr(&e, "src"))
                    .map(fix_protocol)
                    .unwrap_or_default(),
                country: team_cell
                    .select(&country_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                rating: row
                    .select(&rating_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
            });
        }
        Ok(teams)
    }

    /// Event list from `/events`.
    pub async fn get_events(&self) -> Result<Vec<VlrEvent>, ValError> {
        let doc = self.load(&format!("{BASE_URL}/events")).await?;
        let card_sel = sel("a.event-item");
        let title_sel = sel(".event-item-title");
        let img_sel = sel("img");
        let status_sel = sel(".event-item-desc-item-status");
        let prize_sel = sel(".mod-prize");
        let dates_sel = sel(".mod-dates");
        let flag_sel = sel(".mod-location .flag");

        let mut events = Vec::new();
        for card in doc.select(&card_sel) {
            let region = card
                .select(&flag_sel)
                .next()
                .and_then(|e| attr(&e, "class"))
                .map(strip_flag_class)
                .map(|s| clean(&s))
                .unwrap_or_default();

            events.push(VlrEvent {
                event_name: card
                    .select(&title_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                event_url: attr(&card, "href").map(abs).unwrap_or_default(),
                event_logo: card
                    .select(&img_sel)
                    .next()
                    .and_then(|e| attr(&e, "src"))
                    .map(fix_protocol)
                    .unwrap_or_default(),
                status: card
                    .select(&status_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                prize_pool: card
                    .select(&prize_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                dates: card
                    .select(&dates_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                region,
            });
        }
        Ok(events)
    }

    /// Details for a single event. Accepts a full URL or an event path/id.
    pub async fn get_event(&self, event_url: &str) -> Result<VlrEventDetail, ValError> {
        let full_url = abs(event_url);
        let doc = self.load(&full_url).await?;
        let header_sel = sel(".event-header, .wf-card.mod-event.mod-header");
        let header = doc.select(&header_sel).next();

        let title_sel = sel(".event-desc-title-text, h1");
        let img_sel = sel("img");
        let desc_item_sel = sel(".event-desc-item-value");
        let team_sel = sel(".event-team");
        let team_name_sel = sel(".event-team-name");
        let a_sel = sel("a");

        let mut teams = Vec::new();
        for t in doc.select(&team_sel) {
            let name = t
                .select(&team_name_sel)
                .next()
                .map(|e| clean(&text(&e)))
                .unwrap_or_default();
            if name.is_empty() {
                continue;
            }
            teams.push(VlrEventTeam {
                team_name: name,
                team_logo: t
                    .select(&img_sel)
                    .next()
                    .and_then(|e| attr(&e, "src"))
                    .map(fix_protocol)
                    .unwrap_or_default(),
                team_url: t
                    .select(&a_sel)
                    .next()
                    .and_then(|e| attr(&e, "href"))
                    .map(abs)
                    .unwrap_or_default(),
            });
        }

        let desc_items: Vec<ElementRef> = header
            .map(|h| h.select(&desc_item_sel).collect())
            .unwrap_or_default();

        Ok(VlrEventDetail {
            event_name: header
                .and_then(|h| h.select(&title_sel).next())
                .map(|e| clean(&text(&e)))
                .unwrap_or_default(),
            event_url: full_url,
            event_logo: header
                .and_then(|h| h.select(&img_sel).next())
                .and_then(|e| attr(&e, "src"))
                .map(fix_protocol)
                .unwrap_or_default(),
            dates: desc_items
                .first()
                .map(|e| clean(&text(e)))
                .unwrap_or_default(),
            prize_pool: desc_items
                .get(1)
                .map(|e| clean(&text(e)))
                .unwrap_or_default(),
            location: desc_items
                .get(2)
                .map(|e| clean(&text(e)))
                .unwrap_or_default(),
            teams,
        })
    }

    /// Upcoming matches from `/matches`.
    pub async fn get_upcoming_matches(&self) -> Result<Vec<VlrMatchPreview>, ValError> {
        self.scrape_match_list(&format!("{BASE_URL}/matches")).await
    }

    /// Completed matches from `/matches/results`.
    pub async fn get_match_results(&self) -> Result<Vec<VlrMatchPreview>, ValError> {
        self.scrape_match_list(&format!("{BASE_URL}/matches/results"))
            .await
    }

    async fn scrape_match_list(&self, url: &str) -> Result<Vec<VlrMatchPreview>, ValError> {
        let doc = self.load(url).await?;
        let match_sel = sel("a.match-item");
        let team_sel = sel(".match-item-vs-team");
        let score_sel = sel(".match-item-vs-team-score");
        let name_sel = sel(".match-item-vs-team-name .text-of");
        let event_sel = sel(".match-item-event");
        let series_sel = sel(".match-item-event-series");
        let time_sel = sel(".match-item-time");
        let eta_sel = sel(".ml-eta");
        let status_sel = sel(".ml-status");

        let mut matches = Vec::new();
        for m in doc.select(&match_sel) {
            let teams: Vec<ElementRef> = m.select(&team_sel).collect();
            let scores: Vec<ElementRef> = m.select(&score_sel).collect();

            let team_one_score = scores
                .first()
                .map(|e| clean(&text(e)))
                .filter(|s| !s.is_empty());
            let team_two_score = scores
                .get(1)
                .map(|e| clean(&text(e)))
                .filter(|s| !s.is_empty());
            let eta = m
                .select(&eta_sel)
                .next()
                .map(|e| clean(&text(&e)))
                .filter(|s| !s.is_empty());

            matches.push(VlrMatchPreview {
                team_one_name: teams
                    .first()
                    .and_then(|t| t.select(&name_sel).next())
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                team_two_name: teams
                    .get(1)
                    .and_then(|t| t.select(&name_sel).next())
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                team_one_score,
                team_two_score,
                match_url: attr(&m, "href").map(abs).unwrap_or_default(),
                event_name: m
                    .select(&event_sel)
                    .next()
                    .map(|e| clean(&direct_text(&e)))
                    .unwrap_or_default(),
                event_series: m
                    .select(&series_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                match_time: m
                    .select(&time_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
                eta,
                status: m
                    .select(&status_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default(),
            });
        }
        Ok(matches)
    }

    /// Details for a single match, including a per-map breakdown of player stats. Accepts a full
    /// URL or a match path/id.
    pub async fn get_match(&self, match_url: &str) -> Result<VlrMatchDetail, ValError> {
        let full_url = abs(match_url);
        let doc = self.load(&full_url).await?;
        let header_sel = sel(".match-header");
        let Some(header) = doc.select(&header_sel).next() else {
            return Err(ValError::Other(format!(
                "match header not found at {full_url}"
            )));
        };

        let team_name_sel = sel(".match-header-link-name .wf-title-med");
        let team_names: Vec<ElementRef> = header.select(&team_name_sel).collect();
        let team_one_name = team_names
            .first()
            .map(|e| clean(&text(e)))
            .unwrap_or_default();
        let team_two_name = team_names
            .get(1)
            .map(|e| clean(&text(e)))
            .unwrap_or_default();

        let score_container_sel = sel(".match-header-vs-score .js-spoiler");
        let score_span_sel = sel("span:not(.match-header-vs-score-colon)");
        let scores: Vec<ElementRef> = header
            .select(&score_container_sel)
            .next()
            .map(|c| c.select(&score_span_sel).collect())
            .unwrap_or_default();

        let event_container_sel = sel(".match-header-event");
        let event_series_sel = sel(".match-header-event-series");
        // Event name is the event block minus the trailing series label — `scraper` has no
        // element removal, so build the text from every child node except the series subtree.
        let event_name = header
            .select(&event_container_sel)
            .next()
            .map(|e| clean(&text_excluding(&e, &event_series_sel)))
            .unwrap_or_default();

        // Build a game-id -> map name lookup from the map nav ("1 Haven" -> "Haven").
        let nav_sel = sel(".vm-stats-gamesnav-item");
        let leading_digits = regex_like_strip_leading_number;
        let mut map_names: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        for nav in doc.select(&nav_sel) {
            let id = clean(attr(&nav, "data-game-id").unwrap_or_default());
            let label = leading_digits(&clean(&text(&nav)));
            if !id.is_empty() {
                map_names.insert(id, label);
            }
        }

        let game_sel = sel(".vm-stats-game");
        let header_score_sel = sel(".vm-stats-game-header .score");
        let picked_sel = sel(".vm-stats-game-header .picked");
        let row_sel = sel("table tbody tr");

        let mut maps = Vec::new();
        for game in doc.select(&game_sel) {
            let game_id = clean(attr(&game, "data-game-id").unwrap_or_default());
            if game_id.is_empty() || game_id == "all" {
                continue; // skip the aggregated "All Maps" pane
            }

            let game_scores: Vec<ElementRef> = game.select(&header_score_sel).collect();

            let mut players = Vec::new();
            for row in game.select(&row_sel) {
                if let Some(player) = parse_match_player_row(&row) {
                    players.push(player);
                }
            }

            // The `.picked` marker carries `mod-1` (team one) or `mod-2` (team two).
            let picked_by = match game.select(&picked_sel).next() {
                Some(p) if has_class(&p, "mod-1") => team_one_name.clone(),
                Some(p) if has_class(&p, "mod-2") => team_two_name.clone(),
                _ => String::new(),
            };

            maps.push(VlrMatchMap {
                map_name: map_names.get(&game_id).cloned().unwrap_or_default(),
                team_one_score: game_scores
                    .first()
                    .map(|e| clean(&text(e)))
                    .unwrap_or_default(),
                team_two_score: game_scores
                    .get(1)
                    .map(|e| clean(&text(e)))
                    .unwrap_or_default(),
                picked_by,
                rounds: parse_rounds(&game, &team_one_name, &team_two_name),
                players,
            });
        }

        let event_logo_sel = sel(".match-header-event img");
        let team_one_logo_sel = sel(".match-header-link.mod-1 img");
        let team_two_logo_sel = sel(".match-header-link.mod-2 img");
        let date_sel = sel(".match-header-date");

        Ok(VlrMatchDetail {
            event_name,
            event_series: header
                .select(&event_series_sel)
                .next()
                .map(|e| clean(&text(&e)))
                .unwrap_or_default(),
            event_logo: header
                .select(&event_logo_sel)
                .next()
                .and_then(|e| attr(&e, "src"))
                .map(fix_protocol)
                .unwrap_or_default(),
            match_url: full_url,
            date: header
                .select(&date_sel)
                .next()
                .map(|e| clean(&text(&e)))
                .unwrap_or_default(),
            team_one_name,
            team_one_logo: header
                .select(&team_one_logo_sel)
                .next()
                .and_then(|e| attr(&e, "src"))
                .map(fix_protocol)
                .unwrap_or_default(),
            team_one_score: scores.first().map(|e| clean(&text(e))).unwrap_or_default(),
            team_two_name,
            team_two_logo: header
                .select(&team_two_logo_sel)
                .next()
                .and_then(|e| attr(&e, "src"))
                .map(fix_protocol)
                .unwrap_or_default(),
            team_two_score: scores.get(1).map(|e| clean(&text(e))).unwrap_or_default(),
            maps,
        })
    }
}

/// Strips a leading `"\d+\s*"` prefix (e.g. `"1 Haven"` -> `"Haven"`).
fn regex_like_strip_leading_number(s: &str) -> String {
    let trimmed = s.trim_start();
    let digits_end = trimmed
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(trimmed.len());
    trimmed[digits_end..].trim_start().to_string()
}

/// All of `el`'s descendant text except text under any descendant matching `exclude`.
fn text_excluding(el: &ElementRef, exclude: &Selector) -> String {
    let excluded: std::collections::HashSet<ego_tree::NodeId> =
        el.select(exclude).map(|e| e.id()).collect();
    let mut out = String::new();
    collect_text_excluding(*el, &excluded, &mut out);
    out
}

fn collect_text_excluding(
    el: ElementRef,
    excluded: &std::collections::HashSet<ego_tree::NodeId>,
    out: &mut String,
) {
    for child in el.children() {
        if excluded.contains(&child.id()) {
            continue;
        }
        if let Some(text_node) = child.value().as_text() {
            out.push_str(text_node);
        } else if let Some(child_el) = ElementRef::wrap(child) {
            collect_text_excluding(child_el, excluded, out);
        }
    }
}

fn parse_rounds(game: &ElementRef, team_one: &str, team_two: &str) -> Vec<VlrRound> {
    let col_sel = sel(".vlr-rounds-row-col");
    let num_sel = sel(".rnd-num");
    let sq_sel = sel(".rnd-sq");
    let img_sel = sel("img");

    let mut rounds = Vec::new();
    for col in game.select(&col_sel) {
        let num = clean(
            &col.select(&num_sel)
                .next()
                .map(|e| text(&e))
                .unwrap_or_default(),
        );
        if num.is_empty() {
            continue; // the leading column is a team-label spacer, not a round
        }

        let sqs: Vec<ElementRef> = col.select(&sq_sel).collect();
        let team_one_won = sqs
            .first()
            .map(|e| has_class(e, "mod-win"))
            .unwrap_or(false);
        let win_el = if team_one_won {
            sqs.first()
        } else if sqs.get(1).map(|e| has_class(e, "mod-win")).unwrap_or(false) {
            sqs.get(1)
        } else {
            None
        };
        let Some(win_el) = win_el else { continue }; // round not played yet

        let file = win_el
            .select(&img_sel)
            .next()
            .and_then(|e| attr(&e, "src"))
            .unwrap_or("")
            .rsplit('/')
            .next()
            .map(|f| f.split('.').next().unwrap_or(f))
            .unwrap_or("")
            .to_string();

        let round_num: i64 = num.parse().unwrap_or(0);
        rounds.push(VlrRound {
            round: round_num,
            winner: if team_one_won {
                team_one.to_string()
            } else {
                team_two.to_string()
            },
            side: if has_class(win_el, "mod-t") {
                "attack".to_string()
            } else if has_class(win_el, "mod-ct") {
                "defend".to_string()
            } else {
                String::new()
            },
            win_type: if file == "boom" {
                "bomb".to_string()
            } else {
                file
            }, // elim | bomb | defuse | time
        });
    }
    rounds
}

fn parse_match_player_row(row: &ElementRef) -> Option<VlrMatchPlayer> {
    let text_of_sel = sel(".text-of");
    let player_name = clean(
        &row.select(&text_of_sel)
            .next()
            .map(|e| text(&e))
            .unwrap_or_default(),
    );
    if player_name.is_empty() {
        return None;
    }

    let td_sel = sel("td");
    let mod_both_sel = sel(".mod-both");
    let a_sel = sel("a");
    let ge_text_light_sel = sel(".ge-text-light");
    let agent_img_sel = sel("td.mod-agents img");

    let cells: Vec<ElementRef> = row.select(&td_sel).collect();
    // Each stat cell holds .mod-both (overall), .mod-t (attack), and .mod-ct (defend); take overall.
    let stat = |n: usize| -> String {
        cells
            .get(n)
            .map(|c| {
                let overall = c
                    .select(&mod_both_sel)
                    .next()
                    .map(|e| clean(&text(&e)))
                    .unwrap_or_default();
                if !overall.is_empty() {
                    overall
                } else {
                    clean(&text(c))
                }
            })
            .unwrap_or_default()
    };

    let agent = row
        .select(&agent_img_sel)
        .next()
        .and_then(|e| attr(&e, "title").or_else(|| attr(&e, "alt")))
        .map(clean)
        .unwrap_or_default();

    Some(VlrMatchPlayer {
        player_name,
        player_link: row
            .select(&a_sel)
            .next()
            .and_then(|e| attr(&e, "href"))
            .map(abs)
            .unwrap_or_default(),
        team: row
            .select(&ge_text_light_sel)
            .next()
            .map(|e| clean(&text(&e)))
            .unwrap_or_default(),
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_collapses_whitespace() {
        assert_eq!(clean("  foo   bar\n baz "), "foo bar baz");
    }

    #[test]
    fn abs_prefixes_relative_paths() {
        assert_eq!(abs("/matches/123"), "https://www.vlr.gg/matches/123");
        assert_eq!(abs("https://example.com/x"), "https://example.com/x");
        assert_eq!(abs(""), "");
    }

    #[test]
    fn fix_protocol_handles_protocol_relative_urls() {
        assert_eq!(
            fix_protocol("//owcdn.net/img/x.png"),
            "https://owcdn.net/img/x.png"
        );
        assert_eq!(fix_protocol("/img/x.png"), "https://www.vlr.gg/img/x.png");
    }

    #[test]
    fn strip_flag_class_removes_flag_and_mod_prefix() {
        assert_eq!(strip_flag_class("flag mod-us"), "us");
    }

    #[test]
    fn strips_leading_round_number_label() {
        assert_eq!(regex_like_strip_leading_number("1 Haven"), "Haven");
        assert_eq!(regex_like_strip_leading_number("12  Ascent"), "Ascent");
    }

    #[test]
    fn parses_player_stat_row_from_fixture_html() {
        let html = r#"<table class="wf-table"><tbody><tr>
            <td><div class="ge-text-light">Sentinels</div></td>
            <td><a href="/player/1"><div class="text-of">TenZ</div></a></td>
            <td></td>
            <td>500</td>
            <td>1.35</td>
            <td>270</td>
            <td>1.2</td>
            <td>75%</td>
            <td>150</td>
            <td>0.9</td>
            <td>0.6</td>
            <td>0.2</td>
            <td>0.15</td>
            <td>30%</td>
            <td>50%</td>
        </tr></tbody></table>"#;
        let doc = Html::parse_document(html);
        let row_sel = sel("table.wf-table tbody tr");
        let row = doc.select(&row_sel).next().unwrap();
        let text_of_sel = sel(".text-of");
        let name = row.select(&text_of_sel).next().map(|e| clean(&text(&e)));
        assert_eq!(name.as_deref(), Some("TenZ"));
    }
}
