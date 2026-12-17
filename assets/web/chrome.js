  let state = null;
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
      el.onclick = () => send({ cmd: 'switch_tab', id: tab.id });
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
    add.onclick = () => send({ cmd: 'new_tab' });
    container.appendChild(add);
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

    const sec = document.getElementById('sec-chip');
    if (state.is_https) {
      sec.className = 'sec-chip secure';
      sec.title = 'Secure HTTPS connection';
      sec.innerHTML = SVG_LOCK;
    } else if (!state.current_url) {
      sec.className = 'sec-chip';
      sec.title = 'Search Google or type a URL';
      sec.innerHTML = SVG_SEARCH;
    } else {
      sec.className = 'sec-chip warn';
      sec.title = 'Unencrypted HTTP connection';
      sec.innerHTML = SVG_WARN;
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

    document.getElementById('btn-shields').classList.toggle('active', state.open_panel === 'shields');
    document.getElementById('btn-bookmarks').classList.toggle('active', state.open_panel === 'bookmarks');
    document.getElementById('btn-history').classList.toggle('active', state.open_panel === 'history');

    const themeBtn = document.getElementById('btn-theme');
    themeBtn.innerHTML = state.theme === 'light' ? SVG_MOON : SVG_SUN;
    themeBtn.title = state.theme === 'light' ? 'Switch to Dark Mode' : 'Switch to Light Mode';
  };

  window.__gbrowserCounters = function(c) {
    if (!state) return;
    state.blocked_count = c.blocked_count;
    state.shield_counts = c.shield_counts;
    document.getElementById('shield-count').textContent = String(c.blocked_count || 0);
  };

  window.__gbrowserFocusOmnibox = function() {
    const omnibox = document.getElementById('omnibox');
    omnibox.focus();
    omnibox.select();
    updateClearBtn();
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
    omniboxEl.blur();
    send({ cmd: 'navigate', input });
  };
  document.getElementById('tabs').ondblclick = (e) => {
    if (e.target.id === 'tabs') {
      send({ cmd: 'new_tab' });
    }
  };
  document.getElementById('btn-back').onclick = () => send({ cmd: 'back' });
  document.getElementById('btn-forward').onclick = () => send({ cmd: 'forward' });
  document.getElementById('btn-reload').onclick = () => send({ cmd: 'reload' });
  document.getElementById('btn-home').onclick = () => send({ cmd: 'home' });
  document.getElementById('btn-star').onclick = () => send({ cmd: 'toggle_bookmark' });
  document.getElementById('btn-shields').onclick = () => send({ cmd: 'toggle_panel', panel: 'shields' });
  document.getElementById('btn-bookmarks').onclick = () => send({ cmd: 'toggle_panel', panel: 'bookmarks' });
  document.getElementById('btn-history').onclick = () => send({ cmd: 'toggle_panel', panel: 'history' });
  document.getElementById('btn-theme').onclick = () => send({ cmd: 'toggle_theme' });
  document.getElementById('btn-menu').onclick = () => send({ cmd: 'toggle_menu' });

  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      if (document.activeElement === omniboxEl && state) {
        omniboxEl.value = state.current_url || '';
        omniboxEl.blur();
      } else {
        send({ cmd: 'close_panel' });
      }
      return;
    }
    if (e.ctrlKey && !e.altKey) {
      const k = e.key.toLowerCase();
      if (k === 't') { e.preventDefault(); send({ cmd: 'new_tab' }); }
      else if (k === 'w') { e.preventDefault(); if (state) send({ cmd: 'close_tab', id: state.active_tab_id }); }
      else if (k === 'l') { e.preventDefault(); window.__gbrowserFocusOmnibox(); }
      else if (k === 'r') { e.preventDefault(); send({ cmd: 'reload' }); }
      else if (k === 'd') { e.preventDefault(); send({ cmd: 'toggle_bookmark' }); }
      else if (k === 'b') { e.preventDefault(); send({ cmd: 'toggle_panel', panel: 'bookmarks' }); }
      else if (k === 'h') { e.preventDefault(); send({ cmd: 'toggle_panel', panel: 'history' }); }
      else if (k === 'n') { e.preventDefault(); send({ cmd: e.shiftKey ? 'new_private_window' : 'new_window' }); }
      else if (k === 'f') { e.preventDefault(); send({ cmd: 'find_open' }); }
      else if (k === 'p') { e.preventDefault(); send({ cmd: 'print' }); }
      else if (e.key === '+' || e.key === '=') { e.preventDefault(); send({ cmd: 'zoom_in' }); }
      else if (e.key === '-' || e.key === '_') { e.preventDefault(); send({ cmd: 'zoom_out' }); }
      else if (e.key === '0') { e.preventDefault(); send({ cmd: 'zoom_reset' }); }
      else if (e.key === 'Delete' && e.shiftKey) { e.preventDefault(); send({ cmd: 'confirm_delete_browsing_data' }); }
    } else if (e.key === 'F11') {
      e.preventDefault(); send({ cmd: 'fullscreen' });
    } else if (e.key === 'F5') {
      e.preventDefault(); send({ cmd: 'reload' });
    } else if (e.altKey && e.key === 'ArrowLeft') {
      e.preventDefault(); send({ cmd: 'back' });
    } else if (e.altKey && e.key === 'ArrowRight') {
      e.preventDefault(); send({ cmd: 'forward' });
    }
  });
