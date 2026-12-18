use serde::Deserialize;
use url::Url;

pub const API_LATEST: &str = "https://api.github.com/repos/mhanafi09051998/gbrowser/releases/latest";
const ALLOWED_PREFIX: &str = "/mhanafi09051998/gbrowser/releases/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub installer_url: String,
    pub sig_url: String,
    pub portable_url: Option<String>,
    pub portable_sig_url: Option<String>,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
}

pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let s = s.trim().trim_start_matches(['v', 'V']);
    let core = s.split(['-', '+']).next()?;
    let mut it = core.split('.');
    let a = it.next()?.parse().ok()?;
    let b = it.next()?.parse().ok()?;
    let c = it.next()?.parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some((a, b, c))
}

pub fn is_newer(candidate: &str, current: &str) -> bool {
    match (parse_version(candidate), parse_version(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

pub fn is_allowed_url(raw: &str) -> bool {
    let Ok(u) = Url::parse(raw) else { return false };
    u.scheme() == "https"
        && u.host_str() == Some("github.com")
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none()
        && u.query().is_none()
        && u.path().starts_with(ALLOWED_PREFIX)
        && !u.path().contains("..")
        && !u.path().contains("%")
}

pub fn parse_release(json: &str) -> Result<Option<Release>, String> {
    let r: ApiRelease = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if r.draft || r.prerelease {
        return Ok(None);
    }
    let version = r.tag_name.trim_start_matches(['v', 'V']).to_string();
    if parse_version(&version).is_none() {
        return Err("unrecognized release version".into());
    }
    let want = format!("GBrowser-Setup-{version}-x64.exe");
    let want_sig = format!("{want}.minisig");
    let find = |n: &str| {
        r.assets
            .iter()
            .find(|a| a.name == n)
            .map(|a| a.browser_download_url.clone())
    };
    let (Some(installer_url), Some(sig_url)) = (find(&want), find(&want_sig)) else {
        return Err("release is missing installer or signature".into());
    };
    if !is_allowed_url(&installer_url) || !is_allowed_url(&sig_url) {
        return Err("release asset URL is not allowed".into());
    }
    let portable_url = find("gbrowser-portable-x64.exe").filter(|u| is_allowed_url(u));
    let portable_sig_url = find("gbrowser-portable-x64.exe.minisig").filter(|u| is_allowed_url(u));
    Ok(Some(Release {
        version,
        installer_url,
        sig_url,
        portable_url,
        portable_sig_url,
    }))
}

pub fn fetch_latest() -> Result<Option<Release>, String> {
    let body = super::http::get_text(API_LATEST, 1 << 20)?;
    parse_release(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(is_newer("v0.3.0", "0.2.9"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.2.1", "0.2.1"));
        assert!(!is_newer("0.2.0", "0.2.1"));
        assert!(!is_newer("junk", "0.2.1"));
    }

    #[test]
    fn url_validation() {
        let ok = "https://github.com/mhanafi09051998/gbrowser/releases/download/v1.0.0/a.exe";
        assert!(is_allowed_url(ok));
        for bad in [
            "http://github.com/mhanafi09051998/gbrowser/releases/download/v1/a.exe",
            "https://evil.com/mhanafi09051998/gbrowser/releases/download/v1/a.exe",
            "https://github.com.evil.com/mhanafi09051998/gbrowser/releases/x",
            "https://github.com@evil.com/mhanafi09051998/gbrowser/releases/x",
            "https://github.com/other/gbrowser/releases/download/v1/a.exe",
            "https://github.com/mhanafi09051998/gbrowser/releases/../../x",
            "https://github.com:8443/mhanafi09051998/gbrowser/releases/x",
        ] {
            assert!(!is_allowed_url(bad), "{bad}");
        }
    }

    #[test]
    fn release_parsing() {
        let base = "https://github.com/mhanafi09051998/gbrowser/releases/download/v0.3.0/";
        let json = format!(
            r#"{{"tag_name":"v0.3.0","assets":[{{"name":"GBrowser-Setup-0.3.0-x64.exe","browser_download_url":"{base}GBrowser-Setup-0.3.0-x64.exe"}},{{"name":"GBrowser-Setup-0.3.0-x64.exe.minisig","browser_download_url":"{base}GBrowser-Setup-0.3.0-x64.exe.minisig"}}]}}"#
        );
        let rel = parse_release(&json).unwrap().unwrap();
        assert_eq!(rel.version, "0.3.0");
        let evil = json.replace("github.com", "evil.com");
        assert!(parse_release(&evil).is_err());
        assert!(parse_release(r#"{"tag_name":"v0.3.0","assets":[]}"#).is_err());
    }
}
