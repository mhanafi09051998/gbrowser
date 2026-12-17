use super::lists::{self, ListSpec, LISTS};
use super::hostset::HostSet;
use super::Category;
use adblock::lists::{ParseOptions, RuleTypes};
use adblock::request::Request;
use adblock::{Engine, FilterSet};
use std::path::Path;

pub struct Engines {
    ads: Engine,
    trackers: Engine,
    malware: Engine,
    /// Bulk hosts-style rules kept as hashes (see `hostset`).
    trackers_set: HostSet,
    malware_set: HostSet,
}

/// Lists are parsed one at a time so only one list text is alive at once (the cached lists
/// total tens of MB of text; holding all of them doubled the peak memory).
fn build_one(texts: impl Iterator<Item = String>, rule_types: RuleTypes) -> Engine {
    let mut set = FilterSet::new(false);
    let opts = ParseOptions {
        rule_types,
        ..ParseOptions::default()
    };
    for text in texts {
        set.add_filter_list(text, opts);
    }
    Engine::new_with_filter_set(set)
}

impl Engines {
    pub fn from_texts(
        ads: impl Iterator<Item = String>,
        trackers: impl Iterator<Item = String>,
        malware: impl Iterator<Item = String>,
    ) -> Self {
        let (mut trackers_set, mut malware_set) = (HostSet::default(), HostSet::default());
        let trackers = trackers.map(|t| trackers_set.absorb(&t, false, false));
        let trackers_engine = build_one(trackers, RuleTypes::NetworkOnly);
        let malware = malware.map(|t| malware_set.absorb(&t, true, true));
        let malware_engine = build_one(malware, RuleTypes::NetworkOnly);
        trackers_set.finish();
        malware_set.finish();
        Self {
            ads: build_one(ads, RuleTypes::All),
            trackers: trackers_engine,
            malware: malware_engine,
            trackers_set,
            malware_set,
        }
    }

    pub fn fallback() -> Self {
        Self::from_texts(
            std::iter::once(lists::fallback_rules(Category::Ads)),
            std::iter::once(lists::fallback_rules(Category::Trackers)),
            std::iter::empty(),
        )
    }

    pub fn from_cache(dir: &Path) -> Option<Self> {
        let any = LISTS.iter().any(|s: &ListSpec| dir.join(s.file).is_file());
        if !any {
            return None;
        }
        let collect = |cat: Category| {
            LISTS
                .iter()
                .filter(move |s: &&ListSpec| s.category == cat)
                .filter_map(|s| lists::read_cached(dir, s))
        };
        let fb = |cat: Category| std::iter::once(lists::fallback_rules(cat));
        Some(Self::from_texts(
            collect(Category::Ads).chain(fb(Category::Ads)),
            collect(Category::Trackers).chain(fb(Category::Trackers)),
            collect(Category::Malware),
        ))
    }

    pub fn classify(&self, url: &str, source: &str, kind: &str) -> Option<Category> {
        let request = Request::new(url, source, kind, "GET").ok()?;
        let third_party = || is_third_party(url, source);
        let blocked = |e: &Engine| e.check_network_request(&request).should_block();
        if self.malware_set.matches(url, third_party) || blocked(&self.malware) {
            Some(Category::Malware)
        } else if self.trackers_set.matches(url, third_party) || blocked(&self.trackers) {
            Some(Category::Trackers)
        } else if blocked(&self.ads) {
            Some(Category::Ads)
        } else {
            None
        }
    }

    pub fn cosmetic(&self, url: &str) -> adblock::cosmetic_filter_cache::UrlSpecificResources {
        self.ads.url_cosmetic_resources(url)
    }
}

pub fn is_third_party(url: &str, source: &str) -> bool {
    Request::new(url, source, "other", "GET")
        .map(|r| r.is_third_party)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    /// Timing probe for the real cached lists: cargo test --release parse_time -- --ignored --nocapture
    #[test]
    #[ignore = "reads the real filter cache"]
    fn parse_time() {
        let t = std::time::Instant::now();
        let e = super::Engines::from_cache(&super::lists::filters_dir());
        println!("parsed={} in {:?}", e.is_some(), t.elapsed());
    }
}
