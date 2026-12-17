  let state = null;
  let filterQuery = '';

  function send(payload) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify(payload));
    }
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

  function hostLabel(url) {
    try {
      if (url) return new URL(url).hostname;
    } catch (_) {}
    return 'Global Protection';
  }

  function formatRelTime(ts) {
    if (!ts) return '';
    const diff = Math.max(0, Math.floor(Date.now() / 1000) - ts);
    if (diff < 60) return 'Now';
    if (diff < 3600) return `${Math.floor(diff / 60)}m`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h`;
    return new Date(ts * 1000).toLocaleDateString();
  }

  function render() {
    if (!state) return;
    const panel = state.open_panel || 'shields';
    document.getElementById('tab-shields').classList.toggle('active', panel === 'shields');
    document.getElementById('tab-bookmarks').classList.toggle('active', panel === 'bookmarks');
    document.getElementById('tab-history').classList.toggle('active', panel === 'history');

    const root = document.getElementById('content');
    const q = filterQuery.trim().toLowerCase();

    if (panel === 'shields') {
      root.innerHTML = `
        <div class="shield-hero">
          <div class="shield-badge">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
          </div>
          <div>
            <div class="shield-host">${esc(hostLabel(state.current_url))}</div>
            <div class="shield-sub">${state.block_ads_trackers ? 'GBrowser Shields are UP' : 'Ad & tracker blocking is paused'}</div>
          </div>
        </div>
        <div class="stat-card">
          <div>
            <div style="font-weight:600;">Ads &amp; Trackers Blocked</div>
            <div class="stat-label">Blocked across tabs this session</div>
          </div>
          <div class="stat-num">${state.blocked_count}</div>
        </div>
        <div class="stat-card">
          <div class="stat-label">Ads ${state.shield_counts.ads} · Trackers ${state.shield_counts.trackers} · Fingerprinting ${state.shield_counts.fingerprint} · Malware ${state.shield_counts.malware} · Cookies ${state.shield_counts.cookies}</div>
        </div>
        <div class="toggle-card">
          <div>
            <div class="toggle-name">Shields for this site</div>
            <div class="toggle-desc">Turn protection off for ${esc(hostLabel(state.current_url))} only. The page reloads.</div>
          </div>
          <button role="switch" aria-checked="${state.site_shield_on}" class="switch ${state.site_shield_on ? 'on' : ''}" id="toggle-site"></button>
        </div>
        <div class="toggle-card">
          <div>
            <div class="toggle-name">Ad &amp; Tracker Blocker</div>
            <div class="toggle-desc">Blocks known ad/analytics networks and strips tracking URL parameters (utm_*, fbclid, gclid).</div>
          </div>
          <button role="switch" aria-checked="${state.block_ads_trackers}" class="switch ${state.block_ads_trackers ? 'on' : ''}" id="toggle-ads"></button>
        </div>
        <div class="toggle-card">
          <div>
            <div class="toggle-name">HTTPS-Only Mode</div>
            <div class="toggle-desc">Upgrades public HTTP sites to encrypted HTTPS automatically (localhost &amp; LAN exempted).</div>
          </div>
          <button role="switch" aria-checked="${state.https_only}" class="switch ${state.https_only ? 'on' : ''}" id="toggle-https"></button>
        </div>
        <div class="toggle-card">
          <div>
            <div class="toggle-name">Appearance</div>
            <div class="toggle-desc">Current theme: ${state.theme === 'light' ? 'Light Mode' : 'Dark Mode'}</div>
          </div>
          <button class="btn-full" style="width:auto;padding:0 12px;" id="toggle-theme-btn">Switch</button>
        </div>`;
      root.querySelector('#toggle-site').onclick = () => send({ cmd: 'toggle_site_shield' });
      root.querySelector('#toggle-ads').onclick = () => send({ cmd: 'toggle_ads_blocker' });
      root.querySelector('#toggle-https').onclick = () => send({ cmd: 'toggle_https_only' });
      root.querySelector('#toggle-theme-btn').onclick = () => send({ cmd: 'toggle_theme' });
      return;
    }

    if (panel === 'bookmarks') {
      const items = state.bookmarks.filter((b) =>
        !q || b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q)
      );
      let html = `<div class="search-row">
        <input class="filter-input" id="side-filter" type="text" placeholder="Search bookmarks..." value="${esc(filterQuery)}" />
        ${state.current_url ? `<button class="btn-full btn-primary" id="save-current">${state.is_bookmarked ? 'Remove Current Tab' : 'Bookmark Current Tab'}</button>` : ''}
      </div>`;
      if (items.length === 0) {
        html += `<div class="empty">${state.bookmarks.length === 0 ? 'No bookmarks yet.<br/>Click the star in the address bar or press Ctrl+D.' : 'No matching bookmarks.'}</div>`;
      } else {
        for (const bm of items) {
          html += `<div class="list-item" data-open="${esc(bm.url)}">
            <span class="item-avatar">${esc(siteInitial(bm.url, bm.title))}</span>
            <div class="item-meta">
              <div class="item-title">${esc(bm.title)}</div>
              <div class="item-url">${esc(bm.url)}</div>
            </div>
            <button class="rm-btn" data-rm="${esc(bm.url)}" title="Remove">×</button>
          </div>`;
        }
      }
      root.innerHTML = html;
      const fi = root.querySelector('#side-filter');
      fi.oninput = (e) => {
        filterQuery = e.target.value;
        render();
        const f2 = document.getElementById('side-filter');
        if (f2) { f2.focus(); f2.setSelectionRange(filterQuery.length, filterQuery.length); }
      };
      const sc = root.querySelector('#save-current');
      if (sc) sc.onclick = () => send({ cmd: 'toggle_bookmark' });
      root.querySelectorAll('[data-open]').forEach((row) => {
        row.onclick = () => send({ cmd: 'navigate', input: row.dataset.open });
      });
      root.querySelectorAll('[data-rm]').forEach((btn) => {
        btn.onclick = (e) => { e.stopPropagation(); send({ cmd: 'remove_bookmark', url: btn.dataset.rm }); };
      });
      return;
    }

    if (panel === 'history') {
      const items = state.history.filter((h) =>
        !q || h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q)
      );
      let html = `<div class="search-row">
        <input class="filter-input" id="side-filter" type="text" placeholder="Search history..." value="${esc(filterQuery)}" />
        <button class="btn-full" id="clear-history">Clear Browsing History</button>
      </div>`;
      if (items.length === 0) {
        html += `<div class="empty">${state.history.length === 0 ? 'No browsing history yet.' : 'No matching history entries.'}</div>`;
      } else {
        for (const item of items.slice(0, 120)) {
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
      root.innerHTML = html;
      const fi = root.querySelector('#side-filter');
      fi.oninput = (e) => {
        filterQuery = e.target.value;
        render();
        const f2 = document.getElementById('side-filter');
        if (f2) { f2.focus(); f2.setSelectionRange(filterQuery.length, filterQuery.length); }
      };
      root.querySelector('#clear-history').onclick = () => send({ cmd: 'clear_history' });
      root.querySelectorAll('[data-open]').forEach((row) => {
        row.onclick = () => send({ cmd: 'navigate', input: row.dataset.open });
      });
    }
  }

  window.__gbrowserUpdate = function(nextState) {
    const switchedPanel = state && state.open_panel !== nextState.open_panel;
    state = nextState;
    if (switchedPanel) filterQuery = '';
    document.documentElement.setAttribute('data-theme', state.theme === 'light' ? 'light' : 'dark');
    if (document.activeElement?.id !== 'side-filter') {
      render();
    }
  };

  window.__gbrowserCounters = function(c) {
    if (!state) return;
    state.blocked_count = c.blocked_count;
    state.shield_counts = c.shield_counts;
    if (state.open_panel === 'shields' && document.activeElement?.id !== 'side-filter') render();
  };

  document.getElementById('tab-shields').onclick = () => { if (state?.open_panel !== 'shields') send({ cmd: 'toggle_panel', panel: 'shields' }); };
  document.getElementById('tab-bookmarks').onclick = () => { if (state?.open_panel !== 'bookmarks') send({ cmd: 'toggle_panel', panel: 'bookmarks' }); };
  document.getElementById('tab-history').onclick = () => { if (state?.open_panel !== 'history') send({ cmd: 'toggle_panel', panel: 'history' }); };
  document.getElementById('btn-close').onclick = () => send({ cmd: 'close_panel' });

  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      send({ cmd: 'close_panel' });
    }
  });
