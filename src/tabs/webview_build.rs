use crate::app::{apply_webview_theme, BrowserApp};
use crate::events::AppEvent;
use crate::{memory, omnibox, privacy};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use wry::{NewWindowResponse, PageLoadEvent, WebView, WebViewBuilder};

impl BrowserApp {
    pub(super) fn build_tab_webview(
        &mut self,
        id: u64,
        initial_url: &str,
        container_id: &str,
    ) -> Result<WebView, super::BoxErr> {
        let title_proxy = self.proxy.clone();
        let load_proxy = self.proxy.clone();
        let nav_proxy = self.proxy.clone();
        let new_win_proxy = self.proxy.clone();
        let nav_privacy = Arc::clone(&self.privacy);

        self.privacy.preload();
        let bounds = self.content_bounds();
        let ctx_ref = if !container_id.is_empty() && !self.private {
            self.container_contexts
                .entry(container_id.to_string())
                .or_insert_with(|| {
                    let dir = crate::storage::roots::data_local()
                        .join("gbrowser")
                        .join("containers")
                        .join(container_id);
                    let _ = std::fs::create_dir_all(&dir);
                    wry::WebContext::new(Some(dir))
                })
        } else {
            &mut self.web_context
        };
        let builder = WebViewBuilder::new_with_web_context(ctx_ref)
            .with_bounds(bounds)
            .with_clipboard(true)
            .with_initialization_script(privacy::content_init_script())
            .with_url(initial_url)
            .with_document_title_changed_handler(move |title| {
                let _ = title_proxy.send_event(AppEvent::TabTitleChanged { id, title });
            })
            .with_on_page_load_handler(move |event, url| {
                let loading = matches!(event, PageLoadEvent::Started);
                let _ = load_proxy.send_event(AppEvent::TabLoadState { id, loading, url });
            })
            .with_navigation_handler(move |url| {
                if nav_privacy.check_and_record_block(&url) {
                    let _ = nav_proxy.send_event(AppEvent::BlockedCountUpdated);
                    return false;
                }
                if let Some(cleaned) = omnibox::sanitize_navigation_url(
                    &url,
                    nav_privacy.https_only(),
                    nav_privacy.block_ads_trackers(),
                ) {
                    let _ = nav_proxy.send_event(AppEvent::RedirectTab { id, url: cleaned });
                    return false;
                }
                true
            })
            .with_new_window_req_handler(move |url, _features| {
                let _ = new_win_proxy.send_event(AppEvent::OpenUrlInNewTab(url));
                NewWindowResponse::Deny
            });
        let cap_proxy = self.proxy.clone();
        let is_private = self.private;
        let builder = if is_private {
            builder
        } else {
            builder.with_initialization_script(crate::vault::capture::init_script(&self.vsess.hook))
        };
        let builder = builder.with_ipc_handler(move |req| {
            let source = req.uri().to_string();
            let raw = req.into_body();
            if let Some(selector) = raw.strip_prefix("__gb_pick:") {
                let _ = cap_proxy.send_event(AppEvent::ElementPicked {
                    id,
                    source,
                    selector: selector.to_string(),
                });
            } else if let Some(counts) = raw.strip_prefix("__gb_find:") {
                if let Some((a, t)) = counts.split_once('/') {
                    let active = a.parse().unwrap_or(0);
                    let total = t.parse().unwrap_or(0);
                    let _ = cap_proxy.send_event(AppEvent::FindCount { active, total });
                }
            } else if !is_private {
                let body = crate::vault::Secret::new(raw);
                let _ = cap_proxy.send_event(AppEvent::VaultCapture { id, source, body });
            }
        });
        let webview =
            memory::configure(builder, &self.browser_args, self.private).build_as_child(&self.window)?;
        apply_webview_theme(&webview, self.is_light_theme.load(Ordering::Relaxed));

        #[cfg(windows)]
        crate::webview_win::attach_windows_hooks(
            &webview,
            id,
            Arc::clone(&self.privacy),
            Arc::clone(&self.permissions),
            self.proxy.clone(),
        );
        Ok(webview)
    }
}
