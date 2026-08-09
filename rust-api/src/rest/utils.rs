//! Port of `src/utils/index.ts`.

use std::collections::HashMap;

/// Parses `Set-Cookie` header values into a name->value map. Port of `parseSetCookie`.
pub fn parse_set_cookie(set_cookie: &[String]) -> HashMap<String, String> {
    let mut cookies = HashMap::new();
    for cookie in set_cookie {
        if let Some(sep) = cookie.find('=') {
            let name = &cookie[..sep];
            let rest = &cookie[sep + 1..];
            let value = rest.find(';').map(|end| &rest[..end]).unwrap_or(rest);
            cookies.insert(name.to_string(), value.to_string());
        }
    }
    cookies
}

/// Extracts `access_token`/`id_token` from a redirect URI fragment/query. Port of
/// `extractTokensFromUri`.
pub fn extract_tokens_from_uri(uri: &str) -> (Option<String>, Option<String>) {
    let access_token = extract_param(uri, "access_token=");
    let id_token = extract_param(uri, "id_token=");
    (access_token, id_token)
}

fn extract_param(uri: &str, key: &str) -> Option<String> {
    let start = uri.find(key)? + key.len();
    let rest = &uri[start..];
    let end = rest.find(['&', '#']).unwrap_or(rest.len());
    Some(rest[..end].to_string())
}

/// Joins a cookie map into a `Cookie` header value. Port of `stringifyCookies`. Kept for API
/// completeness (mirrors a TS utility export) even though no namespace method currently needs it
/// internally — callers building a cookie map (e.g. from [`parse_set_cookie`]) can use this to
/// turn it back into a header value.
#[allow(dead_code)]
pub fn stringify_cookies(cookies: &HashMap<String, String>) -> String {
    cookies
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_tokens_from_uri() {
        let uri = "https://playvalorant.com/opt_in#access_token=abc.def-123_xyz&id_token=ghi.jkl&expires_in=3600";
        let (access, id) = extract_tokens_from_uri(uri);
        assert_eq!(access.as_deref(), Some("abc.def-123_xyz"));
        assert_eq!(id.as_deref(), Some("ghi.jkl"));
    }

    #[test]
    fn parses_set_cookie_pairs() {
        let cookies = vec![
            "ssid=abc123; Path=/; HttpOnly".to_string(),
            "csid=def456; Secure".to_string(),
        ];
        let parsed = parse_set_cookie(&cookies);
        assert_eq!(parsed.get("ssid").map(String::as_str), Some("abc123"));
        assert_eq!(parsed.get("csid").map(String::as_str), Some("def456"));
    }

    #[test]
    fn stringifies_cookies_map() {
        let mut cookies = HashMap::new();
        cookies.insert("a".to_string(), "1".to_string());
        assert_eq!(stringify_cookies(&cookies), "a=1");
    }
}
