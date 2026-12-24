// Before the first paint: the styles may count on the scripts. `js` goes again when nothing can be
// drawn (paper.js), `on` stays.
document.documentElement.classList.add("js", "on");
