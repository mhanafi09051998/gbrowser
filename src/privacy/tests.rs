use super::*;

#[test]
fn blocks_exact_and_subdomain_trackers() {
    let engine = PrivacyEngine::new(true, true);
    assert!(engine.should_block_url("https://doubleclick.net/pixel"));
    assert!(engine.should_block_url("https://stats.g.doubleclick.net/r/collect"));
    assert!(engine.should_block_url("https://www.google-analytics.com/g/collect"));
    assert!(engine
        .check_request("https://cdn.example.org/scripts/fbevents.js", "https://example.org/", "script")
        .is_some());
}

#[test]
fn allows_safe_domains_and_non_matching_suffixes() {
    let engine = PrivacyEngine::new(true, true);
    assert!(!engine.should_block_url("https://www.rust-lang.org/"));
    assert!(!engine.should_block_url("https://mygoogle-analytics.com/"));
    assert!(!engine.should_block_url("http://gbrowser.localhost/newtab"));
}

#[test]
fn respects_toggle_and_increments_counter() {
    let engine = PrivacyEngine::new(true, true);
    assert!(engine.check_and_record_block("https://ads.doubleclick.net/x"));
    assert_eq!(engine.blocked_count(), 1);

    engine.set_block_ads_trackers(false);
    assert!(!engine.check_and_record_block("https://ads.doubleclick.net/x"));
    assert_eq!(engine.blocked_count(), 1);
}

#[test]
fn counts_by_category() {
    let engine = PrivacyEngine::new(true, true);
    let page = "https://news.example.com/";
    assert_eq!(
        engine.check_request("https://ads.doubleclick.net/x.js", page, "script"),
        Some(Category::Ads)
    );
    assert_eq!(
        engine.check_request("https://www.google-analytics.com/ga.js", page, "script"),
        Some(Category::Trackers)
    );
    let c = engine.counts();
    assert_eq!((c.ads, c.trackers, c.malware), (1, 1, 0));
}

#[test]
fn per_site_exception_disables_blocking() {
    let engine = PrivacyEngine::new(true, true);
    let page = "https://news.example.com/";
    engine
        .allowed_sites
        .write()
        .unwrap()
        .insert("news.example.com".to_string());
    assert!(engine.site_allowed(page));
    assert!(engine
        .check_request("https://ads.doubleclick.net/x.js", page, "script")
        .is_none());
    assert!(engine.cosmetic_script(page).is_none());
}

#[test]
fn detects_third_party() {
    assert!(engine::is_third_party("https://cdn.tracker.net/a.js", "https://site.com/"));
    assert!(!engine::is_third_party("https://static.site.com/a.js", "https://www.site.com/"));
}

#[test]
fn inspect_request_single_pass_actions() {
    let engine = PrivacyEngine::new(true, true);
    let page = "https://news.example.com/";
    assert_eq!(
        engine.inspect_request("https://ads.doubleclick.net/x.js", page, "script", false),
        RequestAction::Block(Category::Ads)
    );
    assert_eq!(
        engine.inspect_request("https://cdn.other.com/app.js", page, "script", false),
        RequestAction::StripCookie
    );
    assert_eq!(
        engine.inspect_request("https://cdn.news.example.com/app.js", page, "script", false),
        RequestAction::Allow
    );
}

#[test]
fn bench_privacy_classify() {
    let engine = PrivacyEngine::new(true, true);
    let page = "https://news.example.com/";
    let start = std::time::Instant::now();
    for _ in 0..5000 {
        let _ = engine.inspect_request("https://ads.doubleclick.net/x.js", page, "script", false);
    }
    let ns = start.elapsed().as_nanos() / 5000;
    println!("bench_privacy_classify: {ns} ns/op");
    assert!(ns < 1_000_000);
}
