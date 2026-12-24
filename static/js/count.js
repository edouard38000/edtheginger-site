// Counts visits, signups, confirmed signups, free-app clicks and email copies, each with where the
// visitor came from. No cookie, nothing stored on the device. The numbers go to the GoatCounter
// address in this script's `data-count` (`goatcounter` in config.toml); without one, nothing is sent. content/privacy.md says the same to the visitor.
// The source goes from page to page as `?ref=` on the site's own links, and leaves the address bar at once.
// shortcut: a reload or a link opened in a new tab counts as "direct", since nothing is stored; keep the
// source in the address if "direct" ever hides too much.
(function () {
  "use strict";

  var KNOWN = [
    ["instagram", /(^|\.)instagram\.com$/], ["tiktok", /(^|\.)tiktok\.com$/], ["youtube", /(^|\.)(youtube\.com|youtu\.be)$/],
    ["linkedin", /(^|\.)(linkedin\.com|lnkd\.in)$/], ["x", /(^|\.)(x\.com|twitter\.com|t\.co)$/], ["google", /(^|\.)google\.[a-z.]+$/],
  ];

  function named(text) {
    return text.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 32).replace(/-+$/, "");
  }

  // Where the visitor came from: the address says it, else the app they are in (Instagram and TikTok
  // open links in their own browser, often without a referrer), else the page before, else "direct".
  // tests/counting.rs runs it in Node.
  function sourceOf(search, referrer, host, agent) {
    var given = named(new URLSearchParams(search).get("ref") || "");
    if (given) return given;
    if (/Instagram/.test(agent)) return "instagram";
    if (/TikTok|musical_ly|BytedanceWebview/i.test(agent)) return "tiktok";
    var from = "";
    try { from = new URL(referrer).hostname; } catch (error) { /* no page before */ }
    if (!from || from === host) return "direct";
    var known = KNOWN.filter(function (site) { return site[1].test(from); })[0];
    return known ? known[0] : named(from.replace(/^www\./, "")) || "direct";
  }

  // One count, as GoatCounter takes it: the page or the event, and the source.
  function countUrl(at, path, source, isEvent) {
    var url = new URL(at);
    url.searchParams.set("p", path);
    url.searchParams.set("r", source);
    if (isEvent) url.searchParams.set("e", "true");
    return url.href;
  }

  if (typeof module !== "undefined") {
    module.exports = { sourceOf: sourceOf, countUrl: countUrl };
    return;
  }

  var at = document.currentScript.dataset.count;
  var source = sourceOf(location.search, document.referrer, location.hostname, navigator.userAgent);

  function send(path, isEvent) {
    if (!at || !navigator.sendBeacon) return;
    navigator.sendBeacon(countUrl(at, path, source, isEvent));
  }

  // static/js/eds-daily.js calls it when a signup went through, or the email was copied.
  window.count = function (name) { send(name, true); };

  var here = new URL(location.href);
  if (here.searchParams.has("ref")) {
    here.searchParams.delete("ref");
    history.replaceState(history.state, "", here);
  }
  // The signup carries it to the confirmed page, so both are counted under the same one.
  document.querySelectorAll(".ask input[name=source]").forEach(function (input) { input.value = source; });

  send(location.pathname, false);
  if (/\/daily\/confirmed\/$/.test(location.pathname)) send("confirmed", true);

  document.addEventListener("click", function (event) {
    var link = event.target.closest("a[href]");
    var counted = event.target.closest("[data-event]");
    if (counted) send(counted.dataset.event, true);
    if (!link || source === "direct" || link.origin !== location.origin || link.pathname === location.pathname) return;
    var url = new URL(link.href);
    url.searchParams.set("ref", source);
    link.href = url.href;
  });
})();
