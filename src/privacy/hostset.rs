//! Compact blocklist for the bulk of hosts-style rules.
//!
//! Big lists (URLhaus, AdGuard tracking) are mostly `||domain^` and `||domain/path^` lines.
//! As adblock-engine rules they cost tens of MB of RAM; as 8-byte hashes they cost about 2 MB.
//! Anything more complex stays with the adblock engine.
use std::hash::{Hash, Hasher};

#[derive(Default)]
pub struct HostSet {
    hosts: Vec<u64>,
    /// `||host^$3p` rules: only blocked for third-party requests.
    hosts_3p: Vec<u64>,
    urls: Vec<u64>,
}

fn hash(s: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.to_ascii_lowercase().hash(&mut h);
    h.finish()
}

fn is_host(s: &str) -> bool {
    !s.is_empty()
        && s.contains('.')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'_')
}

/// ABP separator (`^`): anything except letters, digits and `_ - . %`.
fn is_separator(b: u8) -> bool {
    !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'%'))
}

enum Rule<'a> {
    Host(&'a str),
    Host3p(&'a str),
    Url(&'a str),
}

/// Recognises `host`, `||host^`, `||host^$all` and `||host/path^[$all]` lines.
fn parse(line: &str, plain_hosts: bool, url_rules: bool) -> Option<Rule<'_>> {
    let t = line.trim();
    if plain_hosts && is_host(t) {
        return Some(Rule::Host(t));
    }
    let body = t.strip_prefix("||")?;
    for tag in ["$3p", "$third-party"] {
        if let Some(h) = body.strip_suffix(tag).and_then(|b| b.strip_suffix('^')) {
            return is_host(h).then_some(Rule::Host3p(h));
        }
    }
    let body = body.strip_suffix("$all").unwrap_or(body);
    let body = body.strip_suffix('^')?;
    let (host, path) = match body.find('/') {
        Some(i) => (&body[..i], Some(&body[i..])),
        None => (body, None),
    };
    if !is_host(host) {
        return None;
    }
    match path {
        None => Some(Rule::Host(host)),
        Some(p) if url_rules && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"/._~%-".contains(&b)) => {
            Some(Rule::Url(body))
        }
        Some(_) => None,
    }
}

/// Cosmetic / scriptlet rules; the tracker and malware engines are network-only, so these
/// lines would be parsed and thrown away (the AdGuard list is mostly such lines).
fn is_cosmetic(t: &str) -> bool {
    ["##", "#@#", "#?#", "#$#", "#%#", "#@$#", "#@%#"].iter().any(|m| t.contains(m))
}

impl HostSet {
    /// Moves hashable lines of `text` into the set and returns the remaining network rules.
    pub fn absorb(&mut self, text: &str, plain_hosts: bool, url_rules: bool) -> String {
        let mut rest = String::new();
        for line in text.lines() {
            if is_cosmetic(line) {
                continue;
            }
            match parse(line, plain_hosts, url_rules) {
                Some(Rule::Host(h)) => self.hosts.push(hash(h)),
                Some(Rule::Host3p(h)) => self.hosts_3p.push(hash(h)),
                Some(Rule::Url(u)) => self.urls.push(hash(u)),
                None => {
                    rest.push_str(line);
                    rest.push('\n');
                }
            }
        }
        rest
    }

    pub fn finish(&mut self) {
        for v in [&mut self.hosts, &mut self.hosts_3p, &mut self.urls] {
            v.sort_unstable();
            v.dedup();
            v.shrink_to_fit();
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let total = 8 + 12 + (self.hosts.len() + self.hosts_3p.len() + self.urls.len()) * 8;
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(b"GBHS\x01\x00\x00\x00");
        for slice in [&self.hosts, &self.hosts_3p, &self.urls] {
            out.extend_from_slice(&(slice.len() as u32).to_le_bytes());
        }
        for slice in [&self.hosts, &self.hosts_3p, &self.urls] {
            for &v in slice {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        out
    }

    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        if data.len() < 20 || &data[..8] != b"GBHS\x01\x00\x00\x00" {
            return None;
        }
        let n1 = u32::from_le_bytes(data[8..12].try_into().ok()?) as usize;
        let n2 = u32::from_le_bytes(data[12..16].try_into().ok()?) as usize;
        let n3 = u32::from_le_bytes(data[16..20].try_into().ok()?) as usize;
        let expected = 20usize.checked_add(n1.checked_add(n2)?.checked_add(n3)?.checked_mul(8)?)?;
        if data.len() != expected {
            return None;
        }
        let mut pos = 20;
        let mut read_vec = |n: usize| -> Vec<u64> {
            let end = pos + n * 8;
            let (chunks, _) = data[pos..end].as_chunks::<8>();
            let v = chunks.iter().copied().map(u64::from_le_bytes).collect();
            pos = end;
            v
        };
        Some(Self {
            hosts: read_vec(n1),
            hosts_3p: read_vec(n2),
            urls: read_vec(n3),
        })
    }

    /// `third_party` is evaluated lazily: it is only needed when a `$3p` host rule exists.
    pub fn matches(&self, url: &str, third_party: impl Fn() -> bool) -> bool {
        if self.hosts.is_empty() && self.urls.is_empty() && self.hosts_3p.is_empty() {
            return false;
        }
        let Ok(parsed) = url::Url::parse(url) else {
            return false;
        };
        let Some(host) = parsed.host_str() else {
            return false;
        };
        let mut path = parsed.path().to_string();
        if let Some(q) = parsed.query() {
            path.push('?');
            path.push_str(q);
        }
        let mut cur = host;
        loop {
            let h = hash(cur);
            if self.hosts.binary_search(&h).is_ok()
                || self.url_hit(cur, &path)
                || (self.hosts_3p.binary_search(&h).is_ok() && third_party())
            {
                return true;
            }
            match cur.split_once('.') {
                Some((_, parent)) if parent.contains('.') => cur = parent,
                _ => return false,
            }
        }
    }

    fn url_hit(&self, host: &str, path: &str) -> bool {
        if self.urls.is_empty() {
            return false;
        }
        let bytes = path.as_bytes();
        (1..=bytes.len())
            .filter(|&j| j == bytes.len() || is_separator(bytes[j]))
            .any(|j| {
                let key = format!("{host}{}", &path[..j]);
                self.urls.binary_search(&hash(&key)).is_ok()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(text: &str, plain: bool, urls: bool) -> (HostSet, String) {
        let mut s = HostSet::default();
        let rest = s.absorb(text, plain, urls);
        s.finish();
        (s, rest)
    }

    #[test]
    fn hosts_and_url_rules_are_absorbed_and_others_kept() {
        let (s, rest) = set("! c\nevil.example\n||t.com^\n||m.io/a/b^$all\n||x.com^$script\n##.ad\n", true, true);
        assert_eq!((s.hosts.len(), s.urls.len()), (2, 1));
        assert!(rest.contains("$script") && !rest.contains("##.ad") && rest.contains("! c"));
    }

    #[test]
    fn host_rules_match_subdomains_not_siblings() {
        let (s, _) = set("evil.example\n||t.com^\n1.2.3.4\n", true, false);
        assert!(s.matches("https://cdn.evil.example/a", || false));
        assert!(s.matches("https://t.com/", || false));
        assert!(s.matches("http://1.2.3.4/x", || false));
        assert!(!s.matches("https://notevil.example/", || false));
        assert!(!s.matches("https://example/", || false));
    }

    #[test]
    fn url_rules_need_a_separator_after_the_path() {
        let (s, _) = set("||m.io/a/b^$all\n", false, true);
        assert!(s.matches("https://m.io/a/b", || false));
        assert!(s.matches("https://m.io/a/b?x=1", || false));
        assert!(s.matches("https://www.m.io/a/b/", || false));
        assert!(!s.matches("https://m.io/a/bc", || false));
        assert!(!s.matches("https://m.io/a", || false));
    }

    #[test]
    fn third_party_rules_need_a_third_party_request() {
        let (s, rest) = set("||ad.example^$3p\n", false, false);
        assert!(!rest.contains("ad.example"));
        assert!(!s.matches("https://ad.example/x", || false));
        assert!(s.matches("https://sub.ad.example/x", || true));
    }

    #[test]
    fn plain_hosts_ignored_when_disabled() {
        let (s, rest) = set("evil.example\n", false, false);
        assert!(!s.matches("https://evil.example/", || false));
        assert!(rest.contains("evil.example"));
    }

    #[test]
    fn binary_roundtrip_and_invalid_rejected() {
        let (s, _) = set("evil.example\n||t.com^\n||ad.example^$3p\n||m.io/a/b^$all\n", true, true);
        let bytes = s.to_bytes();
        let decoded = HostSet::from_bytes(&bytes).expect("valid hostset cache");
        assert!(decoded.matches("https://cdn.evil.example/x", || false));
        assert!(decoded.matches("https://sub.ad.example/x", || true));
        assert!(decoded.matches("https://m.io/a/b?k=1", || false));
        assert!(!decoded.matches("https://safe.example/", || false));
        assert!(HostSet::from_bytes(&bytes[..bytes.len() - 1]).is_none());
        assert!(HostSet::from_bytes(b"BAD").is_none());
    }
}
