use super::Category;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const REFRESH_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_LIST_BYTES: u64 = 40 * 1024 * 1024;

pub struct ListSpec {
    pub name: &'static str,
    pub file: &'static str,
    pub url: &'static str,
    pub category: Category,
}

pub const LISTS: &[ListSpec] = &[
    ListSpec {
        name: "EasyList",
        file: "easylist.txt",
        url: "https://easylist.to/easylist/easylist.txt",
        category: Category::Ads,
    },
    ListSpec {
        name: "uBlock filters",
        file: "ublock-filters.txt",
        url: "https://ublockorigin.github.io/uAssets/filters/filters.txt",
        category: Category::Ads,
    },
    ListSpec {
        name: "EasyPrivacy",
        file: "easyprivacy.txt",
        url: "https://easylist.to/easylist/easyprivacy.txt",
        category: Category::Trackers,
    },
    ListSpec {
        name: "Peter Lowe's list",
        file: "peterlowe.txt",
        url: "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=adblockplus&showintro=0&mimetype=plaintext",
        category: Category::Trackers,
    },
    ListSpec {
        name: "uBlock badware",
        file: "ublock-badware.txt",
        url: "https://ublockorigin.github.io/uAssets/filters/badware.txt",
        category: Category::Malware,
    },
    ListSpec {
        name: "URLhaus malware",
        file: "urlhaus.txt",
        url: "https://malware-filter.gitlab.io/urlhaus-filter/urlhaus-filter-online.txt",
        category: Category::Malware,
    },
    ListSpec {
        name: "Phishing filter",
        file: "phishing.txt",
        url: "https://malware-filter.gitlab.io/phishing-filter/phishing-filter.txt",
        category: Category::Malware,
    },
    ListSpec {
        name: "ABPindo (Indonesia)",
        file: "abpindo.txt",
        url: "https://raw.githubusercontent.com/ABPindo/indonesianadblockrules/master/subscriptions/abpindo.txt",
        category: Category::Ads,
    },
    ListSpec {
        name: "uBlock privacy",
        file: "ublock-privacy.txt",
        url: "https://ublockorigin.github.io/uAssets/filters/privacy.txt",
        category: Category::Trackers,
    },
    ListSpec {
        name: "AdGuard tracking protection",
        file: "adguard-tracking.txt",
        url: "https://filters.adtidy.org/extension/ublock/filters/3_optimized.txt",
        category: Category::Trackers,
    },
    ListSpec {
        name: "uBlock unbreak",
        file: "ublock-unbreak.txt",
        url: "https://ublockorigin.github.io/uAssets/filters/unbreak.txt",
        category: Category::Ads,
    },
    ListSpec {
        name: "uBlock quick fixes",
        file: "ublock-quick-fixes.txt",
        url: "https://ublockorigin.github.io/uAssets/filters/quick-fixes.txt",
        category: Category::Ads,
    },
    ListSpec {
        name: "EasyList cookie notices",
        file: "easylist-cookies.txt",
        url: "https://secure.fanboy.co.nz/fanboy-cookiemonster_ubo.txt",
        category: Category::Ads,
    },
];

const FALLBACK_AD_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "adservice.google.com",
    "adnxs.com",
    "adsrvr.org",
    "criteo.com",
    "criteo.net",
    "outbrain.com",
    "taboola.com",
    "popads.net",
    "exoclick.com",
    "propellerads.com",
    "adcolony.com",
    "moatads.com",
    "rubiconproject.com",
    "pubmatic.com",
    "openx.net",
    "casalemedia.com",
];

const FALLBACK_TRACKER_DOMAINS: &[&str] = &[
    "google-analytics.com",
    "googletagmanager.com",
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
    "appsflyer.com",
    "branch.io",
];

pub fn fallback_rules(category: Category) -> String {
    let domains = match category {
        Category::Ads => FALLBACK_AD_DOMAINS,
        Category::Trackers => FALLBACK_TRACKER_DOMAINS,
        Category::Malware => &[],
    };
    let mut out: String = domains.iter().map(|d| format!("||{d}^\n")).collect();
    if category == Category::Trackers {
        out.push_str("/fbevents.js\n/gtm.js\n/ga.js\n/analytics.js\n");
    }
    out
}

pub fn filters_dir() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);
    base.join("GBrowser").join("filters")
}

/// One filter list with the modification time of its cached copy (None = not downloaded yet).
pub struct ListStatus {
    pub name: &'static str,
    pub category: &'static str,
    pub updated: Option<u64>,
}

pub fn list_status() -> Vec<ListStatus> {
    let dir = filters_dir();
    LISTS
        .iter()
        .map(|spec| ListStatus {
            name: spec.name,
            category: match spec.category {
                Category::Ads => "Ads",
                Category::Trackers => "Trackers",
                Category::Malware => "Malware",
            },
            updated: fs::metadata(dir.join(spec.file))
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_secs()),
        })
        .collect()
}

pub fn read_cached(dir: &Path, spec: &ListSpec) -> Option<String> {
    fs::read_to_string(dir.join(spec.file)).ok()
}

pub fn is_stale(dir: &Path, spec: &ListSpec) -> bool {
    let modified = fs::metadata(dir.join(spec.file)).and_then(|m| m.modified());
    match modified {
        Ok(t) => SystemTime::now()
            .duration_since(t)
            .map(|age| age >= REFRESH_INTERVAL)
            .unwrap_or(false),
        Err(_) => true,
    }
}

pub fn looks_like_filter_list(text: &str) -> bool {
    let head: String = text.chars().take(2048).collect();
    let lower = head.to_ascii_lowercase();
    !lower.contains("<html") && !lower.contains("<!doctype") && text.lines().count() > 5
}

pub fn download(dir: &Path, spec: &ListSpec) -> Result<(), String> {
    if !spec.url.starts_with("https://") {
        return Err(format!("{} must be fetched over https", spec.name));
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        // Applies to the initial request and to every redirect hop: no downgrade to http.
        .https_only(true)
        .build()
        .into();
    let mut response = agent
        .get(spec.url)
        .header("User-Agent", "GBrowser-FilterUpdater")
        .call()
        .map_err(|e| e.to_string())?;
    let mut text = String::new();
    response
        .body_mut()
        .as_reader()
        .take(MAX_LIST_BYTES)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if !looks_like_filter_list(&text) {
        return Err(format!("{} did not look like a filter list", spec.name));
    }
    let tmp = dir.join(format!("{}.tmp", spec.file));
    fs::write(&tmp, text).map_err(|e| e.to_string())?;
    fs::rename(&tmp, dir.join(spec.file)).map_err(|e| e.to_string())
}

pub fn load_site_exceptions(dir: &Path) -> Vec<String> {
    fs::read_to_string(dir.join("site_exceptions.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_site_exceptions(dir: &Path, sites: &[String]) {
    let _ = fs::create_dir_all(dir);
    if let Ok(json) = serde_json::to_string(sites) {
        let _ = fs::write(dir.join("site_exceptions.json"), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_list_urls_are_https() {
        assert!(LISTS.iter().all(|l| l.url.starts_with("https://")));
    }
}
