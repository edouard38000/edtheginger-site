// PROTOTYPE. Wires the screens: pictures, channels, scroll, hover, copy.
(function () {
  "use strict";
  var ART = { news: document.querySelector(".dir-d") ? "rooster" : "shell", repos: "box", deals: "coin", papers: "book" };
  var PLACE = { shell: 1, rooster: .95, box: .92, coin: .88, book: .94, portrait: 1 };
  function url(n) { return "/d/img/" + n + ".webp"; }
  function painter(canvas, name) {
    var a = canvas.dataset.at.split(",").map(Number);
    return picture(url(name)).then(function (img) {
      return function (ctx, w, h) {
        var o = w < 700 && a.length > 3 ? 3 : 0;
        object(img, { x: a[o], y: a[o + 1], size: a[o + 2] * (PLACE[name] || 1), wide: o ? .86 : .6, light: name === "portrait" ? 1.05 : 1.12 })(ctx, w, h);
      };
    });
  }
  document.querySelectorAll("canvas[data-crt]").forEach(function (c) {
    var s = crt(c, { fade: (c.dataset.fade || "24,24,24,24").split(",").map(Number) });
    if (!s) return; c.screen = s;
    painter(c, c.dataset.crt).then(function (p) { s.show(p); });
  });
  // Channels.
  document.querySelectorAll("[data-set]").forEach(function (set) {
    var glass = set.querySelector("canvas[data-channels]"); var on = "news";
    function tune(k) {
      if (k === on) return; on = k;
      set.querySelectorAll("[data-channel]").forEach(function (b) { b.setAttribute("aria-pressed", String(b.dataset.channel === k)); });
      set.querySelectorAll("[data-lead]").forEach(function (l) { l.hidden = l.dataset.lead !== k; });
      if (glass && glass.screen) painter(glass, ART[k]).then(function (p) { if (on === k) glass.screen.show(p); });
    }
    var follow = set.hasAttribute("data-follow");
    set.querySelectorAll("[data-channel]").forEach(function (b) {
      b.addEventListener("click", function () {
        if (follow) { var p = document.getElementById(b.dataset.channel); p.scrollIntoView({ behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" }); }
        tune(b.dataset.channel);
      });
    });
    if (follow) {
      var parts = [].slice.call(set.querySelectorAll("[data-part]"));
      addEventListener("scroll", function () {
        var line = innerHeight * .45, k = null; parts.forEach(function (p) { if (p.getBoundingClientRect().top < line) k = p.dataset.part; });
        if (k) tune(k);
      }, { passive: true });
    }
    if (set.hasAttribute("data-hover")) set.querySelectorAll("[data-row]").forEach(function (r) {
      ["pointerenter", "focusin"].forEach(function (n) { r.addEventListener(n, function () { tune(r.dataset.row); }); });
    });
  });
  // The Hero video through the glass.
  var v = document.querySelector(".hero__video"), g = document.querySelector("canvas[data-video]");
  if (v && g) {
    var s = crt(g, { fade: [0, 0, 0, 0] }), started = false;
    var go = function () { if (!started) { started = true; s.show(cover(v, [.5, .3, .27])); (function loop() { v.requestVideoFrameCallback(function () { s.redraw(); loop(); }); })(); } };
    picture((document.querySelector(".hero__poster img") || {}).currentSrc).then(function (i) { if (!started) s.show(cover(i, [.5, .3, .27])); });
    v.requestVideoFrameCallback(go);
  }
  document.querySelectorAll("[data-copy-text]").forEach(function (b) {
    b.addEventListener("click", function () { navigator.clipboard.writeText(b.dataset.copyText).then(function () { b.textContent = "Copied"; }); });
  });
})();
