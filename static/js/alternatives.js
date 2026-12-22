// The Alternatives page. Self-hosted, no dependency.
//   - the search box and the category links show the matching tools, without leaving the page;
//   - the savings calculator adds up what the ticked paid apps cost a year and lists the tools
//     to use instead.
// Without this script both are hidden, the whole list shows and each category is a link to its page.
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

  var root = document.querySelector(".page-alternatives .alternatives");
  if (!root) return;

  function all(selector) {
    return Array.prototype.slice.call(root.querySelectorAll(selector));
  }

  all("[data-needs-js]").forEach(function (element) { element.hidden = false; });

  // --- Search and categories ----------------------------------------------------------------------
  var box = root.querySelector("#alt-search");
  var filters = all("[data-filter]");
  var tools = all("[data-tool]");
  var groups = all("[data-group]");
  var count = root.querySelector("[data-find-count]");
  var none = root.querySelector("[data-find-none]");
  var category = "";

  function find() {
    var shown = tools.filter(function (tool) {
      var fits = (category === "" || tool.dataset.category === category) && matches(box.value, tool.dataset.search);
      tool.hidden = !fits;
      return fits;
    }).length;
    groups.forEach(function (group) {
      group.hidden = !group.querySelector("[data-tool]:not([hidden])");
    });
    filters.forEach(function (link) {
      if (link.dataset.filter === category) link.setAttribute("aria-current", "true");
      else link.removeAttribute("aria-current");
    });
    count.textContent = shown + (shown === 1 ? " tool" : " tools");
    none.hidden = shown > 0;
  }

  box.addEventListener("input", find);
  filters.forEach(function (link) {
    link.addEventListener("click", function (event) {
      // A new tab still opens the category's own page.
      if (event.metaKey || event.ctrlKey || event.shiftKey) return;
      event.preventDefault();
      category = link.dataset.filter;
      find();
    });
  });
  find();

  // --- The savings calculator ---------------------------------------------------------------------
  var FIRST_SHOWN = 16;
  var boxes = all("[data-year-cents]");
  var swaps = all("[data-swap]");
  var total = root.querySelector("[data-savings-total]");
  var clear = root.querySelector("[data-savings-clear]");
  var more = root.querySelector("[data-savings-more]");

  function countUp() {
    var ticked = boxes.filter(function (input) { return input.checked; });
    var values = ticked.map(function (input) { return input.value; });
    swaps.forEach(function (swap) { swap.hidden = values.indexOf(swap.dataset.swap) < 0; });
    clear.hidden = ticked.length === 0;
    total.textContent = ticked.length === 0 ? "Nothing ticked yet." : yearly(ticked.map(function (input) {
      return { currency: input.dataset.currency, yearCents: Number(input.dataset.yearCents) };
    })) + " a year";
  }

  boxes.forEach(function (input) { input.addEventListener("change", countUp); });
  clear.addEventListener("click", function () {
    boxes.forEach(function (input) { input.checked = false; });
    countUp();
    boxes[0].focus();
  });

  // The best-known apps first, the rest one tap away. A box the browser kept ticked stays in view.
  var rest = boxes.slice(FIRST_SHOWN).filter(function (input) { return !input.checked; });
  if (rest.length > 0) {
    rest.forEach(function (input) { input.parentElement.hidden = true; });
    more.textContent = "Show all " + boxes.length + " apps";
    more.hidden = false;
    more.addEventListener("click", function () {
      rest.forEach(function (input) { input.parentElement.hidden = false; });
      more.hidden = true;
      rest[0].focus();
    });
  }
  countUp();
})();
