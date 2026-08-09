//! Port of `src/xmpp/helpers/parsers.ts`.

/// A parsed JID (https://datatracker.ietf.org/doc/html/rfc7622#section-3.2).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Jid {
    pub local: Option<String>,
    pub domain: Option<String>,
    pub resource: Option<String>,
}

/// Port of `parseJid`. Returns `None` for an empty input, matching TS's `undefined` return.
pub fn parse_jid(jid: &str) -> Option<Jid> {
    if jid.is_empty() {
        return None;
    }
    let (rest_of_jid, resource) = match jid.split_once('/') {
        Some((rest, res)) => (rest, Some(res.to_string())),
        None => (jid, None),
    };

    let (local, domain) = match rest_of_jid.split_once('@') {
        Some((local, domain)) => (Some(local.to_string()), domain.to_string()),
        None => (None, rest_of_jid.to_string()),
    };

    Some(Jid {
        local,
        domain: Some(domain),
        resource,
    })
}

/// Port of `parseLastOnline`: parses a `YYYY-MM-DD HH:MM:SS.mmm`-ish space-separated date string
/// (as sent by Riot's chat servers) into a UTC unix millisecond timestamp. Returns `None` on a
/// malformed string, matching TS's thrown `Invalid date string format` being surfaced as an error
/// to the caller (callers here should treat `None` the same way).
pub fn parse_last_online(date_string: &str) -> Option<i64> {
    let mut parts = date_string.split_whitespace();
    let date = parts.next()?;
    let time = parts.next()?;

    let mut date_parts = date.trim().split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: i64 = date_parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let day: i64 = date_parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);

    let normalized_time = time.trim().replace('.', ":");
    let mut time_parts = normalized_time.split(':');
    let hour: i64 = time_parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let min: i64 = time_parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let sec: i64 = time_parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let ms: i64 = time_parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    Some(
        days_from_civil(year, month, day) * 86_400_000
            + hour * 3_600_000
            + min * 60_000
            + sec * 1000
            + ms,
    )
}

/// Howard Hinnant's `days_from_civil` algorithm — days since the Unix epoch for a Gregorian date,
/// used to build a UTC millisecond timestamp without pulling in a full datetime crate for one
/// conversion.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bare_domain_jid() {
        let jid = parse_jid("euw1.pvp.net").unwrap();
        assert_eq!(jid.local, None);
        assert_eq!(jid.domain.as_deref(), Some("euw1.pvp.net"));
        assert_eq!(jid.resource, None);
    }

    #[test]
    fn parses_full_jid_with_resource() {
        let jid = parse_jid("abc-def@euw1.pvp.net/RC-1234").unwrap();
        assert_eq!(jid.local.as_deref(), Some("abc-def"));
        assert_eq!(jid.domain.as_deref(), Some("euw1.pvp.net"));
        assert_eq!(jid.resource.as_deref(), Some("RC-1234"));
    }

    #[test]
    fn returns_none_for_empty_jid() {
        assert!(parse_jid("").is_none());
    }

    #[test]
    fn parses_last_online_to_unix_millis() {
        let ms = parse_last_online("1970-01-01 00.00.00.000").unwrap();
        assert_eq!(ms, 0);
    }
}
