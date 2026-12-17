mod chrome;
mod menu;
mod newtab;
mod sidebar;

pub use chrome::chrome_html;
pub use menu::OverlayMode;
pub use newtab::newtab_html;
pub use sidebar::sidebar_html;

use crate::storage::{Bookmark, HistoryEntry};
use serde::{Deserialize, Serialize};

pub const CHROME_HEIGHT: u32 = 86;
pub const SIDEBAR_WIDTH: u32 = 340;

#[derive(Debug, Clone, Serialize)]
pub struct TabSummary {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub loading: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UiSnapshot {
    pub tabs: Vec<TabSummary>,
    pub active_tab_id: u64,
    pub current_url: String,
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
    pub theme: String,
    pub open_panel: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum UiCommand {
    Navigate { input: String },
    NewTab,
    SwitchTab { id: u64 },
    CloseTab { id: u64 },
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
    ExitApp,
}
