use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use url::Url;

const BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "adservice.google.com",
    "adnxs.com",
    "adsrvr.org",
    "criteo.com",
    "criteo.net",
    "outbrain.com",
    "taboola.com",
    "scorecardresearch.com",
    "quantserve.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.io",
    "amplitude.com",
    "connect.facebook.net",
    "pixel.facebook.com",
    "analytics.tiktok.com",
    "ads-twitter.com",
    "static.ads-twitter.com",
    "bat.bing.com",
    "popads.net",
    "exoclick.com",
    "propellerads.com",
    "adcolony.com",
    "appsflyer.com",
    "branch.io",
    "moatads.com",
    "rubiconproject.com",
    "pubmatic.com",
    "openx.net",
    "casalemedia.com",
];

const BLOCKED_PATH_SUFFIXES: &[&str] = &[
    "/fbevents.js",
    "/gtm.js",
    "/ga.js",
    "/analytics.js",
];

pub struct PrivacyEngine {
    block_ads_trackers: AtomicBool,
    https_only: AtomicBool,
    blocked_count: AtomicU64,
}

impl PrivacyEngine {
    pub fn new(block_ads_trackers: bool, https_only: bool) -> Self {
        Self {
            block_ads_trackers: AtomicBool::new(block_ads_trackers),
            https_only: AtomicBool::new(https_only),
            blocked_count: AtomicU64::new(0),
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

    pub fn blocked_count(&self) -> u64 {
        self.blocked_count.load(Ordering::Relaxed)
    }

    pub fn should_block_url(&self, raw_url: &str) -> bool {
        if !self.block_ads_trackers() {
            return false;
        }
        let Ok(parsed) = Url::parse(raw_url) else {
            return false;
        };
        if !matches!(parsed.scheme(), "http" | "https") {
            return false;
        }
        if let Some(host) = parsed.host_str() {
            let lower = host.to_ascii_lowercase();
            if BLOCKED_DOMAINS
                .iter()
                .any(|d| lower == *d || lower.ends_with(&format!(".{d}")))
            {
                return true;
            }
        }
        let path = parsed.path().to_ascii_lowercase();
        BLOCKED_PATH_SUFFIXES
            .iter()
            .any(|suffix| path.ends_with(suffix))
    }

    pub fn check_and_record_block(&self, raw_url: &str) -> bool {
        if self.should_block_url(raw_url) {
            self.blocked_count.fetch_add(1, Ordering::Relaxed);
            true
        } else {
            false
        }
    }
}

pub fn content_init_script() -> &'static str {
    r#"
    (function() {
      try {
        Object.defineProperty(navigator, 'globalPrivacyControl', {
          get: function() { return true; },
          configurable: true
        });
        Object.defineProperty(navigator, 'doNotTrack', {
          get: function() { return '1'; },
          configurable: true
        });
      } catch (_) {}
    })();
    "#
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
        assert!(engine.should_block_url("https://cdn.example.org/scripts/fbevents.js"));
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
}
