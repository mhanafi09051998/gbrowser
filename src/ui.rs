use crate::storage::{Bookmark, HistoryEntry};
use serde::{Deserialize, Serialize};

pub const CHROME_COLLAPSED_HEIGHT: u32 = 84;
pub const CHROME_EXPANDED_HEIGHT: u32 = 360;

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
    pub is_bookmarked: bool,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub block_ads_trackers: bool,
    pub https_only: bool,
    pub blocked_count: u64,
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
    SetChromeHeight { height: u32 },
}

pub fn chrome_html() -> &'static str {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>GBrowser</title>
<style>
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    font-size: 13px;
    background: #1c1d21;
    color: #e6e8ec;
    user-select: none;
  }
  .tabs {
    height: 38px;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 8px 0 8px;
    background: #141518;
    overflow-x: auto;
  }
  .tabs::-webkit-scrollbar { height: 0; }
  .tab {
    height: 34px;
    min-width: 110px;
    max-width: 210px;
    flex: 0 1 180px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    border-radius: 6px 6px 0 0;
    background: #1a1b1f;
    color: #a6abb6;
    cursor: pointer;
    border: 1px solid transparent;
    border-bottom: none;
  }
  .tab.active {
    background: #1c1d21;
    color: #f3f4f6;
    border-color: #2c2e36;
  }
  .tab-title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tab-close {
    width: 18px;
    height: 18px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: #9ba1ad;
    cursor: pointer;
    display: grid;
    place-items: center;
    font-size: 13px;
    line-height: 1;
  }
  .tab-close:hover { background: #31343e; color: #ffffff; }
  .new-tab-btn {
    width: 28px;
    height: 28px;
    flex: 0 0 28px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: #c7ccd6;
    font-size: 18px;
    cursor: pointer;
    display: grid;
    place-items: center;
  }
  .new-tab-btn:hover { background: #262830; }
  .toolbar {
    height: 46px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    background: #1c1d21;
    border-bottom: 1px solid #2c2e36;
  }
  .nav-btn {
    height: 30px;
    min-width: 30px;
    padding: 0 8px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: #d5d9e2;
    cursor: pointer;
    font-size: 13px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
  }
  .nav-btn:hover { background: #2a2c34; }
  .nav-btn.active { background: #2f3340; color: #ffffff; }
  .omnibox-wrap {
    flex: 1;
    height: 32px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px;
    border-radius: 8px;
    background: #121316;
    border: 1px solid #2e313b;
  }
  .omnibox-wrap:focus-within { border-color: #5b7cfa; }
  .lock { font-size: 11px; color: #8c93a3; flex: 0 0 auto; }
  .lock.secure { color: #72c48c; }
  #omnibox {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: #f3f4f6;
    font-size: 13px;
    user-select: text;
  }
  .shield-count {
    font-size: 11px;
    padding: 1px 5px;
    border-radius: 999px;
    background: #2c3140;
    color: #d8deeb;
  }
  .drawer {
    display: none;
    height: 276px;
    padding: 12px 14px;
    background: #18191d;
    border-bottom: 1px solid #2c2e36;
    overflow-y: auto;
  }
  .drawer.open { display: block; }
  .drawer-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 10px;
    padding-bottom: 8px;
    border-bottom: 1px solid #282a32;
  }
  .drawer-title { font-weight: 600; font-size: 13px; }
  .drawer-actions { display: flex; gap: 6px; }
  .btn-sm {
    border: 1px solid #323540;
    background: #22242b;
    color: #e6e8ec;
    border-radius: 6px;
    padding: 4px 9px;
    font-size: 12px;
    cursor: pointer;
  }
  .btn-sm:hover { background: #2c2f38; }
  .list-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 6px 8px;
    border-radius: 6px;
    cursor: pointer;
  }
  .list-item:hover { background: #23252d; }
  .item-meta { min-width: 0; flex: 1; }
  .item-title {
    color: #f0f2f6;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .item-url {
    font-size: 11px;
    color: #8f96a6;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 9px 10px;
    border: 1px solid #282b34;
    border-radius: 8px;
    margin-bottom: 8px;
    background: #1d1f25;
  }
  .toggle-desc { font-size: 11px; color: #959cad; margin-top: 2px; }
  .empty { color: #8c93a3; padding: 12px 4px; }
</style>
</head>
<body>
  <div class="tabs" id="tabs"></div>
  <div class="toolbar">
    <button class="nav-btn" id="btn-back" title="Back (Alt+Left)">&#8592;</button>
    <button class="nav-btn" id="btn-forward" title="Forward (Alt+Right)">&#8594;</button>
    <button class="nav-btn" id="btn-reload" title="Reload (Ctrl+R)">&#8635;</button>
    <button class="nav-btn" id="btn-home" title="New Tab / Home">&#8962;</button>
    <form class="omnibox-wrap" id="omnibox-form">
      <span class="lock" id="lock-badge">WEB</span>
      <input id="omnibox" type="text" autocomplete="off" spellcheck="false" placeholder="Search DuckDuckGo or enter URL..." />
    </form>
    <button class="nav-btn" id="btn-star" title="Bookmark page (Ctrl+D)">&#9734;</button>
    <button class="nav-btn" id="btn-bookmarks" title="Bookmarks (Ctrl+B)">Bookmarks</button>
    <button class="nav-btn" id="btn-history" title="History (Ctrl+H)">History</button>
    <button class="nav-btn" id="btn-shields" title="Privacy Shields">
      Shields <span class="shield-count" id="shield-count">0</span>
    </button>
  </div>
  <div class="drawer" id="drawer"></div>

<script>
  const COLLAPSED_H = 84;
  const EXPANDED_H = 360;
  let state = null;
  let openPanel = null;

  function send(payload) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  }

  function setPanel(name) {
    openPanel = (openPanel === name) ? null : name;
    send({ cmd: 'set_chrome_height', height: openPanel ? EXPANDED_H : COLLAPSED_H });
    renderDrawer();
    updatePanelButtons();
  }

  function closePanel() {
    if (!openPanel) return;
    openPanel = null;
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

  function renderTabs() {
    if (!state) return;
    const container = document.getElementById('tabs');
    container.innerHTML = '';
    for (const tab of state.tabs) {
      const el = document.createElement('div');
      el.className = 'tab' + (tab.id === state.active_tab_id ? ' active' : '');
      el.title = tab.title || tab.url || 'New Tab';
      el.onclick = () => { closePanel(); send({ cmd: 'switch_tab', id: tab.id }); };

      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = (tab.loading ? '... ' : '') + (tab.title || 'New Tab');

      const close = document.createElement('button');
      close.className = 'tab-close';
      close.textContent = '×';
      close.title = 'Close tab';
      close.onclick = (e) => { e.stopPropagation(); send({ cmd: 'close_tab', id: tab.id }); };

      el.appendChild(title);
      el.appendChild(close);
      container.appendChild(el);
    }

    const add = document.createElement('button');
    add.className = 'new-tab-btn';
    add.textContent = '+';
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

    if (openPanel === 'bookmarks') {
      let html = `<div class="drawer-head">
        <span class="drawer-title">Bookmarks (${state.bookmarks.length})</span>
        <div class="drawer-actions"><button class="btn-sm" id="close-drawer">Close</button></div>
      </div>`;
      if (state.bookmarks.length === 0) {
        html += `<div class="empty">No bookmarks yet. Press Ctrl+D or click the star to save a page.</div>`;
      } else {
        for (const bm of state.bookmarks) {
          html += `<div class="list-item" data-open="${esc(bm.url)}">
            <div class="item-meta">
              <div class="item-title">${esc(bm.title)}</div>
              <div class="item-url">${esc(bm.url)}</div>
            </div>
            <button class="btn-sm" data-rm="${esc(bm.url)}">Remove</button>
          </div>`;
        }
      }
      drawer.innerHTML = html;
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
      let html = `<div class="drawer-head">
        <span class="drawer-title">History (${state.history.length})</span>
        <div class="drawer-actions">
          <button class="btn-sm" id="clear-history">Clear History</button>
          <button class="btn-sm" id="close-drawer">Close</button>
        </div>
      </div>`;
      if (state.history.length === 0) {
        html += `<div class="empty">No browsing history yet.</div>`;
      } else {
        for (const item of state.history.slice(0, 100)) {
          html += `<div class="list-item" data-open="${esc(item.url)}">
            <div class="item-meta">
              <div class="item-title">${esc(item.title)}</div>
              <div class="item-url">${esc(item.url)}</div>
            </div>
          </div>`;
        }
      }
      drawer.innerHTML = html;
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
      <div class="toggle-row">
        <div>
          <div>Ad &amp; Tracker Blocker</div>
          <div class="toggle-desc">Blocks known ad networks, trackers, and strips tracking URL parameters. Blocked this session: ${state.blocked_count}</div>
        </div>
        <button class="btn-sm" id="toggle-ads">${state.block_ads_trackers ? 'ON' : 'OFF'}</button>
      </div>
      <div class="toggle-row">
        <div>
          <div>HTTPS-Only Mode</div>
          <div class="toggle-desc">Automatically upgrades public HTTP requests to HTTPS (localhost and LAN exempted).</div>
        </div>
        <button class="btn-sm" id="toggle-https">${state.https_only ? 'ON' : 'OFF'}</button>
      </div>`;
      drawer.querySelector('#close-drawer').onclick = closePanel;
      drawer.querySelector('#toggle-ads').onclick = () => send({ cmd: 'toggle_ads_blocker' });
      drawer.querySelector('#toggle-https').onclick = () => send({ cmd: 'toggle_https_only' });
    }
  }

  window.__gbrowserUpdate = function(nextState) {
    state = nextState;
    renderTabs();
    const omnibox = document.getElementById('omnibox');
    if (document.activeElement !== omnibox) {
      omnibox.value = state.current_url || '';
    }
    const lock = document.getElementById('lock-badge');
    if (state.is_https) {
      lock.textContent = 'HTTPS';
      lock.className = 'lock secure';
    } else if (!state.current_url) {
      lock.textContent = 'HOME';
      lock.className = 'lock';
    } else {
      lock.textContent = 'HTTP';
      lock.className = 'lock';
    }
    document.getElementById('btn-star').innerHTML = state.is_bookmarked ? '&#9733;' : '&#9734;';
    document.getElementById('shield-count').textContent = String(state.blocked_count || 0);
    if (openPanel) renderDrawer();
  };

  window.__gbrowserFocusOmnibox = function() {
    closePanel();
    const omnibox = document.getElementById('omnibox');
    omnibox.focus();
    omnibox.select();
  };

  window.__gbrowserTogglePanel = function(name) {
    setPanel(name);
  };

  document.getElementById('omnibox-form').onsubmit = (e) => {
    e.preventDefault();
    const input = document.getElementById('omnibox').value;
    closePanel();
    document.getElementById('omnibox').blur();
    send({ cmd: 'navigate', input });
  };
  document.getElementById('btn-back').onclick = () => { closePanel(); send({ cmd: 'back' }); };
  document.getElementById('btn-forward').onclick = () => { closePanel(); send({ cmd: 'forward' }); };
  document.getElementById('btn-reload').onclick = () => { closePanel(); send({ cmd: 'reload' }); };
  document.getElementById('btn-home').onclick = () => { closePanel(); send({ cmd: 'home' }); };
  document.getElementById('btn-star').onclick = () => send({ cmd: 'toggle_bookmark' });
  document.getElementById('btn-bookmarks').onclick = () => setPanel('bookmarks');
  document.getElementById('btn-history').onclick = () => setPanel('history');
  document.getElementById('btn-shields').onclick = () => setPanel('shields');

  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { closePanel(); return; }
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
</html>"#
}

pub fn newtab_html() -> &'static str {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>New Tab - GBrowser</title>
<style>
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    min-height: 100vh;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #141519;
    color: #e6e8ec;
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    padding: 24px;
  }
  .wrap { width: 100%; max-width: 560px; text-align: center; }
  h1 { font-size: 28px; font-weight: 600; letter-spacing: 0.4px; margin-bottom: 8px; }
  .sub { font-size: 13px; color: #959cad; margin-bottom: 24px; }
  form { display: flex; gap: 8px; }
  input {
    flex: 1;
    height: 42px;
    padding: 0 14px;
    border-radius: 8px;
    border: 1px solid #2f3340;
    background: #1c1e24;
    color: #f3f4f6;
    font-size: 14px;
    outline: none;
  }
  input:focus { border-color: #5b7cfa; }
  button {
    height: 42px;
    padding: 0 18px;
    border-radius: 8px;
    border: 1px solid #353a48;
    background: #252935;
    color: #f3f4f6;
    font-size: 14px;
    cursor: pointer;
  }
  button:hover { background: #303545; }
  .hints {
    margin-top: 20px;
    font-size: 12px;
    color: #82899b;
    line-height: 1.7;
  }
</style>
</head>
<body>
  <div class="wrap">
    <h1>GBrowser</h1>
    <p class="sub">Lightweight Rust browser with built-in ad/tracker blocking and HTTPS-Only mode.</p>
    <form id="search-form">
      <input id="q" type="text" autofocus autocomplete="off" placeholder="Search DuckDuckGo or enter a website URL..." />
      <button type="submit">Go</button>
    </form>
    <div class="hints">
      Ctrl+T New Tab &middot; Ctrl+W Close Tab &middot; Ctrl+L Address Bar &middot; Ctrl+D Bookmark &middot; Ctrl+B Bookmarks &middot; Ctrl+H History
    </div>
  </div>
<script>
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
</html>"#
}
