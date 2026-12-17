//! Just-in-time autofill. The password is placed in a one-shot script that calls the hidden
//! per-process hook installed by `capture::init_script`.
//!
//! Residual risk (inherent to every password manager): once a value is set in a field, scripts
//! of that same page can read it. The host therefore (1) only fills on an exact origin match,
//! (2) only after a click in the native UI, (3) only HTTPS or localhost, (4) refuses pages with
//! mixed content, and (5) only touches the top document, never iframes.
use super::origin::{is_lookalike, origin_of, same_origin};
use zeroize::Zeroizing;

/// Why a fill was refused before any script ran.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    NotSecure,
    OriginMismatch,
    Lookalike,
}

impl Refusal {
    pub fn text(&self) -> &'static str {
        match self {
            Refusal::NotSecure => "Autofill needs an HTTPS page (or localhost)",
            Refusal::OriginMismatch => "This login belongs to a different site",
            Refusal::Lookalike => "Look-alike address (international characters). Check the URL, then confirm",
        }
    }
}

/// `confirmed_lookalike` is the user's explicit second click on a punycode/IDN origin.
pub fn check(page_url: &str, entry_origin: &str, confirmed_lookalike: bool) -> Result<(), Refusal> {
    let Some(page) = origin_of(page_url) else { return Err(Refusal::NotSecure) };
    if !same_origin(&page, entry_origin) {
        return Err(Refusal::OriginMismatch);
    }
    if is_lookalike(&page) && !confirmed_lookalike {
        return Err(Refusal::Lookalike);
    }
    Ok(())
}

/// Builds the one-shot call. Strings go through JSON encoding so they cannot break out.
pub fn call_script(hook: &str, origin: &str, user: &str, password: &str) -> Zeroizing<String> {
    let q = |s: &str| serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into());
    let pw = Zeroizing::new(q(password));
    Zeroizing::new(format!("window[{}]({{origin:{},u:{},p:{}}})", q(hook), q(origin), q(user), *pw))
}

pub fn status_text(raw: &str) -> &'static str {
    match raw.trim_matches('"') {
        "ok" => "Filled the login",
        "mixed" => "Not filled: the page loads insecure (HTTP) content",
        "nofield" => "No password field found on this page",
        "origin" => "Not filled: page origin changed",
        _ => "Could not fill this page",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_origin_and_secure_only() {
        let o = "https://app.example.com";
        assert!(check("https://app.example.com/login", o, false).is_ok());
        assert_eq!(check("https://example.com/", o, false), Err(Refusal::OriginMismatch));
        assert_eq!(check("https://app.example.com.evil.io/", o, false), Err(Refusal::OriginMismatch));
        assert_eq!(check("http://app.example.com/", o, false), Err(Refusal::NotSecure));
        assert_eq!(check("about:blank", o, false), Err(Refusal::NotSecure));
        assert!(check("http://localhost:3000/", "http://localhost:3000", false).is_ok());
    }

    #[test]
    fn lookalike_needs_confirmation() {
        let o = origin_of("https://аpple.com").unwrap();
        assert_eq!(check("https://аpple.com/", &o, false), Err(Refusal::Lookalike));
        assert!(check("https://аpple.com/", &o, true).is_ok());
    }

    #[test]
    fn script_escapes_hostile_values() {
        let s = call_script("__gb_x", "https://a.com", "u\"</script>'\n", "p\\\"');alert(1);//");
        assert!(s.starts_with("window[\"__gb_x\"]({origin:\"https://a.com\""));
        assert!(!s.contains('\n'));
        assert!(s.contains(r#"p\\\"');alert(1);//"#));
    }
}
