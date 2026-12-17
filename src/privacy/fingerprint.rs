const SCRIPT: &str = r#"
(function () {
  if (window.__gbShield) return;
  try { Object.defineProperty(window, '__gbShield', { value: true }); } catch (_) {}
  var def = function (obj, name, val) {
    try { Object.defineProperty(obj, name, { get: function () { return val; }, configurable: true }); } catch (_) {}
  };
  def(navigator, 'globalPrivacyControl', true);
  def(navigator, 'doNotTrack', '1');
  def(navigator, 'hardwareConcurrency', 4);
  def(navigator, 'deviceMemory', 8);
  def(navigator, 'languages', Object.freeze(['en-US', 'en']));
  def(navigator, 'language', 'en-US');
  def(navigator, 'maxTouchPoints', 0);
  def(navigator, 'webdriver', false);
  def(navigator, 'plugins', []);
  def(navigator, 'mimeTypes', []);

  var seed = (Math.random() * 0xffffffff) >>> 0;
  var next = function () {
    seed ^= seed << 13; seed >>>= 0; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0;
    return seed;
  };

  var noisy = function (data) {
    var n = Math.min(data.length >> 2, 16);
    for (var i = 0; i < n; i++) {
      var idx = (next() % (data.length >> 2)) << 2;
      data[idx] = data[idx] ^ 1;
    }
    return data;
  };

  try {
    var ctx2d = CanvasRenderingContext2D.prototype;
    var origGet = ctx2d.getImageData;
    ctx2d.getImageData = function () {
      var img = origGet.apply(this, arguments);
      noisy(img.data);
      return img;
    };
    var withNoise = function (canvas) {
      try {
        var c = canvas.getContext('2d');
        if (!c || !canvas.width || !canvas.height) return;
        var img = origGet.call(c, 0, 0, Math.min(canvas.width, 64), Math.min(canvas.height, 64));
        noisy(img.data);
        c.putImageData(img, 0, 0);
      } catch (_) {}
    };
    ['toDataURL', 'toBlob'].forEach(function (m) {
      var orig = HTMLCanvasElement.prototype[m];
      HTMLCanvasElement.prototype[m] = function () {
        withNoise(this);
        return orig.apply(this, arguments);
      };
    });
  } catch (_) {}

  try {
    var patchGl = function (proto) {
      var orig = proto.getParameter;
      proto.getParameter = function (p) {
        if (p === 37445) return 'Google Inc.';
        if (p === 37446) return 'ANGLE (Generic Renderer)';
        return orig.apply(this, arguments);
      };
    };
    if (window.WebGLRenderingContext) patchGl(WebGLRenderingContext.prototype);
    if (window.WebGL2RenderingContext) patchGl(WebGL2RenderingContext.prototype);
  } catch (_) {}

  try {
    var origChan = AudioBuffer.prototype.getChannelData;
    AudioBuffer.prototype.getChannelData = function () {
      var d = origChan.apply(this, arguments);
      if (!this.__gbNoised) {
        for (var i = 0; i < d.length; i += 100) d[i] += (next() % 3 - 1) * 1e-7;
        try { Object.defineProperty(this, '__gbNoised', { value: true }); } catch (_) {}
      }
      return d;
    };
    if (window.AnalyserNode) {
      var origF = AnalyserNode.prototype.getFloatFrequencyData;
      AnalyserNode.prototype.getFloatFrequencyData = function (arr) {
        origF.call(this, arr);
        for (var i = 0; i < arr.length; i += 8) arr[i] += (next() % 3 - 1) * 1e-3;
      };
    }
  } catch (_) {}
})();
"#;

pub fn init_script() -> &'static str {
    SCRIPT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_covers_all_surfaces() {
        let s = init_script();
        for needle in ["globalPrivacyControl", "toDataURL", "37445", "getChannelData", "hardwareConcurrency"] {
            assert!(s.contains(needle), "missing {needle}");
        }
    }
}
