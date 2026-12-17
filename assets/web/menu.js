(function () {
  const $ = (id) => document.getElementById(id);
  const send = (p) => window.ipc && window.ipc.postMessage(JSON.stringify(p));
  const menu = $('menu'), find = $('find'), input = $('find-input');
  const del = $('delete-data');
  let mode = null;

  function setText(id, v) { $(id).textContent = v; }

  window.__gbMenuUpdate = (s) => {
    if (mode !== s.mode) {
      mode = s.mode;
      menu.classList.toggle('hidden', mode !== 'menu');
      find.classList.toggle('hidden', mode !== 'find');
      $('backdrop').classList.toggle('hidden', mode !== 'menu');
      if (mode === 'find') input.focus();
    }
    setText('sidebar-state', s.sidebar_on ? 'On' : 'Off');
    setText('zoom-pct', s.zoom_pct + '%');
    setText('about-version', 'v' + s.version + (s.private ? ' (private window)' : ''));
    $('saver-switch').classList.toggle('on', s.memory_saver);
    const list = $('mem-list');
    list.textContent = '';
    for (const t of s.tabs) {
      const row = document.createElement('div');
      row.className = 'mem-row';
      const name = document.createElement('span');
      name.className = 't';
      name.textContent = (t.active ? '● ' : '') + (t.title || 'Tab');
      const st = document.createElement('span');
      st.className = 's';
      const mb = t.mem_mb == null ? '' : ' ~' + t.mem_mb + ' MB';
      st.textContent = t.state === 'active' ? mb.trim() || 'active' : t.state;
      row.append(name, st);
      list.append(row);
    }
  };

  function resetDelete() {
    del.classList.remove('confirm');
    del.querySelector('.label').textContent = 'Delete browsing data';
  }

  menu.addEventListener('click', (e) => {
    const el = e.target.closest('[data-cmd], #delete-data');
    if (!el) return;
    if (el === del) {
      if (!del.classList.contains('confirm')) {
        del.classList.add('confirm');
        del.querySelector('.label').textContent = 'Click again to confirm';
        return;
      }
      resetDelete();
      send({ cmd: 'delete_browsing_data' });
      send({ cmd: 'close_menu' });
      return;
    }
    const cmd = el.dataset.cmd;
    const keepOpen = ['zoom_in', 'zoom_out', 'zoom_reset', 'fullscreen', 'toggle_memory_saver'];
    if (el.dataset.panel) send({ cmd, panel: el.dataset.panel });
    else send({ cmd });
    if (!keepOpen.includes(cmd) && cmd !== 'toggle_sidebar' && cmd !== 'print' &&
        cmd !== 'find_open' && cmd !== 'new_window' && cmd !== 'new_private_window' &&
        cmd !== 'open_downloads' && cmd !== 'exit_app') {
      send({ cmd: 'close_menu' });
    }
  });

  $('backdrop').addEventListener('mousedown', () => send({ cmd: 'close_menu' }));

  const query = (backwards) => {
    if (input.value) send({ cmd: 'find_query', text: input.value, backwards });
  };
  input.addEventListener('input', () => query(false));
  input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') { e.preventDefault(); query(e.shiftKey); }
  });
  $('find-next').onclick = () => query(false);
  $('find-prev').onclick = () => query(true);
  $('find-close').onclick = () => send({ cmd: 'find_close' });

  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') send({ cmd: mode === 'find' ? 'find_close' : 'close_menu' });
  });
})();
