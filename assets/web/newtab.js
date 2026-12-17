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
      window.location.href = 'https://www.google.com/search?q=' + encodeURIComponent(raw);
    }
  };
