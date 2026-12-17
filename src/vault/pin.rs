//! Master PIN policy: at least 6 characters, and nothing trivially guessable.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinError {
    TooShort,
    TooWeak,
}

impl PinError {
    pub fn text(self) -> &'static str {
        match self {
            PinError::TooShort => "PIN must be at least 6 characters",
            PinError::TooWeak => "That PIN is too easy to guess (repeats, sequences, common PINs)",
        }
    }
}

const COMMON: &[&str] = &[
    "123456", "1234567", "12345678", "123456789", "1234567890", "654321", "000000", "111111",
    "123123", "112233", "121212", "159753", "147258369", "696969", "password", "passw0rd",
    "qwerty", "qwerty123", "qwertyuiop", "abcdef", "abc123", "letmein", "iloveyou", "admin123",
    "000001", "123321", "666666", "888888", "999999", "555555", "222222", "333333", "444444",
    "777777", "101010", "202020", "123654", "987654", "987654321", "010203", "112358",
];

pub fn validate_pin(pin: &str) -> Result<(), PinError> {
    let chars: Vec<char> = pin.chars().collect();
    if chars.len() < 6 {
        return Err(PinError::TooShort);
    }
    let lower = pin.to_lowercase();
    if COMMON.contains(&lower.as_str()) || is_repeating(&chars) || is_run(&chars) {
        return Err(PinError::TooWeak);
    }
    Ok(())
}

/// "aaaaaa", "121212", "123123": one short unit repeated.
fn is_repeating(c: &[char]) -> bool {
    (1..=3).any(|u| c.len().is_multiple_of(u) && c.len() > u && c.iter().enumerate().all(|(i, x)| *x == c[i % u]))
}

/// "345678", "987654": every step is +1 or every step is -1.
fn is_run(c: &[char]) -> bool {
    let v: Vec<i64> = c.iter().map(|x| i64::from(u32::from(*x))).collect();
    v.windows(2).all(|w| w[1] - w[0] == 1) || v.windows(2).all(|w| w[0] - w[1] == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_weak_pins() {
        for p in ["123456", "000000", "111111", "654321", "121212", "abcdef", "Password", "345678", "aaaaaaa"] {
            assert_eq!(validate_pin(p), Err(PinError::TooWeak), "{p}");
        }
        assert_eq!(validate_pin("12345"), Err(PinError::TooShort));
        assert_eq!(validate_pin(""), Err(PinError::TooShort));
    }

    #[test]
    fn accepts_reasonable_pins() {
        for p in ["482915", "correct horse", "k9#Tz2!q"] {
            assert!(validate_pin(p).is_ok(), "{p}");
        }
    }
}
