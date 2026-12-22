// Videos page. Self-hosted, no dependency.
// The Format links show one Format at a time, without leaving the page.
(function () {
  "use strict";

  var root = document.querySelector(".videos");
  if (!root) return;

  var groups = Array.prototype.slice.call(root.querySelectorAll(".videos__group"));
  var formatLinks = Array.prototype.slice.call(root.querySelectorAll("[data-format-group]"));

  root.classList.add("videos--enhanced");

  function current() {
    return formatLinks.filter(function (link) { return link.hasAttribute("aria-current"); })[0];
  }

  function showFormat(groupId) {
    var known = groups.some(function (group) { return group.id === groupId; });
    if (!known) groupId = "";
    groups.forEach(function (group) {
      group.hidden = groupId !== "" && group.id !== groupId;
    });
    formatLinks.forEach(function (link) {
      if (link.getAttribute("data-format-group") === groupId) {
        link.setAttribute("aria-current", "true");
      } else {
        link.removeAttribute("aria-current");
      }
    });
  }

  formatLinks.forEach(function (link) {
    link.addEventListener("click", function (event) {
      event.preventDefault();
      var groupId = link.getAttribute("data-format-group");
      var last = current();
      showFormat(groupId);
      // The fill slides to this link and its Videos come in from the same side
      // (static/js/motion.js; with "reduce motion" they are just there).
      if (window.motion && last && last !== link) {
        window.motion.slide(last, link);
        var side = formatLinks.indexOf(link) > formatLinks.indexOf(last) ? 16 : -16;
        window.motion.enter(groups.filter(function (group) { return !group.hidden; }), side);
      }
      var address = groupId ? "#" + groupId : window.location.pathname + window.location.search;
      window.history.replaceState(null, "", address);
    });
  });

  window.addEventListener("hashchange", function () {
    showFormat(window.location.hash.slice(1));
  });

  showFormat(window.location.hash.slice(1));
})();
