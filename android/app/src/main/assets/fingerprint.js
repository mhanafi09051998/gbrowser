var seed = (Math.random() * 1e9) | 0;
function rnd() {
  seed = (seed * 1664525 + 1013904223) | 0;
  return (seed >>> 8) & 3;
}
function def(obj, prop, val) {
  try {
    Object.defineProperty(obj, prop, { get: function () { return val; }, configurable: true });
  } catch (e) {}
}
try {
  var origGet = CanvasRenderingContext2D.prototype.getImageData;
  var perturb = function (img) {
    var d = img.data;
    for (var i = 0; i < d.length; i += 244) { d[i] = (d[i] + rnd()) & 255; }
    return img;
  };
  CanvasRenderingContext2D.prototype.getImageData = function () {
    return perturb(origGet.apply(this, arguments));
  };
  var noisyCopy = function (c) {
    try {
      if (!c.width || !c.height) { return c; }
      var t = document.createElement('canvas');
      t.width = c.width;
      t.height = c.height;
      var x = t.getContext('2d');
      x.drawImage(c, 0, 0);
      x.putImageData(perturb(origGet.call(x, 0, 0, c.width, c.height)), 0, 0);
      return t;
    } catch (e) { return c; }
  };
  var origURL = HTMLCanvasElement.prototype.toDataURL;
  HTMLCanvasElement.prototype.toDataURL = function () {
    return origURL.apply(noisyCopy(this), arguments);
  };
  var origBlob = HTMLCanvasElement.prototype.toBlob;
  HTMLCanvasElement.prototype.toBlob = function () {
    return origBlob.apply(noisyCopy(this), arguments);
  };
} catch (e) {}
try {
  var origChannel = AudioBuffer.prototype.getChannelData;
  AudioBuffer.prototype.getChannelData = function () {
    var d = origChannel.apply(this, arguments);
    if (!this.__gbn) {
      this.__gbn = true;
      for (var i = 0; i < d.length; i += 100) { d[i] += (rnd() - 1.5) * 1e-7; }
    }
    return d;
  };
} catch (e) {}
try {
  var maskGl = function (proto) {
    if (!proto) { return; }
    var og = proto.getParameter;
    proto.getParameter = function (p) {
      if (p === 37445) { return 'Google Inc.'; }
      if (p === 37446) { return 'ANGLE (Generic GPU)'; }
      return og.apply(this, arguments);
    };
  };
  maskGl(window.WebGLRenderingContext && WebGLRenderingContext.prototype);
  maskGl(window.WebGL2RenderingContext && WebGL2RenderingContext.prototype);
} catch (e) {}
try {
  def(Navigator.prototype, 'hardwareConcurrency', 4);
  def(Navigator.prototype, 'deviceMemory', 4);
  def(Navigator.prototype, 'languages', ['en-US', 'en']);
  def(Navigator.prototype, 'getBattery', undefined);
  def(Navigator.prototype, 'connection', undefined);
} catch (e) {}
