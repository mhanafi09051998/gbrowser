use super::lists::{self, ListSpec, LISTS};
use super::Category;
use adblock::lists::{ParseOptions, RuleTypes};
use adblock::request::Request;
use adblock::{Engine, FilterSet};
use std::path::Path;

pub struct Engines {
    ads: Engine,
    trackers: Engine,
    malware: Engine,
}

fn build_one(texts: Vec<String>, rule_types: RuleTypes) -> Engine {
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
        ads: Vec<String>,
        trackers: Vec<String>,
        malware: Vec<String>,
    ) -> Self {
        Self {
            ads: build_one(ads, RuleTypes::All),
            trackers: build_one(trackers, RuleTypes::NetworkOnly),
            malware: build_one(malware, RuleTypes::NetworkOnly),
        }
    }

    pub fn fallback() -> Self {
        Self::from_texts(
            vec![lists::fallback_rules(Category::Ads)],
            vec![lists::fallback_rules(Category::Trackers)],
            Vec::new(),
        )
    }

    pub fn from_cache(dir: &Path) -> Option<Self> {
        let collect = |cat: Category| -> Vec<String> {
            LISTS
                .iter()
                .filter(|s: &&ListSpec| s.category == cat)
                .filter_map(|s| lists::read_cached(dir, s))
                .collect()
        };
        let (mut ads, mut trackers, malware) = (
            collect(Category::Ads),
            collect(Category::Trackers),
            collect(Category::Malware),
        );
        if ads.is_empty() && trackers.is_empty() && malware.is_empty() {
            return None;
        }
        ads.push(lists::fallback_rules(Category::Ads));
        trackers.push(lists::fallback_rules(Category::Trackers));
        Some(Self::from_texts(ads, trackers, malware))
    }

    pub fn classify(&self, url: &str, source: &str, kind: &str) -> Option<Category> {
        let request = Request::new(url, source, kind, "GET").ok()?;
        let blocked = |e: &Engine| e.check_network_request(&request).should_block();
        if blocked(&self.malware) {
            Some(Category::Malware)
        } else if blocked(&self.trackers) {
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
