use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn default_true() -> bool {
    true
}

fn default_theme() -> String {
    "dark".to_string()
}

pub fn default_workspace() -> String {
    "default".to_string()
}

pub fn default_workspaces() -> Vec<Workspace> {
    vec![Workspace {
        id: "default".to_string(),
        name: "Main".to_string(),
        color: 0,
    }]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    pub created_at: u64,
    #[serde(default)]
    pub folder: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpeedDial {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct WindowBounds {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub maximized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PrivacySettings {
    pub block_ads_trackers: bool,
    pub https_only: bool,
    /// Strip cookies from cross-site requests (on by default).
    #[serde(default = "default_true")]
    pub block_third_party_cookies: bool,
    /// Delete all cookies when GBrowser closes (off by default).
    #[serde(default)]
    pub clear_cookies_on_exit: bool,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            block_ads_trackers: true,
            https_only: true,
            block_third_party_cookies: true,
            clear_cookies_on_exit: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum PermDecision {
    #[default]
    Ask,
    Allow,
    Block,
}

impl PermDecision {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ask => "Ask",
            Self::Allow => "Allow",
            Self::Block => "Block",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct SitePermissions {
    #[serde(default)]
    pub camera: PermDecision,
    #[serde(default)]
    pub microphone: PermDecision,
    #[serde(default)]
    pub geolocation: PermDecision,
    #[serde(default)]
    pub notifications: PermDecision,
    #[serde(default)]
    pub clipboard: PermDecision,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct NetworkSettings {
    /// "", "automatic", or "secure"
    #[serde(default)]
    pub doh_mode: String,
    #[serde(default)]
    pub doh_template: String,
    #[serde(default)]
    pub proxy_server: String,
    #[serde(default)]
    pub block_webrtc_leak: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum SearchEngine {
    #[default]
    Google,
    DuckDuckGo,
    Startpage,
    Brave,
    Bing,
    Custom(String),
}

impl SearchEngine {
    pub fn label(&self) -> &str {
        match self {
            Self::Google => "Google",
            Self::DuckDuckGo => "DuckDuckGo",
            Self::Startpage => "Startpage",
            Self::Brave => "Brave Search",
            Self::Bing => "Bing",
            Self::Custom(_) => "Custom",
        }
    }

    pub fn search_url(&self, encoded_query: &str) -> String {
        match self {
            Self::Google => format!("https://www.google.com/search?q={encoded_query}"),
            Self::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded_query}"),
            Self::Startpage => format!("https://www.startpage.com/sp/search?query={encoded_query}"),
            Self::Brave => format!("https://search.brave.com/search?q={encoded_query}"),
            Self::Bing => format!("https://www.bing.com/search?q={encoded_query}"),
            Self::Custom(tmpl) => {
                if tmpl.contains("{q}") {
                    tmpl.replace("{q}", encoded_query)
                } else {
                    format!("{tmpl}{encoded_query}")
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub color: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TabGroup {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub color: u8,
    #[serde(default)]
    pub collapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionTab {
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default = "default_workspace")]
    pub workspace_id: String,
    #[serde(default)]
    pub group_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReadingItem {
    pub title: String,
    pub url: String,
    pub added_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedSession {
    pub name: String,
    pub saved_at: u64,
    pub tabs: Vec<SessionTab>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredState {
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub privacy: PrivacySettings,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_true")]
    pub memory_saver: bool,
    #[serde(default = "default_true")]
    pub confirm_on_close: bool,
    #[serde(default = "default_true")]
    pub restore_session: bool,
    #[serde(default)]
    pub session_tabs: Vec<SessionTab>,
    #[serde(default)]
    pub session_active: usize,
    #[serde(default)]
    pub window_bounds: Option<WindowBounds>,
    #[serde(default)]
    pub vertical_tabs: bool,
    #[serde(default)]
    pub vertical_collapsed: bool,
    #[serde(default = "default_workspaces")]
    pub workspaces: Vec<Workspace>,
    #[serde(default = "default_workspace")]
    pub active_workspace: String,
    #[serde(default)]
    pub tab_groups: Vec<TabGroup>,
    #[serde(default)]
    pub search_engine: SearchEngine,
    #[serde(default)]
    pub network: NetworkSettings,
    #[serde(default)]
    pub site_permissions: HashMap<String, SitePermissions>,
    #[serde(default)]
    pub force_dark_sites: Vec<String>,
    #[serde(default)]
    pub show_bookmarks_bar: bool,
    #[serde(default)]
    pub speed_dials: Vec<SpeedDial>,
    #[serde(default)]
    pub reading_list: Vec<ReadingItem>,
    #[serde(default)]
    pub saved_sessions: Vec<SavedSession>,
}

impl Default for StoredState {
    fn default() -> Self {
        Self {
            bookmarks: Vec::new(),
            history: Vec::new(),
            privacy: PrivacySettings::default(),
            theme: default_theme(),
            memory_saver: true,
            confirm_on_close: true,
            restore_session: true,
            session_tabs: Vec::new(),
            session_active: 0,
            window_bounds: None,
            vertical_tabs: false,
            vertical_collapsed: false,
            workspaces: default_workspaces(),
            active_workspace: default_workspace(),
            tab_groups: Vec::new(),
            search_engine: SearchEngine::default(),
            network: NetworkSettings::default(),
            site_permissions: HashMap::new(),
            force_dark_sites: Vec::new(),
            show_bookmarks_bar: false,
            speed_dials: Vec::new(),
            reading_list: Vec::new(),
            saved_sessions: Vec::new(),
        }
    }
}
