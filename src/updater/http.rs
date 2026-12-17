use std::io::Read;
use std::time::Duration;

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(300)))
        .https_only(true)
        .user_agent(concat!("GBrowser/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

pub fn get_bytes(url: &str, max: u64) -> Result<Vec<u8>, String> {
    let resp = agent().get(url).call().map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    resp.into_body()
        .into_reader()
        .take(max + 1)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > max {
        return Err("download too large".into());
    }
    Ok(buf)
}

pub fn get_text(url: &str, max: u64) -> Result<String, String> {
    String::from_utf8(get_bytes(url, max)?).map_err(|e| e.to_string())
}
