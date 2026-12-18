//! Shared WebView2 browser arguments and extension/profile launch configuration.
use wry::WebViewBuilder;

#[allow(dead_code)]
pub fn browser_args() -> String {
    browser_args_for_network(&crate::storage::NetworkSettings::default())
}

pub fn browser_args_for_network(net: &crate::storage::NetworkSettings) -> String {
    let mut args = String::from(
        "--disable-features=msWebOOUI,msPdfOOUI,Prerender2,NoStatePrefetch \
         --disable-background-networking --disable-component-update \
         --disable-domain-reliability --disable-breakpad \
         --enable-gpu-rasterization --enable-zero-copy",
    );
    if !net.doh_mode.trim().is_empty() {
        let mode: String = net
            .doh_mode
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        if !mode.is_empty() {
            args.push_str(&format!(" --dns-over-https-mode={mode}"));
        }
    }
    let tmpl = net.doh_template.trim();
    if !tmpl.is_empty() && tmpl.starts_with("https://") && !tmpl.contains(char::is_whitespace) {
        args.push_str(&format!(" --dns-over-https-templates={tmpl}"));
    }
    let proxy = net.proxy_server.trim();
    if !proxy.is_empty() && !proxy.contains(char::is_whitespace) {
        args.push_str(&format!(" --proxy-server={proxy}"));
    }
    if net.block_webrtc_leak {
        args.push_str(" --force-webrtc-ip-handling-policy=disable_non_proxied_udp");
    }
    args
}

#[cfg(windows)]
pub fn configure<'a>(builder: WebViewBuilder<'a>, args: &str, private: bool) -> WebViewBuilder<'a> {
    use wry::WebViewBuilderExtWindows;
    let b = builder.with_additional_browser_args(args).with_incognito(private);
    let safe = crate::instance::launch_args().safe_mode;
    match crate::extensions::enabled_dir().filter(|_| !private && !safe) {
        Some(dir) => b.with_browser_extensions_enabled(true).with_extensions_path(dir),
        None => b,
    }
}

#[cfg(not(windows))]
pub fn configure<'a>(builder: WebViewBuilder<'a>, _args: &str, private: bool) -> WebViewBuilder<'a> {
    builder.with_incognito(private)
}

#[cfg(test)]
mod tests {
    use super::browser_args_for_network;

    #[test]
    fn network_args_include_doh_proxy_and_webrtc() {
        let net = crate::storage::NetworkSettings {
            doh_mode: "secure".into(),
            doh_template: "https://cloudflare-dns.com/dns-query".into(),
            proxy_server: "socks5://127.0.0.1:1080".into(),
            block_webrtc_leak: true,
        };
        let args = browser_args_for_network(&net);
        assert!(args.contains("--dns-over-https-mode=secure"));
        assert!(args.contains("--dns-over-https-templates=https://cloudflare-dns.com/dns-query"));
        assert!(args.contains("--proxy-server=socks5://127.0.0.1:1080"));
        assert!(args.contains("--force-webrtc-ip-handling-policy=disable_non_proxied_udp"));
    }
}
