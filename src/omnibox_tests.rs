use super::*;
use std::time::Instant;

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
    let input = "https://example.com/page?id=42&utm_source=x&fbclid=abc&gbraid=9&ttclid=z&lang=en";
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
fn detects_idn_punycode_hosts() {
    assert!(is_suspicious_idn("xn--pple-43d.com"));
    assert!(is_suspicious_idn("login.xn--80ak6aa92e.example"));
    assert!(!is_suspicious_idn("github.com"));
}

#[test]
fn recognizes_internal_newtab() {
    assert!(is_internal_newtab("gbrowser://newtab"));
    assert!(is_internal_newtab(newtab_internal_url()));
    assert_eq!(resolve_input("", true, true), newtab_internal_url());
}

#[test]
fn strips_all_extended_tracker_params() {
    let u = "https://shop.example.com/item?p=1&msclkid=a&yclid=b&ttclid=c&igshid=d&mc_cid=e&_hsenc=f&wickedid=g&vero_id=h&rb_clickid=i&spm=j";
    assert_eq!(sanitize_navigation_url(u, true, true), Some("https://shop.example.com/item?p=1".into()));
}

#[test]
fn removes_query_entirely_when_only_trackers() {
    let u = "https://example.com/post?utm_source=x&fbclid=y";
    assert_eq!(sanitize_navigation_url(u, true, true), Some("https://example.com/post".into()));
}

#[test]
fn resolves_all_supported_bangs() {
    for (q, host) in [
        ("!g rust", "google.com"),
        ("!ddg rust", "duckduckgo.com"),
        ("!yt rust", "youtube.com"),
        ("!w rust", "wikipedia.org"),
        ("!so rust", "stackoverflow.com"),
        ("!maps jakarta", "google.com/maps"),
        ("!r rust", "reddit.com"),
    ] {
        assert!(resolve_input(q, true, true).contains(host), "{q}");
    }
}

#[test]
fn custom_search_engine_template_substitution() {
    let eng = crate::storage::SearchEngine::Custom("https://kagi.com/search?q={q}".into());
    assert_eq!(resolve_input_with_engine("rust lang", true, true, &eng), "https://kagi.com/search?q=rust+lang");
}

#[test]
fn preserves_local_file_and_ipv6_loopback() {
    assert_eq!(resolve_input("file:///C:/docs/a.html", true, true), "file:///C:/docs/a.html");
    assert_eq!(resolve_input("http://[::1]:8080/test", true, true), "http://[::1]:8080/test");
}

#[test]
fn preserves_domain_ports_and_paths() {
    assert_eq!(resolve_input("example.com:8443/app", true, true), "https://example.com:8443/app");
}

#[test]
fn idn_detector_handles_mixed_case_and_subdomains() {
    assert!(is_suspicious_idn("sub.XN--e1afmkfd.xn--p1ai"));
    assert!(!is_suspicious_idn("xnexample.com"));
}

#[test]
fn ignores_empty_bang_argument() {
    let out = resolve_input("!gh   ", true, true);
    assert!(out.contains("google.com/search"));
}

#[test]
fn bench_omnibox_resolve() {
    let start = Instant::now();
    for _ in 0..2000 {
        let _ = resolve_input("github.com/rust-lang/rust", true, true);
    }
    let ns = start.elapsed().as_nanos() / 2000;
    println!("bench_omnibox_resolve: {ns} ns/op");
    assert!(ns < 2_000_000);
}

#[test]
fn bench_tracker_strip() {
    let u = "https://example.com/a?utm_source=x&fbclid=1&gclid=2&msclkid=3&keep=yes";
    let start = Instant::now();
    for _ in 0..2000 {
        let _ = sanitize_navigation_url(u, true, true);
    }
    let ns = start.elapsed().as_nanos() / 2000;
    println!("bench_tracker_strip: {ns} ns/op");
    assert!(ns < 2_000_000);
}
