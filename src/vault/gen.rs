//! Password generator (OS CSPRNG, uniform selection by rejection sampling).
use super::secret::{random, Secret};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GenOpts {
    pub len: usize,
    pub lower: bool,
    pub upper: bool,
    pub digits: bool,
    pub symbols: bool,
    /// Drop look-alike characters (0/O, 1/l/I).
    pub unambiguous: bool,
}

impl Default for GenOpts {
    fn default() -> Self {
        Self { len: 20, lower: true, upper: true, digits: true, symbols: true, unambiguous: false }
    }
}

fn uniform(n: usize) -> usize {
    debug_assert!((1..=256).contains(&n));
    let limit = 256 - 256 % n;
    loop {
        let b = random::<1>()[0] as usize;
        if b < limit {
            return b % n;
        }
    }
}

fn classes(o: &GenOpts) -> Vec<Vec<char>> {
    let keep = |s: &str| -> Vec<char> {
        s.chars().filter(|c| !(o.unambiguous && "0O1lI|".contains(*c))).collect()
    };
    let mut v = Vec::new();
    if o.lower { v.push(keep("abcdefghijklmnopqrstuvwxyz")); }
    if o.upper { v.push(keep("ABCDEFGHIJKLMNOPQRSTUVWXYZ")); }
    if o.digits { v.push(keep("0123456789")); }
    if o.symbols { v.push(keep("!@#$%^&*()-_=+[]{};:,.?/")); }
    v
}

/// Returns `None` when no character class is selected. Length is clamped to 8..=128; every
/// selected class appears at least once.
pub fn generate(o: &GenOpts) -> Option<Secret> {
    let cls = classes(o);
    if cls.is_empty() {
        return None;
    }
    let len = o.len.clamp(8, 128);
    let all: Vec<char> = cls.iter().flatten().copied().collect();
    let mut out: Vec<char> = cls.iter().map(|c| c[uniform(c.len())]).collect();
    while out.len() < len {
        out.push(all[uniform(all.len())]);
    }
    for i in (1..out.len()).rev() {
        out.swap(i, uniform(i + 1));
    }
    Some(Secret::new(out.into_iter().collect::<String>()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn honours_length_and_classes() {
        let s = generate(&GenOpts::default()).unwrap();
        let t = s.expose();
        assert_eq!(t.chars().count(), 20);
        assert!(t.chars().any(|c| c.is_ascii_lowercase()));
        assert!(t.chars().any(|c| c.is_ascii_uppercase()));
        assert!(t.chars().any(|c| c.is_ascii_digit()));
        assert!(t.chars().any(|c| !c.is_ascii_alphanumeric()));
        let d = generate(&GenOpts { len: 12, lower: false, upper: false, symbols: false, ..Default::default() }).unwrap();
        assert!(d.expose().chars().all(|c| c.is_ascii_digit()));
        assert!(generate(&GenOpts { lower: false, upper: false, digits: false, symbols: false, ..Default::default() }).is_none());
    }

    #[test]
    fn unambiguous_and_distinct() {
        let o = GenOpts { unambiguous: true, len: 64, ..Default::default() };
        let a = generate(&o).unwrap();
        assert!(!a.expose().chars().any(|c| "0O1lI|".contains(c)));
        assert_ne!(a, generate(&o).unwrap());
    }
}
