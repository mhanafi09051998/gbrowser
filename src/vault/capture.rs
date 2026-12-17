//! "Save password?" capture. A tiny injected script reports *explicit, user-triggered* form
//! submits through `window.chrome.webview.postMessage`; the host treats every byte of the
//! message as untrusted: the origin is taken from WebView2's own message source (never from the
//! page), sizes are capped, and nothing is stored without the user pressing Save in the native bar.
use super::origin::origin_of;
use super::secret::Secret;
use serde::Deserialize;

const MAX_MSG: usize = 4096;
const MAX_USER: usize = 256;
const MAX_PASS: usize = 1024;

#[derive(Clone)]
pub struct Capture {
    pub origin: String,
    pub username: String,
    pub password: Secret,
}

impl std::fmt::Debug for Capture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Capture").field("origin", &self.origin).field("password", &"<redacted>").finish()
    }
}

#[derive(Deserialize)]
struct Msg {
    k: String,
    #[serde(default)]
    u: String,
    #[serde(default)]
    p: String,
}

/// `source` is the URL WebView2 reports for the sender. Page-supplied origin fields are ignored.
pub fn parse(source: &str, body: &str) -> Option<Capture> {
    if body.len() > MAX_MSG {
        return None;
    }
    let origin = origin_of(source)?;
    let m: Msg = serde_json::from_str(body).ok()?;
    if m.k != "login" || m.p.is_empty() || m.p.chars().count() > MAX_PASS {
        return None;
    }
    let username: String = m.u.chars().filter(|c| !c.is_control()).take(MAX_USER).collect();
    Some(Capture { origin, username, password: Secret::new(m.p) })
}

/// Injected at document start in every frame; it bails out in sub-frames. `__HOOK__` becomes a
/// per-process random property name so pages cannot guess how to call the fill function.
pub fn init_script(hook: &str) -> String {
    SCRIPT.replace("__HOOK__", hook)
}

const SCRIPT: &str = r#"
(function () {
  if (window.top !== window) return;
  var wv; try { wv = window.chrome.webview; } catch (_) {}
  if (!wv || typeof wv.postMessage !== 'function') return;
  var post = wv.postMessage.bind(wv);
  var proto = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value');
  var setVal = proto.set, getVal = proto.get;
  var fire = EventTarget.prototype.dispatchEvent;
  var Ev = Event, qsa = Document.prototype.querySelectorAll, toJson = JSON.stringify;
  var vis = function (e) {
    var r = e.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== 'hidden';
  };
  var all = function (root, sel) { return Array.prototype.filter.call(root.querySelectorAll(sel), vis); };
  var userBefore = function (root, pw) {
    var c = all(root, 'input:not([type]),input[type=text],input[type=email],input[type=tel],input[type=url]');
    var best = null;
    for (var i = 0; i < c.length; i++) {
      if (c[i].compareDocumentPosition(pw) & Node.DOCUMENT_POSITION_FOLLOWING) best = c[i];
    }
    return best;
  };
  document.addEventListener('submit', function (ev) {
    try {
      if (!ev.isTrusted) return;
      var f = ev.target;
      if (!(f instanceof HTMLFormElement)) return;
      var pws = all(f, 'input[type=password]');
      if (pws.length < 1 || pws.length > 2) return;
      var pw = getVal.call(pws[0]);
      if (!pw) return;
      var u = userBefore(f, pws[0]);
      post(toJson({ k: 'login', u: u ? getVal.call(u) : '', p: pw }));
    } catch (_) {}
  }, true);
  var put = function (el, v) {
    setVal.call(el, v);
    fire.call(el, new Ev('input', { bubbles: true }));
    fire.call(el, new Ev('change', { bubbles: true }));
  };
  Object.defineProperty(window, '__HOOK__', { enumerable: false, value: function (o) {
    try {
      if (window.top !== window || location.origin !== o.origin) return 'origin';
      if (location.protocol === 'https:') {
        var res = performance.getEntriesByType('resource');
        for (var i = 0; i < res.length; i++) if (res[i].name.indexOf('http:') === 0) return 'mixed';
      }
      var pws = all(document, 'input[type=password]');
      if (!pws.length) return 'nofield';
      if (o.u) { var u = userBefore(document, pws[0]); if (u) put(u, o.u); }
      put(pws[0], o.p);
      return 'ok';
    } catch (_) { return 'error'; }
  } });
})();
"#;

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "https://login.example.com/signin?next=/";

    #[test]
    fn accepts_a_normal_submit_and_takes_origin_from_source() {
        let c = parse(SRC, r#"{"k":"login","u":"alice","p":"pw-123","origin":"https://evil.com"}"#).unwrap();
        assert_eq!((c.origin.as_str(), c.username.as_str(), c.password.expose()), ("https://login.example.com", "alice", "pw-123"));
        assert!(!format!("{c:?}").contains("pw-123"));
    }

    #[test]
    fn rejects_untrusted_origins_and_garbage() {
        let ok = r#"{"k":"login","u":"a","p":"b"}"#;
        assert!(parse("http://example.com/", ok).is_none(), "plain http");
        assert!(parse("file:///c:/a.html", ok).is_none());
        assert!(parse("about:blank", ok).is_none());
        assert!(parse(SRC, "not json").is_none());
        assert!(parse(SRC, r#"{"k":"other","u":"a","p":"b"}"#).is_none());
        assert!(parse(SRC, r#"{"k":"login","u":"a","p":""}"#).is_none());
        assert!(parse("http://localhost:8080/x", ok).is_some());
    }

    #[test]
    fn enforces_size_limits_and_strips_control_chars() {
        let huge = format!(r#"{{"k":"login","u":"a","p":"{}"}}"#, "x".repeat(MAX_MSG));
        assert!(parse(SRC, &huge).is_none());
        let long_pw = format!(r#"{{"k":"login","u":"a","p":"{}"}}"#, "x".repeat(MAX_PASS + 1));
        assert!(parse(SRC, &long_pw).is_none());
        let long_user = format!(r#"{{"k":"login","u":"{}\u0007b","p":"p"}}"#, "u".repeat(400));
        let c = parse(SRC, &long_user).unwrap();
        assert!(c.username.chars().count() <= MAX_USER && !c.username.contains('\u{7}'));
    }

    #[test]
    fn script_embeds_hook_name() {
        let s = init_script("__gb_abc");
        assert!(s.contains("'__gb_abc'") && !s.contains("__HOOK__"));
    }
}
