pub mod cookie_policy;
mod cosmetic;
mod engine;
mod fingerprint;
mod hostset;
mod lists;
pub use lists::list_status;

use engine::Engines;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use url::Url;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Ads,
    Trackers,
    Malware,
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct ShieldCounts {
    pub ads: u64,
    pub trackers: u64,
    pub fingerprint: u64,
    pub malware: u64,
    pub cookies: u64,
}

pub struct PrivacyEngine {
    block_ads_trackers: AtomicBool,
    https_only: AtomicBool,
    engines: RwLock<Arc<Engines>>,
    ads: AtomicU64,
    trackers: AtomicU64,
    fingerprint: AtomicU64,
    malware: AtomicU64,
    cookies: AtomicU64,
    allowed_sites: RwLock<HashSet<String>>,
}

pub fn content_init_script() -> &'static str {
    fingerprint::init_script()
}

pub fn host_of(raw_url: &str) -> Option<String> {
    Url::parse(raw_url)
        .ok()?
        .host_str()
        .map(|h| h.trim_start_matches("www.").to_ascii_lowercase())
}

impl PrivacyEngine {
    pub fn new(block_ads_trackers: bool, https_only: bool) -> Self {
        Self {
            block_ads_trackers: AtomicBool::new(block_ads_trackers),
            https_only: AtomicBool::new(https_only),
            engines: RwLock::new(Arc::new(Engines::fallback())),
            ads: AtomicU64::new(0),
            trackers: AtomicU64::new(0),
            fingerprint: AtomicU64::new(0),
            malware: AtomicU64::new(0),
            cookies: AtomicU64::new(0),
            allowed_sites: RwLock::new(HashSet::new()),
        }
    }

    /// Loads saved site exceptions and starts the filter list updater thread.
    pub fn start_background(self: &Arc<Self>) {
        let dir = lists::filters_dir();
        if let Ok(mut sites) = self.allowed_sites.write() {
            sites.extend(lists::load_site_exceptions(&dir));
        }
        let this = Arc::clone(self);
        std::thread::spawn(move || this.update_loop(dir));
    }

    fn update_loop(&self, dir: std::path::PathBuf) {
        let reload = |this: &Self| {
            if let Some(engines) = Engines::from_cache(&dir) {
                if let Ok(mut slot) = this.engines.write() {
                    *slot = Arc::new(engines);
                }
            }
        };
        reload(self);
        loop {
            let mut changed = false;
            for spec in lists::LISTS {
                if lists::is_stale(&dir, spec) && lists::download(&dir, spec).is_ok() {
                    changed = true;
                }
            }
            if changed {
                reload(self);
            }
            std::thread::sleep(std::time::Duration::from_secs(60 * 60));
        }
    }

    pub fn block_ads_trackers(&self) -> bool {
        self.block_ads_trackers.load(Ordering::Relaxed)
    }

    pub fn set_block_ads_trackers(&self, enabled: bool) {
        self.block_ads_trackers.store(enabled, Ordering::Relaxed);
    }

    pub fn https_only(&self) -> bool {
        self.https_only.load(Ordering::Relaxed)
    }

    pub fn set_https_only(&self, enabled: bool) {
        self.https_only.store(enabled, Ordering::Relaxed);
    }

    pub fn counts(&self) -> ShieldCounts {
        ShieldCounts {
            ads: self.ads.load(Ordering::Relaxed),
            trackers: self.trackers.load(Ordering::Relaxed),
            fingerprint: self.fingerprint.load(Ordering::Relaxed),
            malware: self.malware.load(Ordering::Relaxed),
            cookies: self.cookies.load(Ordering::Relaxed),
        }
    }

    pub fn blocked_count(&self) -> u64 {
        let c = self.counts();
        c.ads + c.trackers + c.malware
    }

    /// True when shields are on globally and not disabled for the page's site.
    pub fn shields_active_for(&self, page_url: &str) -> bool {
        self.block_ads_trackers() && !self.site_allowed(page_url)
    }

    pub fn site_allowed(&self, page_url: &str) -> bool {
        let Some(host) = host_of(page_url) else {
            return false;
        };
        self.allowed_sites
            .read()
            .map(|s| s.contains(&host))
            .unwrap_or(false)
    }

    pub fn toggle_site(&self, page_url: &str) {
        let Some(host) = host_of(page_url) else {
            return;
        };
        let snapshot = {
            let Ok(mut sites) = self.allowed_sites.write() else {
                return;
            };
            if !sites.remove(&host) {
                sites.insert(host);
            }
            let mut v: Vec<String> = sites.iter().cloned().collect();
            v.sort();
            v
        };
        lists::save_site_exceptions(&lists::filters_dir(), &snapshot);
    }

    fn current(&self) -> Arc<Engines> {
        self.engines
            .read()
            .map(|e| Arc::clone(&e))
            .unwrap_or_else(|p| Arc::clone(&p.into_inner()))
    }

    fn record(&self, category: Category) {
        let counter = match category {
            Category::Ads => &self.ads,
            Category::Trackers => &self.trackers,
            Category::Malware => &self.malware,
        };
        counter.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_fingerprint(&self) {
        self.fingerprint.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_cookie_stripped(&self) {
        self.cookies.fetch_add(1, Ordering::Relaxed);
    }

    pub fn classify_request(&self, url: &str, source: &str, kind: &str) -> Option<Category> {
        if !self.shields_active_for(source) {
            return None;
        }
        let parsed = Url::parse(url).ok()?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return None;
        }
        self.current().classify(url, source, kind)
    }

    /// Checks a sub-resource request and updates the counters when it is blocked.
    pub fn check_request(&self, url: &str, source: &str, kind: &str) -> Option<Category> {
        let category = self.classify_request(url, source, kind)?;
        self.record(category);
        Some(category)
    }

    #[cfg(test)]
    pub fn should_block_url(&self, raw_url: &str) -> bool {
        self.classify_request(raw_url, raw_url, "document").is_some()
    }

    pub fn check_and_record_block(&self, raw_url: &str) -> bool {
        self.check_request(raw_url, raw_url, "document").is_some()
    }

    pub fn is_third_party(&self, url: &str, source: &str) -> bool {
        engine::is_third_party(url, source)
    }

    pub fn cosmetic_script(&self, page_url: &str) -> Option<String> {
        if !self.shields_active_for(page_url) {
            return None;
        }
        cosmetic::build_script(&self.current(), page_url)
    }
}

#[cfg(test)]
mod tests {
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
}
