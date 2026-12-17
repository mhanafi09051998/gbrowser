//! Brute-force throttle for PIN / recovery-code attempts. Pure logic with an injected clock;
//! persistence lives in `store`. The counter is written *before* an attempt is verified, so
//! killing the process mid-attempt does not give a free guess.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Lockout {
    pub failures: u32,
    /// Unix seconds until which attempts are refused.
    pub until: u64,
}

/// Failures allowed before any delay.
pub const FREE_TRIES: u32 = 5;
pub const MAX_DELAY: u64 = 15 * 60;

/// Delay applied after the `failures`-th consecutive wrong attempt.
/// 5 -> 30 s, 6 -> 60 s, 7 -> 120 s, 8 -> 240 s, 9 -> 480 s, 10+ -> 15 min.
pub fn delay_for(failures: u32) -> u64 {
    if failures < FREE_TRIES {
        0
    } else if failures >= 10 {
        MAX_DELAY
    } else {
        30u64 << (failures - FREE_TRIES)
    }
}

impl Lockout {
    /// Seconds still to wait at `now`, if locked.
    pub fn wait_secs(&self, now: u64) -> Option<u64> {
        self.until.checked_sub(now).filter(|s| *s > 0)
    }

    /// Records one attempt that is about to be verified (counts as a failure until cleared).
    pub fn begin_attempt(&mut self, now: u64) {
        self.failures = self.failures.saturating_add(1);
        self.until = now + delay_for(self.failures);
    }

    pub fn succeeded(&mut self) {
        *self = Lockout { failures: 0, until: 0 };
    }

    /// Wrong tries left before the first delay kicks in (0 once throttled).
    pub fn free_left(&self) -> u32 {
        FREE_TRIES.saturating_sub(self.failures)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_escalates() {
        let d: Vec<u64> = (0..=12).map(delay_for).collect();
        assert_eq!(d, [0, 0, 0, 0, 0, 30, 60, 120, 240, 480, 900, 900, 900]);
    }

    #[test]
    fn lockout_with_injected_clock() {
        let mut l = Lockout::default();
        for _ in 0..4 {
            l.begin_attempt(1000);
            assert_eq!(l.wait_secs(1000), None);
        }
        l.begin_attempt(1000); // 5th wrong try
        assert_eq!(l.wait_secs(1000), Some(30));
        assert_eq!(l.wait_secs(1029), Some(1));
        assert_eq!(l.wait_secs(1030), None);
        l.begin_attempt(1030);
        assert_eq!(l.wait_secs(1030), Some(60));
        for _ in 0..4 {
            l.begin_attempt(2000);
        }
        assert_eq!(l.failures, 10);
        assert_eq!(l.wait_secs(2000), Some(900));
        l.succeeded();
        assert_eq!(l, Lockout::default());
    }

    #[test]
    fn survives_serialization() {
        let mut l = Lockout::default();
        for _ in 0..6 {
            l.begin_attempt(50);
        }
        let back: Lockout = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(back.wait_secs(50), Some(60));
    }
}
