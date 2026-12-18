use super::lists::{self, ListSpec, LISTS};
use super::hostset::HostSet;
use super::Category;
use adblock::lists::{ParseOptions, RuleTypes};
use adblock::request::Request;
use adblock::{Engine, FilterSet};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

const CACHE_FILE: &str = "engines.v1.cache";
const CACHE_MAGIC: &[u8; 8] = b"GBAD\x01\x00\x00\x00";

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
        let user_txt = super::user_rules::load_rules(dir);
        let any = LISTS.iter().any(|s: &ListSpec| dir.join(s.file).is_file())
            || !user_txt.trim().is_empty();
        if !any {
            return None;
        }
        let fp = cache_fingerprint(dir);
        if let Some(cached) = Self::from_cache_file(dir, &fp) {
            return Some(cached);
        }
        let collect = |cat: Category| {
            LISTS
                .iter()
                .filter(move |s: &&ListSpec| s.category == cat)
                .filter_map(|s| lists::read_cached(dir, s))
        };
        let mut custom_texts = Vec::new();
        for i in 1..=super::user_rules::load_custom_lists(dir).len() {
            if let Ok(t) = fs::read_to_string(dir.join(format!("custom-{i}.txt"))) {
                custom_texts.push(t);
            }
        }
        let fb = |cat: Category| std::iter::once(lists::fallback_rules(cat));
        let engines = Self::from_texts(
            collect(Category::Ads)
                .chain(fb(Category::Ads))
                .chain(custom_texts)
                .chain(std::iter::once(user_txt)),
            collect(Category::Trackers).chain(fb(Category::Trackers)),
            collect(Category::Malware),
        );
        engines.save_cache_file(dir, &fp);
        Some(engines)
    }

    pub fn to_cache_bytes(&self, fp: &[u8; 32]) -> Vec<u8> {
        let b1 = self.ads.serialize();
        let b2 = self.trackers.serialize();
        let b3 = self.malware.serialize();
        let b4 = self.trackers_set.to_bytes();
        let b5 = self.malware_set.to_bytes();
        let blobs = [&b1, &b2, &b3, &b4, &b5];
        let total = 8 + 32 + blobs.iter().map(|b| 4 + b.len()).sum::<usize>();
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(CACHE_MAGIC);
        out.extend_from_slice(fp);
        for b in blobs {
            out.extend_from_slice(&(b.len() as u32).to_le_bytes());
            out.extend_from_slice(b);
        }
        out
    }

    pub fn from_cache_bytes(data: &[u8], expected_fp: &[u8; 32]) -> Option<Self> {
        if data.len() < 40 || &data[..8] != CACHE_MAGIC || &data[8..40] != expected_fp {
            return None;
        }
        let mut pos = 40;
        let mut next_blob = || -> Option<&[u8]> {
            let len = u32::from_le_bytes(data.get(pos..pos + 4)?.try_into().ok()?) as usize;
            pos += 4;
            let slice = data.get(pos..pos.checked_add(len)?)?;
            pos += len;
            Some(slice)
        };
        let b1 = next_blob()?;
        let b2 = next_blob()?;
        let b3 = next_blob()?;
        let b4 = next_blob()?;
        let b5 = next_blob()?;
        if pos != data.len() {
            return None;
        }
        let mut ads = Engine::default();
        let mut trackers = Engine::default();
        let mut malware = Engine::default();
        ads.deserialize(b1).ok()?;
        trackers.deserialize(b2).ok()?;
        malware.deserialize(b3).ok()?;
        Some(Self {
            ads,
            trackers,
            malware,
            trackers_set: HostSet::from_bytes(b4)?,
            malware_set: HostSet::from_bytes(b5)?,
        })
    }

    fn from_cache_file(dir: &Path, fp: &[u8; 32]) -> Option<Self> {
        let bytes = fs::read(dir.join(CACHE_FILE)).ok()?;
        Self::from_cache_bytes(&bytes, fp)
    }

    fn save_cache_file(&self, dir: &Path, fp: &[u8; 32]) {
        let bytes = self.to_cache_bytes(fp);
        let tmp = dir.join(format!("{CACHE_FILE}.{}.tmp", std::process::id()));
        if fs::write(&tmp, bytes).is_ok() && fs::rename(&tmp, dir.join(CACHE_FILE)).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    }

    pub fn classify_with_third_party(
        &self,
        url: &str,
        source: &str,
        kind: &str,
    ) -> (Option<Category>, bool) {
        let Ok(request) = Request::new(url, source, kind, "GET") else {
            return (None, false);
        };
        let tp = request.is_third_party;
        let blocked = |e: &Engine| e.check_network_request(&request).should_block();
        let cat = if self.malware_set.matches(url, || tp) || blocked(&self.malware) {
            Some(Category::Malware)
        } else if self.trackers_set.matches(url, || tp) || blocked(&self.trackers) {
            Some(Category::Trackers)
        } else if blocked(&self.ads) {
            Some(Category::Ads)
        } else {
            None
        };
        (cat, tp)
    }

    #[allow(dead_code)]
    pub fn classify(&self, url: &str, source: &str, kind: &str) -> Option<Category> {
        self.classify_with_third_party(url, source, kind).0
    }

    pub fn cosmetic(&self, url: &str) -> adblock::cosmetic_filter_cache::UrlSpecificResources {
        self.ads.url_cosmetic_resources(url)
    }
}

pub fn cache_fingerprint(dir: &Path) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"gbrowser-adblock-cache-v1-0.13.6");
    h.update(lists::fallback_rules(Category::Ads).as_bytes());
    h.update(lists::fallback_rules(Category::Trackers).as_bytes());
    h.update(super::user_rules::load_rules(dir).as_bytes());
    for i in 1..=super::user_rules::load_custom_lists(dir).len() {
        let p = dir.join(format!("custom-{i}.txt"));
        if let Ok(meta) = fs::metadata(p) {
            h.update(meta.len().to_le_bytes());
        }
    }
    for spec in LISTS {
        h.update(spec.file.as_bytes());
        match fs::metadata(dir.join(spec.file)) {
            Ok(meta) => {
                h.update([1]);
                h.update(meta.len().to_le_bytes());
                let (secs, nanos) = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| (d.as_secs(), d.subsec_nanos()))
                    .unwrap_or((0, 0));
                h.update(secs.to_le_bytes());
                h.update(nanos.to_le_bytes());
            }
            Err(_) => h.update([0]),
        }
    }
    h.finalize().into()
}

#[cfg(test)]
pub fn is_third_party(url: &str, source: &str) -> bool {
    Request::new(url, source, "other", "GET")
        .map(|r| r.is_third_party)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Timing probe for the real cached lists: cargo test --release parse_time -- --ignored --nocapture
    #[test]
    #[ignore = "reads the real filter cache"]
    fn parse_time() {
        let t = std::time::Instant::now();
        let e = super::Engines::from_cache(&super::lists::filters_dir());
        println!("parsed={} in {:?}", e.is_some(), t.elapsed());
    }

    #[test]
    fn binary_cache_roundtrip_and_fingerprint_mismatch() {
        let e = Engines::fallback();
        let fp = [7u8; 32];
        let bytes = e.to_cache_bytes(&fp);
        let loaded = Engines::from_cache_bytes(&bytes, &fp).expect("cache should deserialize");
        assert_eq!(
            loaded.classify("https://ads.doubleclick.net/x.js", "https://example.com/", "script"),
            Some(Category::Ads)
        );
        assert_eq!(
            loaded.classify("https://www.google-analytics.com/ga.js", "https://example.com/", "script"),
            Some(Category::Trackers)
        );
        assert!(loaded.classify("https://www.rust-lang.org/", "https://www.rust-lang.org/", "document").is_none());

        let wrong_fp = [9u8; 32];
        assert!(Engines::from_cache_bytes(&bytes, &wrong_fp).is_none());
    }
}
