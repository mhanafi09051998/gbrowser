//! Origin rules for capture and autofill. Origins always come from the browser's own
//! navigation URL, never from page-supplied data.
use url::{Host, Url};

fn is_local(host: &Host<&str>) -> bool {
    match host {
        Host::Domain(d) => *d == "localhost" || d.ends_with(".localhost"),
        Host::Ipv4(ip) => ip.is_loopback(),
        Host::Ipv6(ip) => ip.is_loopback(),
    }
}

/// Normalised `scheme://host[:port]` for HTTPS pages (and plain HTTP only on localhost).
pub fn origin_of(url: &str) -> Option<String> {
    let u = Url::parse(url).ok()?;
    let ok = match u.scheme() {
        "https" => true,
        "http" => u.host().as_ref().is_some_and(is_local),
        _ => false,
    };
    if !ok || !u.username().is_empty() || u.password().is_some() {
        return None;
    }
    u.host()?;
    Some(u.origin().ascii_serialization())
}

pub fn same_origin(a: &str, b: &str) -> bool {
    matches!((origin_of(a), origin_of(b)), (Some(x), Some(y)) if x == y)
}

/// Host part of an origin string, for display.
pub fn host_of(origin: &str) -> String {
    Url::parse(origin).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default()
}

/// True when the host uses punycode / non-ASCII labels, which can imitate another site.
pub fn is_lookalike(origin: &str) -> bool {
    let h = host_of(origin);
    !h.is_ascii() || h.split('.').any(|l| l.to_ascii_lowercase().starts_with("xn--"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_and_localhost_only() {
        assert_eq!(origin_of("https://Example.com/login?x=1").as_deref(), Some("https://example.com"));
        assert_eq!(origin_of("https://example.com:443/").as_deref(), Some("https://example.com"));
        assert_eq!(origin_of("https://example.com:8443/").as_deref(), Some("https://example.com:8443"));
        assert_eq!(origin_of("http://localhost:3000/a").as_deref(), Some("http://localhost:3000"));
        assert_eq!(origin_of("http://127.0.0.1/").as_deref(), Some("http://127.0.0.1"));
        for bad in ["http://example.com/", "ftp://example.com", "file:///c:/x", "about:blank", "javascript:1", "https://u:p@example.com/", "http://localhost.evil.com/", "", "gbrowser://newtab"] {
            assert_eq!(origin_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn exact_match_only() {
        assert!(same_origin("https://a.com/x", "https://a.com/y?z"));
        assert!(!same_origin("https://a.com", "https://www.a.com"));
        assert!(!same_origin("https://a.com", "https://a.com:444"));
        assert!(!same_origin("https://a.com", "http://localhost"));
        assert!(!same_origin("https://a.com.evil.io", "https://a.com"));
    }

    #[test]
    fn detects_lookalikes() {
        let o = origin_of("https://аpple.com/").unwrap();
        assert!(o.contains("xn--") && is_lookalike(&o));
        assert!(!is_lookalike("https://apple.com"));
    }
}
