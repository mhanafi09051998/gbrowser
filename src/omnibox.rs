use std::net::IpAddr;
use url::Url;

pub const NEWTAB_DISPLAY: &str = "gbrowser://newtab";

const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "utm_id",
    "fbclid",
    "gclid",
    "dclid",
    "msclkid",
    "mc_eid",
    "yclid",
    "twclid",
    "igshid",
    "_hsenc",
    "_hsmi",
];

#[cfg(windows)]
pub fn newtab_internal_url() -> &'static str {
    "http://gbrowser.localhost/newtab"
}

#[cfg(not(windows))]
pub fn newtab_internal_url() -> &'static str {
    "gbrowser://localhost/newtab"
}

pub fn is_internal_newtab(raw_url: &str) -> bool {
    let trimmed = raw_url.trim().trim_end_matches('/');
    trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("about:blank")
        || trimmed.eq_ignore_ascii_case(NEWTAB_DISPLAY)
        || trimmed.eq_ignore_ascii_case("gbrowser://localhost/newtab")
        || trimmed.eq_ignore_ascii_case("http://gbrowser.localhost/newtab")
        || trimmed.eq_ignore_ascii_case("https://gbrowser.localhost/newtab")
}

pub fn display_url(raw_url: &str) -> String {
    if is_internal_newtab(raw_url) {
        String::new()
    } else {
        raw_url.to_string()
    }
}

pub fn is_local_or_private_host(host: &str) -> bool {
    let h = host
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();
    if h == "localhost" || h.ends_with(".localhost") || h.ends_with(".local") {
        return true;
    }
    if let Ok(ip) = h.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(v4) => {
                v4.is_loopback() || v4.is_private() || v4.is_link_local() || v4.is_unspecified()
            }
            IpAddr::V6(v6) => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
            }
        };
    }
    false
}

pub fn resolve_input(raw: &str, https_only: bool, strip_trackers: bool) -> String {
    resolve_input_with_engine(
        raw,
        https_only,
        strip_trackers,
        &crate::storage::SearchEngine::Google,
    )
}

pub fn resolve_input_with_engine(
    raw: &str,
    https_only: bool,
    strip_trackers: bool,
    engine: &crate::storage::SearchEngine,
) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || is_internal_newtab(trimmed) {
        return newtab_internal_url().to_string();
    }
    if trimmed.eq_ignore_ascii_case("about:blank") {
        return "about:blank".to_string();
    }
    if let Some(bang_url) = resolve_bang(trimmed) {
        return bang_url;
    }

    if let Ok(parsed) = Url::parse(trimmed) {
        if matches!(parsed.scheme(), "http" | "https") && parsed.host_str().is_some() {
            return apply_url_privacy(parsed, https_only, strip_trackers);
        }
        if matches!(parsed.scheme(), "file" | "data" | "blob") {
            return trimmed.to_string();
        }
    }

    if !trimmed.contains(char::is_whitespace) {
        let host_part = trimmed.split('/').next().unwrap_or(trimmed);
        let bare_host = if host_part.starts_with('[') {
            host_part
                .split(']')
                .next()
                .map(|s| format!("{s}]"))
                .unwrap_or_else(|| host_part.to_string())
        } else {
            host_part.split(':').next().unwrap_or(host_part).to_string()
        };

        if is_local_or_private_host(&bare_host) {
            if let Ok(parsed) = Url::parse(&format!("http://{trimmed}")) {
                return apply_url_privacy(parsed, https_only, strip_trackers);
            }
        }

        if looks_like_domain(&bare_host) {
            if let Ok(parsed) = Url::parse(&format!("https://{trimmed}")) {
                return apply_url_privacy(parsed, https_only, strip_trackers);
            }
        }
    }

    let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    engine.search_url(&encoded)
}

fn resolve_bang(trimmed: &str) -> Option<String> {
    let (bang, rest) = trimmed.split_once(char::is_whitespace)?;
    let q = rest.trim();
    if q.is_empty() {
        return None;
    }
    let enc: String = url::form_urlencoded::byte_serialize(q.as_bytes()).collect();
    let url = match bang.to_ascii_lowercase().as_str() {
        "!g" => format!("https://www.google.com/search?q={enc}"),
        "!ddg" => format!("https://duckduckgo.com/?q={enc}"),
        "!yt" => format!("https://www.youtube.com/results?search_query={enc}"),
        "!gh" => format!("https://github.com/search?q={enc}"),
        "!w" => format!("https://en.wikipedia.org/w/index.php?search={enc}"),
        "!so" => format!("https://stackoverflow.com/search?q={enc}"),
        "!maps" => format!("https://www.google.com/maps/search/{enc}"),
        "!r" => format!("https://www.reddit.com/search/?q={enc}"),
        _ => return None,
    };
    Some(url)
}

pub fn sanitize_navigation_url(
    raw_url: &str,
    https_only: bool,
    strip_trackers: bool,
) -> Option<String> {
    if is_internal_newtab(raw_url) {
        return None;
    }
    let parsed = Url::parse(raw_url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let cleaned = apply_url_privacy(parsed, https_only, strip_trackers);
    if cleaned != raw_url {
        Some(cleaned)
    } else {
        None
    }
}

fn apply_url_privacy(mut url: Url, https_only: bool, strip_trackers: bool) -> String {
    if https_only && url.scheme() == "http" {
        if let Some(host) = url.host_str() {
            if !is_local_or_private_host(host) {
                let _ = url.set_scheme("https");
            }
        }
    }

    if strip_trackers && url.query().is_some() {
        let kept: Vec<(String, String)> = url
            .query_pairs()
            .filter(|(k, _)| {
                let lower = k.to_ascii_lowercase();
                !TRACKING_PARAMS.contains(&lower.as_str())
            })
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();

        let original_count = url.query_pairs().count();
        if kept.len() != original_count {
            if kept.is_empty() {
                url.set_query(None);
            } else {
                let mut pairs = url.query_pairs_mut();
                pairs.clear();
                for (k, v) in kept {
                    pairs.append_pair(&k, &v);
                }
            }
        }
    }

    url.to_string()
}

fn looks_like_domain(host: &str) -> bool {
    let trimmed = host.trim_end_matches('.');
    if trimmed.is_empty() || !trimmed.contains('.') || trimmed.starts_with('.') {
        return false;
    }
    let parts: Vec<&str> = trimmed.split('.').collect();
    if parts.len() < 2 {
        return false;
    }
    let tld = parts.last().copied().unwrap_or("");
    if tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    parts.iter().all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_search_queries_to_google() {
        let out = resolve_input("rust webview2 tutorial", true, true);
        assert_eq!(
            out,
            "https://www.google.com/search?q=rust+webview2+tutorial"
        );
    }

    #[test]
    fn resolves_bangs_and_custom_engine() {
        assert_eq!(
            resolve_input("!gh webview2", true, true),
            "https://github.com/search?q=webview2"
        );
        assert_eq!(
            resolve_input_with_engine(
                "rust lang",
                true,
                true,
                &crate::storage::SearchEngine::DuckDuckGo
            ),
            "https://duckduckgo.com/?q=rust+lang"
        );
    }

    #[test]
    fn resolves_bare_domain_to_https() {
        assert_eq!(
            resolve_input("rust-lang.org", true, true),
            "https://rust-lang.org/"
        );
        assert_eq!(
            resolve_input("github.com/rust-lang/rust", true, true),
            "https://github.com/rust-lang/rust"
        );
    }

    #[test]
    fn preserves_http_for_localhost_and_private_ips() {
        assert_eq!(
            resolve_input("localhost:3000", true, true),
            "http://localhost:3000/"
        );
        assert_eq!(
            resolve_input("http://127.0.0.1:8080/api", true, true),
            "http://127.0.0.1:8080/api"
        );
        assert_eq!(
            resolve_input("http://192.168.1.10/status", true, true),
            "http://192.168.1.10/status"
        );
    }

    #[test]
    fn upgrades_public_http_when_https_only_enabled() {
        assert_eq!(
            resolve_input("http://example.com/docs", true, true),
            "https://example.com/docs"
        );
        assert_eq!(
            resolve_input("http://example.com/docs", false, true),
            "http://example.com/docs"
        );
    }

    #[test]
    fn strips_tracking_query_params_only() {
        let input = "https://example.com/page?id=42&utm_source=x&fbclid=abc&lang=en";
        assert_eq!(
            sanitize_navigation_url(input, true, true),
            Some("https://example.com/page?id=42&lang=en".to_string())
        );
        assert_eq!(
            sanitize_navigation_url("https://example.com/page?id=42", true, true),
            None
        );
    }

    #[test]
    fn recognizes_internal_newtab() {
        assert!(is_internal_newtab("gbrowser://newtab"));
        assert!(is_internal_newtab(newtab_internal_url()));
        assert_eq!(resolve_input("", true, true), newtab_internal_url());
    }
}
