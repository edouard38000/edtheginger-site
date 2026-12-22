// Videos page. Self-hosted, no dependency.
// The Format links show one Format at a time, without leaving the page.
(function () {
  "use strict";

  var root = document.querySelector(".videos");
  if (!root) return;

  var groups = Array.prototype.slice.call(root.querySelectorAll(".videos__group"));
  var formatLinks = Array.prototype.slice.call(root.querySelectorAll("[data-format-group]"));

  root.classList.add("videos--enhanced");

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
      showFormat(groupId);
      var address = groupId ? "#" + groupId : window.location.pathname + window.location.search;
      window.history.replaceState(null, "", address);
    });
  });

  window.addEventListener("hashchange", function () {
    showFormat(window.location.hash.slice(1));
  });

  showFormat(window.location.hash.slice(1));
})();
