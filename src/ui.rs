use crate::storage::{Bookmark, HistoryEntry};
use serde::{Deserialize, Serialize};

pub const CHROME_COLLAPSED_HEIGHT: u32 = 88;
pub const CHROME_EXPANDED_HEIGHT: u32 = 420;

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
    pub theme: String,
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
    ToggleTheme,
    SetChromeHeight { height: u32 },
}

pub fn chrome_html() -> &'static str {
    r##"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>GBrowser</title>
<style>
  :root {
    --strip-bg: #111318;
    --toolbar-bg: #1a1d24;
    --surface: #232732;
    --surface-hover: #2c3140;
    --input-bg: #12151c;
    --drawer-bg: #161921;
    --border: #2b303d;
    --text: #eef1f7;
    --muted: #949db0;
    --accent: #3b82f6;
    --accent-soft: rgba(59, 130, 246, 0.16);
    --secure: #34d399;
    --warn: #fbbf24;
    --star: #f59e0b;
    --tab-active: #1a1d24;
    --tab-idle: transparent;
    --tab-hover: #1b1f29;
  }
  html[data-theme="light"] {
    --strip-bg: #e5e9f2;
    --toolbar-bg: #ffffff;
    --surface: #f1f4fa;
    --surface-hover: #e4e9f4;
    --input-bg: #f3f5fa;
    --drawer-bg: #f8faff;
    --border: #d8dfec;
    --text: #161b26;
    --muted: #5c667a;
    --accent: #2563eb;
    --accent-soft: rgba(37, 99, 235, 0.12);
    --secure: #059669;
    --warn: #d97706;
    --star: #d97706;
    --tab-active: #ffffff;
    --tab-idle: transparent;
    --tab-hover: #dce2ee;
  }

  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    font-family: "Segoe UI Variable", "Segoe UI", system-ui, -apple-system, sans-serif;
    font-size: 13px;
    background: var(--toolbar-bg);
    color: var(--text);
    user-select: none;
  }

  .tabs {
    height: 40px;
    display: flex;
    align-items: flex-end;
    gap: 4px;
    padding: 6px 10px 0 10px;
    background: var(--strip-bg);
    overflow-x: auto;
  }
  .tabs::-webkit-scrollbar { height: 0; }

  .brand-mark {
    width: 24px;
    height: 24px;
    margin: 0 6px 5px 0;
    flex: 0 0 24px;
    display: grid;
    place-items: center;
  }

  .tab {
    height: 34px;
    min-width: 120px;
    max-width: 224px;
    flex: 0 1 196px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 10px;
    border-radius: 9px 9px 0 0;
    background: var(--tab-idle);
    color: var(--muted);
    cursor: pointer;
    border: 1px solid transparent;
    border-bottom: none;
    transition: background 0.12s ease, color 0.12s ease;
  }
  .tab:hover { background: var(--tab-hover); color: var(--text); }
  .tab.active {
    background: var(--tab-active);
    color: var(--text);
    border-color: var(--border);
  }
  .tab-badge {
    width: 16px;
    height: 16px;
    border-radius: 4px;
    flex: 0 0 16px;
    display: grid;
    place-items: center;
    font-size: 10px;
    font-weight: 700;
    background: var(--accent-soft);
    color: var(--accent);
  }
  .spinner {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    animation: spin 0.7s linear infinite;
    flex: 0 0 14px;
  }
  @keyframes spin { to { transform: rotate(360deg); } }

  .tab-title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 500;
  }
  .tab-close {
    width: 20px;
    height: 20px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    display: grid;
    place-items: center;
    opacity: 0.75;
  }
  .tab-close:hover { background: var(--surface-hover); color: var(--text); opacity: 1; }

  .new-tab-btn {
    width: 30px;
    height: 30px;
    margin-bottom: 3px;
    flex: 0 0 30px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    display: grid;
    place-items: center;
  }
  .new-tab-btn:hover { background: var(--tab-hover); color: var(--text); }

  .toolbar {
    position: relative;
    height: 48px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    background: var(--toolbar-bg);
    border-bottom: 1px solid var(--border);
  }
  .progress-bar {
    position: absolute;
    left: 0;
    bottom: 0;
    height: 2px;
    width: 0%;
    background: linear-gradient(90deg, #2563eb, #06b6d4);
    opacity: 0;
    transition: opacity 0.15s ease;
  }
  .progress-bar.loading {
    opacity: 1;
    width: 100%;
    animation: load-sweep 1.2s ease-in-out infinite;
  }
  @keyframes load-sweep {
    0% { transform: translateX(-60%) scaleX(0.4); }
    50% { transform: translateX(10%) scaleX(0.7); }
    100% { transform: translateX(100%) scaleX(0.4); }
  }

  .icon-btn {
    height: 32px;
    min-width: 32px;
    padding: 0 8px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    font-size: 12.5px;
    font-weight: 500;
    transition: background 0.12s ease, opacity 0.12s ease;
  }
  .icon-btn:hover:not(:disabled) { background: var(--surface); }
  .icon-btn.active { background: var(--accent-soft); color: var(--accent); }
  .icon-btn:disabled { opacity: 0.36; cursor: default; }
  .icon-btn svg { width: 16px; height: 16px; flex: 0 0 16px; }
  .icon-btn.spinning svg { animation: spin 0.8s linear infinite; }

  .omnibox-wrap {
    flex: 1;
    height: 34px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 8px 0 10px;
    border-radius: 999px;
    background: var(--input-bg);
    border: 1px solid var(--border);
    transition: border-color 0.14s ease, box-shadow 0.14s ease;
  }
  .omnibox-wrap:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .sec-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    font-weight: 600;
    color: var(--muted);
    flex: 0 0 auto;
  }
  .sec-pill.secure { color: var(--secure); }
  .sec-pill.warn { color: var(--warn); }
  .sec-pill svg { width: 14px; height: 14px; }

  #omnibox {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 13px;
    user-select: text;
  }
  #omnibox::placeholder { color: var(--muted); }

  .omni-action {
    width: 24px;
    height: 24px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    display: grid;
    place-items: center;
  }
  .omni-action:hover { background: var(--surface-hover); color: var(--text); }
  .omni-action.bookmarked { color: var(--star); }
  .omni-action svg { width: 15px; height: 15px; }
  .hidden { display: none !important; }

  .shield-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--secure);
  }
  .shield-dot.off { background: var(--muted); }
  .shield-count {
    font-size: 11px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--surface);
    color: var(--text);
  }

  .toast {
    position: fixed;
    top: 46px;
    right: 16px;
    padding: 6px 12px;
    border-radius: 8px;
    background: var(--surface);
    border: 1px solid var(--border);
    color: var(--text);
    font-size: 12px;
    font-weight: 500;
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.16s ease;
    z-index: 20;
  }
  .toast.show { opacity: 1; }

  .drawer {
    display: none;
    height: 332px;
    padding: 14px 16px;
    background: var(--drawer-bg);
    border-bottom: 1px solid var(--border);
    overflow-y: auto;
  }
  .drawer.open { display: block; }
  .drawer-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-bottom: 12px;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--border);
  }
  .drawer-title { font-weight: 600; font-size: 14px; }
  .drawer-actions { display: flex; align-items: center; gap: 8px; }
  .filter-input {
    height: 30px;
    width: 220px;
    padding: 0 10px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    color: var(--text);
    font-size: 12.5px;
    outline: none;
    user-select: text;
  }
  .filter-input:focus { border-color: var(--accent); }
  .btn-sm {
    height: 30px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    border-radius: 8px;
    padding: 0 11px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
  }
  .btn-sm:hover { background: var(--surface-hover); }
  .btn-primary {
    border-color: var(--accent);
    background: var(--accent);
    color: #ffffff;
  }
  .btn-primary:hover { filter: brightness(1.08); background: var(--accent); }

  .list-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: 8px;
    cursor: pointer;
    transition: background 0.1s ease;
  }
  .list-item:hover { background: var(--surface); }
  .item-avatar {
    width: 28px;
    height: 28px;
    border-radius: 7px;
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 700;
    font-size: 12px;
    display: grid;
    place-items: center;
    flex: 0 0 28px;
  }
  .item-meta { min-width: 0; flex: 1; }
  .item-title {
    color: var(--text);
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .item-url {
    font-size: 11.5px;
    color: var(--muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .item-time { font-size: 11px; color: var(--muted); flex: 0 0 auto; }

  .stat-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 14px;
    border-radius: 10px;
    background: var(--surface);
    border: 1px solid var(--border);
    margin-bottom: 12px;
  }
  .stat-num { font-size: 22px; font-weight: 700; color: var(--secure); }
  .stat-label { font-size: 12px; color: var(--muted); }

  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 11px 14px;
    border: 1px solid var(--border);
    border-radius: 10px;
    margin-bottom: 8px;
    background: var(--toolbar-bg);
  }
  .toggle-name { font-weight: 600; font-size: 13px; }
  .toggle-desc { font-size: 11.5px; color: var(--muted); margin-top: 2px; }

  .switch {
    width: 42px;
    height: 24px;
    border-radius: 999px;
    border: none;
    background: var(--border);
    position: relative;
    cursor: pointer;
    flex: 0 0 42px;
    transition: background 0.16s ease;
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #ffffff;
    transition: transform 0.16s ease;
  }
  .switch.on { background: var(--accent); }
  .switch.on::after { transform: translateX(18px); }

  .empty { color: var(--muted); padding: 18px 6px; text-align: center; }
</style>
</head>
<body>
  <div class="tabs" id="tabs"></div>

  <div class="toolbar">
    <button class="icon-btn" id="btn-back" title="Back (Alt+Left)" disabled>
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 12H5"/><path d="m12 19-7-7 7-7"/></svg>
    </button>
    <button class="icon-btn" id="btn-forward" title="Forward (Alt+Right)" disabled>
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>
    </button>
    <button class="icon-btn" id="btn-reload" title="Reload (Ctrl+R)">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/></svg>
    </button>
    <button class="icon-btn" id="btn-home" title="New Tab / Home">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m3 10 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/></svg>
    </button>

    <form class="omnibox-wrap" id="omnibox-form">
      <span class="sec-pill" id="sec-pill"></span>
      <input id="omnibox" type="text" autocomplete="off" spellcheck="false" placeholder="Search DuckDuckGo or type a website address..." />
      <button type="button" class="omni-action hidden" id="btn-clear-omni" title="Clear">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>
      </button>
      <button type="button" class="omni-action" id="btn-star" title="Bookmark page (Ctrl+D)"></button>
    </form>

    <button class="icon-btn" id="btn-bookmarks" title="Bookmarks (Ctrl+B)">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"/></svg>
      <span>Bookmarks</span>
    </button>
    <button class="icon-btn" id="btn-history" title="History (Ctrl+H)">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><polyline points="12 7 12 12 15 14"/></svg>
      <span>History</span>
    </button>
    <button class="icon-btn" id="btn-shields" title="Privacy Shields">
      <span class="shield-dot" id="shield-dot"></span>
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
      <span>Shields</span>
      <span class="shield-count" id="shield-count">0</span>
    </button>
    <button class="icon-btn" id="btn-theme" title="Switch Light / Dark Theme"></button>

    <div class="progress-bar" id="progress-bar"></div>
  </div>

  <div class="toast" id="toast"></div>
  <div class="drawer" id="drawer"></div>

<script>
  const COLLAPSED_H = 88;
  const EXPANDED_H = 420;
  let state = null;
  let openPanel = null;
  let filterQuery = '';
  let toastTimer = null;

  const SVG_LOGO = `<svg viewBox="0 0 256 256" width="20" height="20"><defs><linearGradient id="gb" x1="16" y1="16" x2="240" y2="240" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#1e3a8a"/><stop offset="52%" stop-color="#2563eb"/><stop offset="100%" stop-color="#06b6d4"/></linearGradient></defs><rect x="12" y="12" width="232" height="232" rx="56" fill="url(#gb)"/><path d="M 180 96 A 64 64 0 1 0 190 140 L 190 128 L 134 128" fill="none" stroke="#ffffff" stroke-width="28" stroke-linecap="round" stroke-linejoin="round"/><circle cx="186" cy="84" r="12" fill="#67e8f9"/></svg>`;
  const SVG_LOCK = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>`;
  const SVG_SEARCH = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>`;
  const SVG_WARN = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>`;
  const SVG_STAR_OUTLINE = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>`;
  const SVG_STAR_FILLED = `<svg viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>`;
  const SVG_SUN = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32 1.41 1.41M2 12h2m16 0h2M4.93 19.07l1.41-1.41m11.32-11.32 1.41-1.41"/></svg>`;
  const SVG_MOON = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>`;
  const SVG_PLUS = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>`;
  const SVG_X = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>`;

  function send(payload) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  }

  function showToast(msg) {
    const el = document.getElementById('toast');
    el.textContent = msg;
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('show'), 1800);
  }

  function setPanel(name) {
    openPanel = (openPanel === name) ? null : name;
    filterQuery = '';
    send({ cmd: 'set_chrome_height', height: openPanel ? EXPANDED_H : COLLAPSED_H });
    renderDrawer();
    updatePanelButtons();
  }

  function closePanel() {
    if (!openPanel) return;
    openPanel = null;
    filterQuery = '';
    send({ cmd: 'set_chrome_height', height: COLLAPSED_H });
    renderDrawer();
    updatePanelButtons();
  }

  function updatePanelButtons() {
    document.getElementById('btn-bookmarks').classList.toggle('active', openPanel === 'bookmarks');
    document.getElementById('btn-history').classList.toggle('active', openPanel === 'history');
    document.getElementById('btn-shields').classList.toggle('active', openPanel === 'shields');
  }

  function esc(str) {
    return String(str || '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function siteInitial(url, title) {
    try {
      if (url) {
        const host = new URL(url).hostname.replace(/^www\./, '');
        if (host) return host[0].toUpperCase();
      }
    } catch (_) {}
    const t = (title || 'G').trim();
    return (t[0] || 'G').toUpperCase();
  }

  function formatRelTime(ts) {
    if (!ts) return '';
    const diff = Math.max(0, Math.floor(Date.now() / 1000) - ts);
    if (diff < 60) return 'Just now';
    if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
    return new Date(ts * 1000).toLocaleDateString();
  }

  function renderTabs() {
    if (!state) return;
    const container = document.getElementById('tabs');
    container.innerHTML = '';

    const brand = document.createElement('div');
    brand.className = 'brand-mark';
    brand.title = 'GBrowser';
    brand.innerHTML = SVG_LOGO;
    container.appendChild(brand);

    for (const tab of state.tabs) {
      const el = document.createElement('div');
      el.className = 'tab' + (tab.id === state.active_tab_id ? ' active' : '');
      el.title = tab.title || tab.url || 'New Tab';
      el.onclick = () => { closePanel(); send({ cmd: 'switch_tab', id: tab.id }); };
      el.onauxclick = (e) => {
        if (e.button === 1) {
          e.preventDefault();
          send({ cmd: 'close_tab', id: tab.id });
        }
      };

      if (tab.loading) {
        const sp = document.createElement('span');
        sp.className = 'spinner';
        el.appendChild(sp);
      } else {
        const badge = document.createElement('span');
        badge.className = 'tab-badge';
        badge.textContent = siteInitial(tab.url, tab.title);
        el.appendChild(badge);
      }

      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = tab.title || 'New Tab';

      const close = document.createElement('button');
      close.className = 'tab-close';
      close.innerHTML = SVG_X;
      close.title = 'Close tab (Ctrl+W)';
      close.onclick = (e) => { e.stopPropagation(); send({ cmd: 'close_tab', id: tab.id }); };

      el.appendChild(title);
      el.appendChild(close);
      container.appendChild(el);
    }

    const add = document.createElement('button');
    add.className = 'new-tab-btn';
    add.innerHTML = SVG_PLUS;
    add.title = 'New tab (Ctrl+T)';
    add.onclick = () => { closePanel(); send({ cmd: 'new_tab' }); };
    container.appendChild(add);
  }

  function renderDrawer() {
    const drawer = document.getElementById('drawer');
    if (!openPanel || !state) {
      drawer.classList.remove('open');
      drawer.innerHTML = '';
      return;
    }
    drawer.classList.add('open');
    const q = filterQuery.trim().toLowerCase();

    if (openPanel === 'bookmarks') {
      const items = state.bookmarks.filter((b) =>
        !q || b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q)
      );
      let html = `<div class="drawer-head">
        <span class="drawer-title">Bookmarks (${state.bookmarks.length})</span>
        <div class="drawer-actions">
          <input class="filter-input" id="drawer-filter" type="text" placeholder="Filter bookmarks..." value="${esc(filterQuery)}" />
          ${state.current_url ? `<button class="btn-sm btn-primary" id="save-current">${state.is_bookmarked ? 'Remove Current' : 'Save Current Page'}</button>` : ''}
          <button class="btn-sm" id="close-drawer">Close</button>
        </div>
      </div>`;
      if (items.length === 0) {
        html += `<div class="empty">${state.bookmarks.length === 0 ? 'No bookmarks yet. Click the star icon or press Ctrl+D to save a site.' : 'No matching bookmarks.'}</div>`;
      } else {
        for (const bm of items) {
          html += `<div class="list-item" data-open="${esc(bm.url)}">
            <span class="item-avatar">${esc(siteInitial(bm.url, bm.title))}</span>
            <div class="item-meta">
              <div class="item-title">${esc(bm.title)}</div>
              <div class="item-url">${esc(bm.url)}</div>
            </div>
            <button class="btn-sm" data-rm="${esc(bm.url)}">Remove</button>
          </div>`;
        }
      }
      drawer.innerHTML = html;
      const fi = drawer.querySelector('#drawer-filter');
      fi.oninput = (e) => { filterQuery = e.target.value; renderDrawer(); const f2 = document.getElementById('drawer-filter'); if (f2) { f2.focus(); f2.setSelectionRange(filterQuery.length, filterQuery.length); } };
      const sc = drawer.querySelector('#save-current');
      if (sc) sc.onclick = () => send({ cmd: 'toggle_bookmark' });
      drawer.querySelector('#close-drawer').onclick = closePanel;
      drawer.querySelectorAll('[data-open]').forEach((row) => {
        row.onclick = () => { closePanel(); send({ cmd: 'navigate', input: row.dataset.open }); };
      });
      drawer.querySelectorAll('[data-rm]').forEach((btn) => {
        btn.onclick = (e) => { e.stopPropagation(); send({ cmd: 'remove_bookmark', url: btn.dataset.rm }); };
      });
      return;
    }

    if (openPanel === 'history') {
      const items = state.history.filter((h) =>
        !q || h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q)
      );
      let html = `<div class="drawer-head">
        <span class="drawer-title">History (${state.history.length})</span>
        <div class="drawer-actions">
          <input class="filter-input" id="drawer-filter" type="text" placeholder="Search history..." value="${esc(filterQuery)}" />
          <button class="btn-sm" id="clear-history">Clear All</button>
          <button class="btn-sm" id="close-drawer">Close</button>
        </div>
      </div>`;
      if (items.length === 0) {
        html += `<div class="empty">${state.history.length === 0 ? 'No browsing history recorded yet.' : 'No matching history entries.'}</div>`;
      } else {
        for (const item of items.slice(0, 100)) {
          html += `<div class="list-item" data-open="${esc(item.url)}">
            <span class="item-avatar">${esc(siteInitial(item.url, item.title))}</span>
            <div class="item-meta">
              <div class="item-title">${esc(item.title)}</div>
              <div class="item-url">${esc(item.url)}</div>
            </div>
            <span class="item-time">${esc(formatRelTime(item.visited_at))}</span>
          </div>`;
        }
      }
      drawer.innerHTML = html;
      const fi = drawer.querySelector('#drawer-filter');
      fi.oninput = (e) => { filterQuery = e.target.value; renderDrawer(); const f2 = document.getElementById('drawer-filter'); if (f2) { f2.focus(); f2.setSelectionRange(filterQuery.length, filterQuery.length); } };
      drawer.querySelector('#close-drawer').onclick = closePanel;
      drawer.querySelector('#clear-history').onclick = () => send({ cmd: 'clear_history' });
      drawer.querySelectorAll('[data-open]').forEach((row) => {
        row.onclick = () => { closePanel(); send({ cmd: 'navigate', input: row.dataset.open }); };
      });
      return;
    }

    if (openPanel === 'shields') {
      drawer.innerHTML = `<div class="drawer-head">
        <span class="drawer-title">Privacy Shields</span>
        <div class="drawer-actions"><button class="btn-sm" id="close-drawer">Close</button></div>
      </div>
      <div class="stat-card">
        <div>
          <div style="font-weight:600;">Ads &amp; Trackers Blocked</div>
          <div class="stat-label">Blocked at the network &amp; navigation layer during this session</div>
        </div>
        <div class="stat-num">${state.blocked_count}</div>
      </div>
      <div class="toggle-row">
        <div>
          <div class="toggle-name">Ad &amp; Tracker Blocker</div>
          <div class="toggle-desc">Blocks known ad networks, analytics trackers, and strips tracking URL parameters (utm_*, fbclid, gclid).</div>
        </div>
        <button role="switch" aria-checked="${state.block_ads_trackers}" class="switch ${state.block_ads_trackers ? 'on' : ''}" id="toggle-ads"></button>
      </div>
      <div class="toggle-row">
        <div>
          <div class="toggle-name">HTTPS-Only Mode</div>
          <div class="toggle-desc">Automatically upgrades public HTTP requests to encrypted HTTPS (localhost and local network exempted).</div>
        </div>
        <button role="switch" aria-checked="${state.https_only}" class="switch ${state.https_only ? 'on' : ''}" id="toggle-https"></button>
      </div>`;
      drawer.querySelector('#close-drawer').onclick = closePanel;
      drawer.querySelector('#toggle-ads').onclick = () => send({ cmd: 'toggle_ads_blocker' });
      drawer.querySelector('#toggle-https').onclick = () => send({ cmd: 'toggle_https_only' });
    }
  }

  function updateClearBtn() {
    const omnibox = document.getElementById('omnibox');
    const clearBtn = document.getElementById('btn-clear-omni');
    clearBtn.classList.toggle('hidden', !(document.activeElement === omnibox && omnibox.value.length > 0));
  }

  window.__gbrowserUpdate = function(nextState) {
    const prevBookmarked = state ? state.is_bookmarked : null;
    const prevUrl = state ? state.current_url : null;
    state = nextState;

    document.documentElement.setAttribute('data-theme', state.theme === 'light' ? 'light' : 'dark');
    renderTabs();

    document.getElementById('btn-back').disabled = !state.can_go_back;
    document.getElementById('btn-forward').disabled = !state.can_go_forward;
    document.getElementById('btn-reload').classList.toggle('spinning', !!state.is_loading);
    document.getElementById('progress-bar').classList.toggle('loading', !!state.is_loading);

    const omnibox = document.getElementById('omnibox');
    if (document.activeElement !== omnibox) {
      omnibox.value = state.current_url || '';
    }
    updateClearBtn();

    const sec = document.getElementById('sec-pill');
    if (state.is_https) {
      sec.className = 'sec-pill secure';
      sec.title = 'Secure HTTPS connection';
      sec.innerHTML = SVG_LOCK + '<span>HTTPS</span>';
    } else if (!state.current_url) {
      sec.className = 'sec-pill';
      sec.title = 'Search or enter address';
      sec.innerHTML = SVG_SEARCH;
    } else {
      sec.className = 'sec-pill warn';
      sec.title = 'Unencrypted HTTP connection';
      sec.innerHTML = SVG_WARN + '<span>HTTP</span>';
    }

    const star = document.getElementById('btn-star');
    star.classList.toggle('bookmarked', !!state.is_bookmarked);
    star.classList.toggle('hidden', !state.current_url);
    star.innerHTML = state.is_bookmarked ? SVG_STAR_FILLED : SVG_STAR_OUTLINE;

    if (prevUrl === state.current_url && prevBookmarked !== null && prevBookmarked !== state.is_bookmarked) {
      showToast(state.is_bookmarked ? 'Saved to Bookmarks' : 'Removed from Bookmarks');
    }

    document.getElementById('shield-count').textContent = String(state.blocked_count || 0);
    document.getElementById('shield-dot').classList.toggle('off', !state.block_ads_trackers);

    const themeBtn = document.getElementById('btn-theme');
    themeBtn.innerHTML = state.theme === 'light' ? SVG_MOON : SVG_SUN;
    themeBtn.title = state.theme === 'light' ? 'Switch to Dark Mode' : 'Switch to Light Mode';

    if (openPanel && document.activeElement?.id !== 'drawer-filter') {
      renderDrawer();
    }
  };

  window.__gbrowserFocusOmnibox = function() {
    closePanel();
    const omnibox = document.getElementById('omnibox');
    omnibox.focus();
    omnibox.select();
    updateClearBtn();
  };

  window.__gbrowserTogglePanel = function(name) {
    setPanel(name);
  };

  const omniboxEl = document.getElementById('omnibox');
  omniboxEl.addEventListener('focus', updateClearBtn);
  omniboxEl.addEventListener('input', updateClearBtn);
  omniboxEl.addEventListener('blur', () => setTimeout(updateClearBtn, 120));

  document.getElementById('btn-clear-omni').onclick = () => {
    omniboxEl.value = '';
    omniboxEl.focus();
    updateClearBtn();
  };
  document.getElementById('omnibox-form').onsubmit = (e) => {
    e.preventDefault();
    const input = omniboxEl.value;
    closePanel();
    omniboxEl.blur();
    send({ cmd: 'navigate', input });
  };
  document.getElementById('tabs').ondblclick = (e) => {
    if (e.target.id === 'tabs') {
      closePanel();
      send({ cmd: 'new_tab' });
    }
  };
  document.getElementById('btn-back').onclick = () => { closePanel(); send({ cmd: 'back' }); };
  document.getElementById('btn-forward').onclick = () => { closePanel(); send({ cmd: 'forward' }); };
  document.getElementById('btn-reload').onclick = () => { closePanel(); send({ cmd: 'reload' }); };
  document.getElementById('btn-home').onclick = () => { closePanel(); send({ cmd: 'home' }); };
  document.getElementById('btn-star').onclick = () => send({ cmd: 'toggle_bookmark' });
  document.getElementById('btn-bookmarks').onclick = () => setPanel('bookmarks');
  document.getElementById('btn-history').onclick = () => setPanel('history');
  document.getElementById('btn-shields').onclick = () => setPanel('shields');
  document.getElementById('btn-theme').onclick = () => send({ cmd: 'toggle_theme' });

  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      if (openPanel) { closePanel(); }
      else if (document.activeElement === omniboxEl && state) {
        omniboxEl.value = state.current_url || '';
        omniboxEl.blur();
      }
      return;
    }
    if (e.ctrlKey && !e.altKey) {
      const k = e.key.toLowerCase();
      if (k === 't') { e.preventDefault(); closePanel(); send({ cmd: 'new_tab' }); }
      else if (k === 'w') { e.preventDefault(); if (state) send({ cmd: 'close_tab', id: state.active_tab_id }); }
      else if (k === 'l') { e.preventDefault(); window.__gbrowserFocusOmnibox(); }
      else if (k === 'r') { e.preventDefault(); closePanel(); send({ cmd: 'reload' }); }
      else if (k === 'd') { e.preventDefault(); send({ cmd: 'toggle_bookmark' }); }
      else if (k === 'b') { e.preventDefault(); setPanel('bookmarks'); }
      else if (k === 'h') { e.preventDefault(); setPanel('history'); }
    } else if (e.key === 'F5') {
      e.preventDefault(); closePanel(); send({ cmd: 'reload' });
    } else if (e.altKey && e.key === 'ArrowLeft') {
      e.preventDefault(); closePanel(); send({ cmd: 'back' });
    } else if (e.altKey && e.key === 'ArrowRight') {
      e.preventDefault(); closePanel(); send({ cmd: 'forward' });
    }
  });
</script>
</body>
</html>"##
}

pub fn newtab_html(light_theme: bool) -> String {
    let theme_attr = if light_theme { "light" } else { "dark" };
    let template = r##"<!DOCTYPE html>
<html lang="en" data-theme="__THEME__">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>New Tab - GBrowser</title>
<style>
  :root {
    --bg: #0f1218;
    --bg-glow: radial-gradient(circle at 50% 0%, rgba(37, 99, 235, 0.18), transparent 58%);
    --card: #181c25;
    --card-hover: #212735;
    --border: #2a3040;
    --text: #eef1f7;
    --muted: #949db0;
    --accent: #3b82f6;
  }
  html[data-theme="light"] {
    --bg: #f4f7fc;
    --bg-glow: radial-gradient(circle at 50% 0%, rgba(37, 99, 235, 0.10), transparent 58%);
    --card: #ffffff;
    --card-hover: #edf2fb;
    --border: #d9e1ef;
    --text: #141923;
    --muted: #5d677b;
    --accent: #2563eb;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    min-height: 100vh;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--bg);
    background-image: var(--bg-glow);
    color: var(--text);
    font-family: "Segoe UI Variable", "Segoe UI", system-ui, -apple-system, sans-serif;
    padding: 32px 20px;
  }
  .wrap { width: 100%; max-width: 680px; text-align: center; }
  .hero {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    margin-bottom: 24px;
  }
  .clock { font-size: 13px; color: var(--muted); font-weight: 500; }
  h1 { font-size: 28px; font-weight: 700; letter-spacing: -0.3px; }
  .sub { font-size: 13.5px; color: var(--muted); }

  .search-box {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 6px 6px 16px;
    border-radius: 999px;
    background: var(--card);
    border: 1px solid var(--border);
    box-shadow: 0 8px 28px rgba(0, 0, 0, 0.14);
    margin-bottom: 28px;
  }
  .search-box:focus-within { border-color: var(--accent); }
  .search-box svg { width: 18px; height: 18px; color: var(--muted); flex: 0 0 18px; }
  .search-box input {
    flex: 1;
    height: 36px;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 14.5px;
  }
  .search-box input::placeholder { color: var(--muted); }
  .search-box button {
    height: 36px;
    padding: 0 20px;
    border: none;
    border-radius: 999px;
    background: var(--accent);
    color: #ffffff;
    font-size: 13.5px;
    font-weight: 600;
    cursor: pointer;
  }
  .search-box button:hover { filter: brightness(1.08); }

  .dial-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 12px;
    margin-bottom: 26px;
  }
  @media (max-width: 560px) {
    .dial-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
  .dial {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 14px 10px;
    border-radius: 12px;
    background: var(--card);
    border: 1px solid var(--border);
    color: var(--text);
    text-decoration: none;
    transition: transform 0.12s ease, background 0.12s ease, border-color 0.12s ease;
  }
  .dial:hover {
    background: var(--card-hover);
    border-color: var(--accent);
    transform: translateY(-2px);
  }
  .dial-icon {
    width: 38px;
    height: 38px;
    border-radius: 10px;
    display: grid;
    place-items: center;
    font-weight: 700;
    font-size: 15px;
    color: #ffffff;
  }
  .dial-name { font-size: 12.5px; font-weight: 500; }

  .shortcuts {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
    font-size: 11.5px;
    color: var(--muted);
  }
  .pill {
    padding: 4px 10px;
    border-radius: 999px;
    background: var(--card);
    border: 1px solid var(--border);
  }
</style>
</head>
<body>
  <div class="wrap">
    <div class="hero">
      <svg viewBox="0 0 256 256" width="60" height="60" aria-label="GBrowser">
        <defs>
          <linearGradient id="bg" x1="16" y1="16" x2="240" y2="240" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stop-color="#1e3a8a"/>
            <stop offset="52%" stop-color="#2563eb"/>
            <stop offset="100%" stop-color="#06b6d4"/>
          </linearGradient>
        </defs>
        <rect x="12" y="12" width="232" height="232" rx="56" fill="url(#bg)"/>
        <ellipse cx="128" cy="128" rx="74" ry="28" transform="rotate(-24 128 128)" fill="none" stroke="#ffffff" stroke-opacity="0.24" stroke-width="6"/>
        <path d="M 180 96 A 64 64 0 1 0 190 140 L 190 128 L 134 128" fill="none" stroke="#ffffff" stroke-width="24" stroke-linecap="round" stroke-linejoin="round"/>
        <circle cx="186" cy="84" r="10" fill="#67e8f9"/>
      </svg>
      <div class="clock" id="clock"></div>
      <h1 id="greeting">GBrowser</h1>
      <p class="sub">Fast, lightweight Rust browser with built-in Ad/Tracker Shields &amp; HTTPS-Only mode.</p>
    </div>

    <form class="search-box" id="search-form">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
      <input id="q" type="text" autofocus autocomplete="off" placeholder="Search DuckDuckGo or enter a website URL..." />
      <button type="submit">Search</button>
    </form>

    <div class="dial-grid">
      <a class="dial" href="https://duckduckgo.com/"><span class="dial-icon" style="background:#de5833;">D</span><span class="dial-name">DuckDuckGo</span></a>
      <a class="dial" href="https://www.google.com/"><span class="dial-icon" style="background:#2563eb;">G</span><span class="dial-name">Google</span></a>
      <a class="dial" href="https://www.youtube.com/"><span class="dial-icon" style="background:#dc2626;">Y</span><span class="dial-name">YouTube</span></a>
      <a class="dial" href="https://github.com/"><span class="dial-icon" style="background:#334155;">GH</span><span class="dial-name">GitHub</span></a>
      <a class="dial" href="https://www.wikipedia.org/"><span class="dial-icon" style="background:#475569;">W</span><span class="dial-name">Wikipedia</span></a>
      <a class="dial" href="https://www.reddit.com/"><span class="dial-icon" style="background:#ea580c;">R</span><span class="dial-name">Reddit</span></a>
      <a class="dial" href="https://mail.google.com/"><span class="dial-icon" style="background:#0284c7;">M</span><span class="dial-name">Gmail</span></a>
      <a class="dial" href="https://www.rust-lang.org/"><span class="dial-icon" style="background:#b45309;">Rs</span><span class="dial-name">Rust</span></a>
    </div>

    <div class="shortcuts">
      <span class="pill">Ctrl+T New Tab</span>
      <span class="pill">Ctrl+W Close Tab</span>
      <span class="pill">Ctrl+L Address Bar</span>
      <span class="pill">Ctrl+D Bookmark</span>
      <span class="pill">Ctrl+B Bookmarks</span>
      <span class="pill">Ctrl+H History</span>
    </div>
  </div>
<script>
  function updateClock() {
    const now = new Date();
    const h = now.getHours();
    const greet = h < 12 ? 'Good morning' : (h < 18 ? 'Good afternoon' : 'Good evening');
    document.getElementById('greeting').textContent = greet;
    document.getElementById('clock').textContent = now.toLocaleDateString(undefined, { weekday: 'long', month: 'short', day: 'numeric' }) + ' · ' + now.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
  }
  updateClock();
  setInterval(updateClock, 30000);

  document.getElementById('search-form').onsubmit = function(e) {
    e.preventDefault();
    const raw = document.getElementById('q').value.trim();
    if (!raw) return;
    if (/^https?:\/\//i.test(raw)) {
      window.location.href = raw;
    } else if (!/\s/.test(raw) && /^(localhost|127\.0\.0\.1|\[::1\])(:\d+)?(\/.*)?$/i.test(raw)) {
      window.location.href = 'http://' + raw;
    } else if (!/\s/.test(raw) && /^[a-z0-9-]+(\.[a-z0-9-]+)+(\/.*)?$/i.test(raw)) {
      window.location.href = 'https://' + raw;
    } else {
      window.location.href = 'https://duckduckgo.com/?q=' + encodeURIComponent(raw);
    }
  };
</script>
</body>
</html>"##;
    template.replace("__THEME__", theme_attr)
}
