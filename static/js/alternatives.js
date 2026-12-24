// The Free tools page. Self-hosted, no dependency.
//   - the search box finds a paid app by its name, or by the name or the category of a free one;
//   - the savings calculator adds up what the ticked paid apps cost a year.
// Without this script both are hidden and every paid app shows with its free tools.
// The three functions at the top touch no page: tests/alternatives.rs runs them in Node.
(function () {
  "use strict";

  // Lower case, no accents, so "ecran" finds "Écran".
  function plain(text) {
    return text.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  }

  // Every word of the query is somewhere in the text, in any order.
  function matches(query, text) {
    var searched = plain(text);
    return plain(query).split(/\s+/).every(function (word) {
      return searched.indexOf(word) >= 0;
    });
  }

  // What the ticked apps cost a year: "$144 + €79.90". Whole cents, one sum per currency: a dollar
  // and a euro are never added together.
  function yearly(apps) {
    var sums = {};
    apps.forEach(function (app) {
      sums[app.currency] = (sums[app.currency] || 0) + app.yearCents;
    });
    return Object.keys(sums).sort().reverse().map(function (currency) {
      return (sums[currency] / 100).toLocaleString("en-US", {
        style: "currency",
        currency: currency,
        minimumFractionDigits: sums[currency] % 100 === 0 ? 0 : 2,
      });
    }).join(" + ");
  }

  if (typeof module !== "undefined") module.exports = { matches: matches, yearly: yearly };
  if (typeof document === "undefined") return;

  var list = document.getElementById("apps");
  if (!list) return;

  var apps = [].slice.call(list.querySelectorAll("[data-app]"));
  var boxes = [].slice.call(list.querySelectorAll("[data-year-cents]"));
  var search = document.getElementById("alt-search");
  var more = document.querySelector("[data-savings-more]");
  var count = document.querySelector("[data-find-count]");
  var bill = document.getElementById("bill");
  var total = bill.querySelector("[data-savings-total]");
  var what = bill.querySelector("[data-savings-what]");
  var clear = bill.querySelector("[data-savings-clear]");
  var lock = document.querySelector(".cancel__lock");
  var whole = false;

  document.querySelectorAll("[data-needs-js]").forEach(function (element) { element.hidden = false; });

  // The best-known apps show first, the rest after "Show all" or in a search. A ticked one never hides.
  function find() {
    var query = search.value.trim();
    var shown = apps.filter(function (app) {
      var box = app.querySelector(".sub__box");
      var fits = query ? matches(query, app.dataset.search) : whole || !("more" in app.dataset) || (box && box.checked);
      app.hidden = !fits;
      return fits;
    }).length;
    more.hidden = whole || query !== "" || shown === apps.length;
    count.textContent = query === "" ? "" : shown === 0 ? "Nothing here for that yet." : shown + (shown === 1 ? " app" : " apps");
  }

  function add() {
    var ticked = boxes.filter(function (box) { return box.checked; });
    boxes.forEach(function (box) { box.closest("[data-app]").classList.toggle("sub--off", box.checked); });
    bill.classList.toggle("total--on", ticked.length > 0);
    clear.hidden = ticked.length === 0;
    what.textContent = ticked.length === 0 ? "Tick what you pay for" : ticked.length + (ticked.length === 1 ? " app" : " apps") + ": you could save up to";
    total.textContent = ticked.length === 0 ? "$0" : yearly(ticked.map(function (box) {
      return { currency: box.dataset.currency, yearCents: Number(box.dataset.yearCents) };
    }));
    // The padlock opens with the first one: its orange shackle is what paper.js keeps for a click.
    var print = lock && lock._p;
    if (!print) return;
    if (ticked.length > 0 && !lock.classList.contains("on")) print.load().then(function () { print.dev = 1; print.orange(); });
    if (ticked.length === 0 && print.tex) { print.off(); print.draw(print.ink, 0); }
  }

  search.addEventListener("input", find);
  list.addEventListener("change", add);
  clear.addEventListener("click", function () {
    boxes.forEach(function (box) { box.checked = false; });
    add();
    find();
    search.focus({ preventScroll: true });
  });
  more.addEventListener("click", function () {
    whole = true;
    var first = apps.filter(function (app) { return app.hidden; })[0];
    find();
    var target = first && first.querySelector("input, a");
    if (target) target.focus({ preventScroll: true });
  });
  // The browser may bring back what was ticked and typed.
  add();
  find();
})();
