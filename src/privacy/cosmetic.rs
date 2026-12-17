use super::engine::Engines;

const GENERIC_SELECTORS: &[&str] = &[
    "ins.adsbygoogle",
    "[id^=\"google_ads_iframe\"]",
    "[id^=\"div-gpt-ad\"]",
    "iframe[src*=\"doubleclick.net\"]",
    "iframe[src*=\"googlesyndication.com\"]",
    "[data-ad-slot]",
    ".adsbygoogle",
    ".ad-banner",
    ".advert-container",
];

const MAX_SELECTOR_LEN: usize = 1024;

/// Filter lists are untrusted input: accept only plain selectors, so a rule can never
/// close the declaration block, start a new rule/at-rule, or inject markup.
pub fn is_safe_selector(sel: &str) -> bool {
    let s = sel.trim();
    !s.is_empty()
        && s.len() <= MAX_SELECTOR_LEN
        && !s.contains("/*")
        && !s.chars().any(|c| {
            matches!(c, '{' | '}' | ';' | '@' | '<' | '>' | '\\' | '\n' | '\r') || c.is_control()
        })
}

pub fn build_script(engines: &Engines, url: &str) -> Option<String> {
    let resources = engines.cosmetic(url);
    let mut selectors: Vec<&str> = GENERIC_SELECTORS.to_vec();
    selectors.extend(
        resources
            .hide_selectors
            .iter()
            .map(String::as_str)
            .filter(|s| is_safe_selector(s)),
    );
    let json = serde_json::to_string(&selectors).ok()?;
    let rail = if super::google_rail::applies_to(url) {
        super::google_rail::SCRIPT
    } else {
        ""
    };
    Some(format!(
        "(function(){{try{{var s=document.createElement('style');s.id='__gb_cosmetic';\
         (document.head||document.documentElement).appendChild(s);var sh=s.sheet;\
         {json}.forEach(function(x){{try{{sh.insertRule(x+'{{display:none!important}}',sh.cssRules.length);}}catch(e){{}}}});\
         }}catch(e){{}}}})();{rail}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_contains_generic_and_site_rules() {
        let engines = Engines::from_texts(
            std::iter::once("example.com##.promo-box\n".to_string()),
            std::iter::empty(),
            std::iter::empty(),
        );
        let script = build_script(&engines, "https://example.com/page").unwrap();
        assert!(script.contains(".promo-box"));
        assert!(script.contains("adsbygoogle"));
        let other = build_script(&engines, "https://other.org/").unwrap();
        assert!(!other.contains(".promo-box"));
    }

    #[test]
    fn rejects_injection_selectors() {
        for bad in [
            "a{color:red}",
            "a;b",
            "@import url(x)",
            "a</style>",
            "a\\\nb",
            "a\nb",
            "a}b{c",
            "a/*",
            "",
        ] {
            assert!(!is_safe_selector(bad), "{bad:?}");
        }
        assert!(is_safe_selector("div.ad-box a[href^=\"https://x\"]:not(.y)"));
    }
}
