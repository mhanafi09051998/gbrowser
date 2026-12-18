//! 100% native egui front-end. `draw` renders one frame from a `UiSnapshot` and returns the
//! `UiCommand`s the user triggered; the shell hands them to `BrowserApp::handle_ui_command`.
mod addons;
mod addressbar;
mod banner;
mod chrome;
mod close_dialog;
mod cookies;
mod clock;
mod dials;
mod findbar;
mod icons;
mod keys;
mod menu;
mod menu_items;
mod newtab;
mod newtab_fx;
mod omnibox_popup;
mod shields;
mod sidebar;
mod sidebar_lists;
mod state;
mod strip;
pub mod theme;
mod toolbar;
mod vault;
mod widgets;

pub use state::{FocusReq, UiState};

use crate::storage::{Bookmark, HistoryEntry};
use eframe::egui;
use std::time::Instant;

pub const CHROME_HEIGHT: u32 = 86;
pub const FIND_ROW_HEIGHT: u32 = 40;
pub const SIDEBAR_WIDTH: u32 = 340;
pub use vault::PROMPT_ROW_HEIGHT;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabState {
    #[default]
    Active,
    Sleeping,
    Discarded,
}

#[derive(Debug, Clone, Default)]
pub struct TabSummary {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub loading: bool,
    pub pinned: bool,
    pub muted: bool,
    pub playing_audio: bool,
    pub state: TabState,
    pub mem_mb: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    Available,
    Ready,
    Downloading,
    UpToDate,
    Failed,
}

#[derive(Debug, Clone)]
pub struct UpdateBanner {
    pub kind: BannerKind,
    pub text: String,
    pub until: Option<Instant>,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub text: String,
    pub at: Instant,
}

#[derive(Debug, Clone)]
pub struct FilterListInfo {
    pub name: &'static str,
    pub category: &'static str,
    /// Seconds since the Unix epoch of the cached file's modification time.
    pub updated: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct UiSnapshot {
    pub tabs: Vec<TabSummary>,
    pub active_tab_id: u64,
    pub active_is_newtab: bool,
    pub current_url: String,
    pub site_host: String,
    pub is_https: bool,
    pub is_loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_bookmarked: bool,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub block_ads_trackers: bool,
    pub https_only: bool,
    pub blocked_count: u64,
    pub shield_counts: crate::privacy::ShieldCounts,
    pub site_shield_on: bool,
    pub filter_lists: Vec<FilterListInfo>,
    pub light: bool,
    pub open_panel: Option<String>,
    pub extensions: Vec<crate::extensions::ExtInfo>,
    pub ext_msg: String,
    pub private: bool,
    pub version: &'static str,
    pub zoom_pct: u32,
    pub memory_saver: bool,
    pub find_open: bool,
    pub menu_open: bool,
    pub update: Option<UpdateBanner>,
    pub toast: Option<Toast>,
    pub block_third_party_cookies: bool,
    pub clear_cookies_on_exit: bool,
    /// Cookies the active page would send (None until WebView2 answers).
    pub cookie_count: Option<u32>,
    pub confirm_on_close: bool,
    pub restore_session: bool,
    pub auto_update: bool,
    pub close_confirm_open: bool,
    pub active_downloads: u32,
    pub staged_update_version: Option<String>,
    pub can_reopen_tab: bool,
    pub vault: Option<crate::vault::view::VaultView>,
    pub vault_prompt: Option<crate::vault::view::PromptView>,
}

#[derive(Debug, Clone)]
pub enum UiCommand {
    Navigate { input: String },
    NewTab,
    SwitchTab { id: u64 },
    CloseTab { id: u64 },
    ReopenClosedTab,
    PinTab { id: u64 },
    MuteTab { id: u64 },
    DuplicateTab { id: u64 },
    CloseOtherTabs { id: u64 },
    ReloadTab { id: u64 },
    SwitchTabOffset { delta: isize },
    SwitchTabIndex { index: usize },
    OpenDevTools,
    Back,
    Forward,
    Reload,
    Home,
    ToggleBookmark,
    RemoveBookmark { url: String },
    ClearHistory,
    ToggleAdsBlocker,
    ToggleHttpsOnly,
    ToggleSiteShield,
    ToggleTheme,
    TogglePanel { panel: String },
    ClosePanel,
    CheckForUpdates,
    InstallUpdate,
    DismissUpdate,
    SetAutoUpdate { enabled: bool },
    ToggleMenu,
    CloseMenu,
    NewWindow,
    NewPrivateWindow,
    ToggleSidebar,
    OpenDownloads,
    DeleteBrowsingData,
    /// Keyboard shortcut path: asks for a native confirmation first.
    ConfirmDeleteBrowsingData,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Fullscreen,
    Print,
    FindOpen,
    FindQuery { text: String, backwards: bool },
    FindClose,
    ToggleMemorySaver,
    ToggleThirdPartyCookies,
    ToggleClearCookiesOnExit,
    DeleteCookies,
    ExtInstall { input: String },
    ExtToggle { id: String, enabled: bool },
    ExtRemove { id: String },
    ToggleConfirmOnClose,
    ToggleRestoreSession,
    ConfirmClose,
    CancelClose,
    ExitApp,
    Vault(crate::vault::view::VaultCmd),
}

/// Draws the whole window for one frame.
pub fn draw(
    ui: &mut egui::Ui,
    snap: &UiSnapshot,
    st: &mut UiState,
    focus: FocusReq,
) -> Vec<UiCommand> {
    let p = theme::palette(snap.light);
    let mut cmds = Vec::new();
    let win = ui.ctx().content_rect();
    st.begin_frame(ui.ctx(), snap, focus);
    keys::handle(ui.ctx(), snap, st, &mut cmds);

    chrome::show(ui, snap, st, &p, win.width(), &mut cmds);
    if let Some(panel) = snap.open_panel.as_deref() {
        let w = crate::layout::sidebar_width(true, win.width() as u32);
        sidebar::show(ui, snap, st, &p, panel, w as f32, &mut cmds);
    }
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(if snap.active_is_newtab { p.nt_bg } else { p.toolbar_bg }))
        .show(ui, |ui| {
            if snap.active_is_newtab {
                newtab::show(ui, snap, st, &p, &mut cmds);
            }
        });
    banner::show(ui.ctx(), snap, &p, &mut cmds);
    omnibox_popup::show(ui.ctx(), snap, st, &p, &mut cmds);
    menu::show(ui.ctx(), snap, st, &p, &mut cmds);
    close_dialog::show(ui.ctx(), snap, &p, &mut cmds);
    cmds
}
