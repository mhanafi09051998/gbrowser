//! Keeps pages in step with the browser theme. `PreferredColorScheme` updates pages that use
//! CSS `prefers-color-scheme` at once, but sites that pick their theme on the server (Google)
//! only change after a reload. After a toggle we compare the page background with the requested
//! theme and reload only when they disagree and nothing in the page would be lost.
use crate::app::BrowserApp;
use crate::events::AppEvent;
use std::time::Duration;
use crate::shell::Proxy;

const SETTLE: Duration = Duration::from_millis(350);

/// Returns "reload" when the page is clearly in the other theme and has no unsent input.
const CHECK_JS: &str = r#"(function (wantLight) {
  try {
    var bg = null;
    var els = [document.body, document.documentElement];
    for (var i = 0; i < els.length && !bg; i++) {
      if (!els[i]) continue;
      var m = getComputedStyle(els[i]).backgroundColor.match(/[\d.]+/g);
      if (m && (m.length < 4 || parseFloat(m[3]) > 0.5)) bg = m.map(parseFloat);
    }
    if (!bg) return 'ok';
    var lum = 0.2126 * bg[0] + 0.7152 * bg[1] + 0.0722 * bg[2];
    var light = lum > 140;
    if (light === wantLight) return 'ok';
    var fields = document.querySelectorAll('input:not([type=hidden]):not([type=submit]):not([type=button]), textarea');
    for (var j = 0; j < fields.length; j++) {
      var f = fields[j];
      if (f.type === 'checkbox' || f.type === 'radio') {
        if (f.checked !== f.defaultChecked) return 'ok';
      } else if (f.value !== f.defaultValue) return 'ok';
    }
    return 'reload';
  } catch (e) { return 'ok'; }
})(__LIGHT__)"#;

/// Waits for the webview to apply the new color scheme, then asks the app to check tab `id`.
pub fn schedule_check(proxy: &Proxy, id: u64) {
    let proxy = proxy.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SETTLE);
        let _ = proxy.send_event(AppEvent::ThemeCheck { id });
    });
}

impl BrowserApp {
    /// Called after a theme toggle: check the active tab now, mark the others for later.
    pub(crate) fn theme_changed(&mut self) {
        let active = self.active_tab_id;
        for tab in self.tabs.iter_mut() {
            if tab.webview.is_some() {
                tab.theme_stale = tab.id != active;
            }
        }
        schedule_check(&self.proxy, active);
    }

    /// Runs when a tab with a pending theme check becomes visible.
    pub(crate) fn theme_check_if_stale(&mut self, id: u64) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            if tab.theme_stale {
                tab.theme_stale = false;
                schedule_check(&self.proxy, id);
            }
        }
    }

    pub(crate) fn theme_check(&mut self, id: u64) {
        let light = self.is_light_theme.load(std::sync::atomic::Ordering::Relaxed);
        let Some(tab) = self.tabs.iter().find(|t| t.id == id) else {
            return;
        };
        if tab.loading || tab.capture || tab.downloads > 0 || crate::omnibox::is_internal_newtab(&tab.url) {
            return;
        }
        let Some(wv) = tab.webview.as_ref() else {
            return;
        };
        let proxy = self.proxy.clone();
        let script = CHECK_JS.replace("__LIGHT__", if light { "true" } else { "false" });
        let _ = wv.evaluate_script_with_callback(&script, move |res: String| {
            if res.contains("reload") {
                let _ = proxy.send_event(AppEvent::ThemeReload { id });
            }
        });
    }

    pub(crate) fn theme_reload(&mut self, id: u64) {
        if let Some(tab) = self.tabs.iter().find(|t| t.id == id && !t.sleeping) {
            if tab.capture || tab.downloads > 0 {
                return;
            }
            if let Some(wv) = tab.webview.as_ref() {
                let _ = wv.reload();
            }
        }
    }
}
