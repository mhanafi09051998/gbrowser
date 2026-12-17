(function () {
  const bar = document.createElement('div');
  bar.className = 'update-banner';
  bar.innerHTML = '<span id="upd-text"></span><button id="upd-act"></button><button id="upd-x" title="Dismiss">x</button>';
  document.body.appendChild(bar);
  const text = bar.querySelector('#upd-text');
  const act = bar.querySelector('#upd-act');
  const send = (p) => window.ipc && window.ipc.postMessage(JSON.stringify(p));
  let hideTimer = null;
  act.onclick = () => send({ cmd: 'install_update' });
  bar.querySelector('#upd-x').onclick = () => {
    bar.classList.remove('show');
    send({ cmd: 'dismiss_update' });
  };
  function show(msg, label, auto) {
    clearTimeout(hideTimer);
    text.textContent = msg;
    act.textContent = label || '';
    act.style.display = label ? '' : 'none';
    bar.classList.add('show');
    if (auto) hideTimer = setTimeout(() => bar.classList.remove('show'), auto);
  }
  window.__gbrowserCheckUpdates = () => send({ cmd: 'check_for_updates' });
  window.__gbrowserUpdateBanner = function (e) {
    if (e.kind === 'available') show('GBrowser ' + e.text + ' is available', 'Update now');
    else if (e.kind === 'downloading') show('Downloading and verifying update...', '');
    else if (e.kind === 'uptodate') show('GBrowser is up to date (' + e.text + ')', '', 4000);
    else if (e.kind === 'failed') show('Update failed: ' + e.text, '', 6000);
  };
})();
