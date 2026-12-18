use crate::events::AppEvent;
use crate::memory;
use crate::omnibox;
use crate::privacy::PrivacyEngine;
use crate::shell::{Proxy, Win};
use crate::storage::{self, BrowserStore};
use crate::tabs::Tab;
use crate::ui::{FocusReq, Toast, UiSnapshot, UpdateBanner};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use wry::WebContext;
use wry::WebView;
#[cfg(windows)]
use wry::{Theme, WebViewExtWindows};

pub(crate) struct BrowserApp {
    pub(crate) window: Win,
    pub(crate) web_context: WebContext,
    pub(crate) container_contexts: HashMap<String, WebContext>,
    pub(crate) private: bool,
    pub(crate) browser_args: String,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active_tab_id: u64,
    pub(crate) next_tab_id: u64,
    pub(crate) open_panel: Option<String>,
    pub(crate) ext_msg: String,
    pub(crate) ext_busy: bool,
    pub(crate) store: BrowserStore,
    pub(crate) privacy: Arc<PrivacyEngine>,
    pub(crate) permissions: Arc<RwLock<HashMap<String, crate::storage::SitePermissions>>>,
    pub(crate) is_light_theme: Arc<AtomicBool>,
    pub(crate) proxy: Proxy,
    pub(crate) blocked_deadline: Option<std::time::Instant>,
    pub(crate) picker_active: bool,
    /// What the egui front-end draws; rebuilt by `sync_ui`.
    pub(crate) snapshot: RefCell<UiSnapshot>,
    /// One-shot request for the front-end to focus a text field.
    pub(crate) focus_req: Cell<FocusReq>,
    pub(crate) palette_req: Cell<bool>,
    pub(crate) menu_open: bool,
    pub(crate) find_open: bool,
    pub(crate) find_match: (u32, u32),
    pub(crate) qr_open: bool,
    pub(crate) task_mgr_open: bool,
    pub(crate) task_rows: Vec<crate::task_manager::ProcessRow>,
    pub(crate) mem_tick_count: u32,
    pub(crate) detected_browsers: Vec<String>,
    pub(crate) profiles: Vec<String>,
    pub(crate) user_rules_count: usize,
    pub(crate) custom_lists: Vec<String>,
    pub(crate) close_confirm_open: bool,
    pub(crate) allow_close: bool,
    pub(crate) shutdown_done: bool,
    pub(crate) split_tab_id: Option<u64>,
    pub(crate) split_ratio: f32,
    pub(crate) closed_tabs: Vec<(String, String)>,
    pub(crate) downloads: crate::downloads::DownloadManager,
    pub(crate) pending_favicons: Vec<(String, u32, u32, Vec<u8>)>,
    pub(crate) toast: Option<Toast>,
    pub(crate) update_banner: Option<UpdateBanner>,
    pub(crate) cookie_count: Option<(String, u32)>,
    pub(crate) vault: crate::vault::VaultManager,
    pub(crate) vsess: crate::vault::session::Session,
}

impl BrowserApp {
    pub(crate) fn new(window: Win, proxy: Proxy) -> Result<Self, Box<dyn std::error::Error>> {
        let private = memory::is_private_launch();
        crate::private_profile::cleanup_stale();
        let store = if private {
            BrowserStore::load_from(crate::private_profile::private_dir().join("state.json"))
        } else {
            BrowserStore::load_default()
        };
        let browser_args = memory::browser_args_for_network(&store.state.network);
        let privacy = Arc::new(PrivacyEngine::new(
            store.state.privacy.block_ads_trackers,
            store.state.privacy.https_only,
        ));
        privacy.start_background();
        crate::privacy::cookie_policy::set_blocking(store.state.privacy.block_third_party_cookies);
        let permissions = Arc::new(RwLock::new(store.state.site_permissions.clone()));
        let is_light_theme = Arc::new(AtomicBool::new(store.is_light_theme()));
        let data_dir = if private {
            crate::private_profile::private_dir().join("webview")
        } else {
            storage::webview_data_dir()
        };
        let web_context = WebContext::new(Some(data_dir));

        let mut app = Self {
            window,
            web_context,
            container_contexts: HashMap::new(),
            private,
            browser_args,
            tabs: Vec::new(),
            active_tab_id: 0,
            next_tab_id: 1,
            open_panel: None,
            ext_msg: String::new(),
            ext_busy: false,
            store,
            privacy,
            permissions,
            is_light_theme,
            proxy,
            blocked_deadline: None,
            picker_active: false,
            snapshot: RefCell::new(UiSnapshot::default()),
            focus_req: Cell::new(FocusReq::None),
            palette_req: Cell::new(false),
            menu_open: false,
            find_open: false,
            find_match: (0, 0),
            qr_open: false,
            task_mgr_open: false,
            task_rows: Vec::new(),
            mem_tick_count: 0,
            detected_browsers: crate::importer::detect_browsers()
                .into_iter()
                .map(|b| b.name.to_string())
                .collect(),
            profiles: crate::storage::roots::list_profiles(),
            user_rules_count: 0,
            custom_lists: Vec::new(),
            close_confirm_open: false,
            allow_close: false,
            shutdown_done: false,
            split_tab_id: None,
            split_ratio: 0.5,
            closed_tabs: Vec::new(),
            downloads: crate::downloads::DownloadManager::default(),
            pending_favicons: Vec::new(),
            toast: None,
            update_banner: None,
            cookie_count: None,
            vault: crate::vault::VaultManager::new(crate::vault::Paths::default_dir()),
            vsess: crate::vault::session::Session::new(),
        };

        app.refresh_cached_lists();
        memory::spawn_ticker(app.proxy.clone());
        #[cfg(debug_assertions)]
        crate::testhook::start(app.proxy.clone());
        let cli_urls = crate::instance::launch_args().urls.clone();
        if !cli_urls.is_empty() {
            for u in cli_urls {
                let resolved = omnibox::resolve_input(
                    &u,
                    app.privacy.https_only(),
                    app.privacy.block_ads_trackers(),
                );
                let _ = app.create_tab(resolved);
            }
        } else if !app.restore_saved_session() {
            app.create_tab(omnibox::newtab_internal_url().to_string())?;
        }
        if !app.private {
            crate::instance::start_listener(app.proxy.clone());
        }
        crate::updater::spawn_startup_check(app.proxy.clone());
        if !app.private {
            let p = app.proxy.clone();
            std::thread::spawn(move || {
                let _ = p.send_event(AppEvent::HelloAvail(crate::vault::winsec::hello_available()));
            });
        }
        Ok(app)
    }

    pub(crate) fn is_light(&self) -> bool {
        self.is_light_theme.load(Ordering::Relaxed)
    }

    pub(crate) fn active_downloads(&self) -> u32 {
        let dl = self.downloads.active_count();
        let tab_dl: u32 = self.tabs.iter().map(|t| t.downloads).sum();
        dl.max(tab_dl)
    }

    pub(crate) fn take_pending_favicons(&mut self) -> Vec<(String, u32, u32, Vec<u8>)> {
        std::mem::take(&mut self.pending_favicons)
    }

    pub(crate) fn refresh_cached_lists(&mut self) {
        self.detected_browsers = crate::importer::detect_browsers()
            .into_iter()
            .map(|b| b.name.to_string())
            .collect();
        self.profiles = crate::storage::roots::list_profiles();
        self.user_rules_count = self
            .privacy
            .user_rules_text()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count();
        self.custom_lists = self.privacy.custom_lists();
    }

    pub(crate) fn should_confirm_close(&self) -> bool {
        self.store.state.confirm_on_close || self.active_downloads() > 0
    }

    pub(crate) fn open_close_confirm(&mut self) {
        self.menu_open = false;
        self.close_confirm_open = true;
        self.sync_ui();
    }

    pub(crate) fn request_close(&mut self) {
        if self.should_confirm_close() {
            self.open_close_confirm();
        } else {
            self.prepare_exit();
            self.allow_close = true;
            self.window.close();
        }
    }

    pub(crate) fn prepare_exit(&mut self) {
        if self.shutdown_done {
            return;
        }
        self.shutdown_done = true;
        if !self.private {
            if let Some(b) = self.window.last_bounds() {
                self.store.state.window_bounds = Some(b);
            }
        }
        self.save_session();
        self.shutdown();
        let _ = crate::updater::apply_staged_on_exit();
    }

    /// Asks the front-end to focus the omnibox and gives the chrome the keyboard back from a page.
    pub(crate) fn focus_address_bar(&self) {
        match self.active_view() {
            Some(wv) => {
                let _ = wv.focus_parent();
            }
            None => self.window.focus(),
        }
        self.focus_req.set(FocusReq::Omnibox);
        self.proxy.request_repaint();
    }
}

#[cfg(windows)]
pub(crate) fn apply_webview_theme(webview: &WebView, light: bool) {
    let _ = webview.set_theme(if light { Theme::Light } else { Theme::Dark });
}

#[cfg(not(windows))]
pub(crate) fn apply_webview_theme(_webview: &WebView, _light: bool) {}
