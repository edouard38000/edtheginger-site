// Before the first paint: the styles may count on the scripts. `js` goes again when nothing can be
// drawn (paper.js), `on` stays. A script that doesn't arrive takes back what counted on it, so the
// titles, the search and the answers of the game are never left hidden.
document.documentElement.classList.add("js", "on");
addEventListener("error", function (event) {
  var file = event.target.src || "";
  if (/\/paper\.js/.test(file)) document.documentElement.classList.remove("js");
  if (/\/(alternatives|real-or-bs)\.js/.test(file)) document.documentElement.classList.remove("on");
}, true);
