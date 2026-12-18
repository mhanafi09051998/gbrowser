//! Password strength and reuse audit over unlocked vault entries.
use crate::vault::model::Entry;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HealthSummary {
    pub total: usize,
    pub weak: usize,
    pub reused: usize,
}

pub fn audit(entries: &[Entry]) -> HealthSummary {
    let mut hashes: HashMap<[u8; 32], usize> = HashMap::with_capacity(entries.len());
    let mut weak = 0usize;
    for e in entries {
        let pw = e.password.expose();
        if pw.chars().count() < 10 {
            weak += 1;
        }
        let d: [u8; 32] = Sha256::digest(pw.as_bytes()).into();
        *hashes.entry(d).or_insert(0) += 1;
    }
    let reused: usize = hashes.values().filter(|&&c| c > 1).sum();
    HealthSummary {
        total: entries.len(),
        weak,
        reused,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::Secret;

    fn mk(id: &str, pw: &str) -> Entry {
        Entry {
            id: id.into(),
            origin: "https://example.com".into(),
            username: "u".into(),
            password: Secret::new(pw),
            note: Secret::default(),
            created: 1,
            updated: 1,
            totp: None,
        }
    }

    #[test]
    fn flags_weak_and_reused_passwords() {
        let items = vec![
            mk("1", "short"),
            mk("2", "correct-horse-battery-staple"),
            mk("3", "correct-horse-battery-staple"),
        ];
        let s = audit(&items);
        assert_eq!(s.total, 3);
        assert_eq!(s.weak, 1);
        assert_eq!(s.reused, 2);
    }
}
