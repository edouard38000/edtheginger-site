// The page a "Copy prompt" button of the Ed's Daily email opens, /daily/install/#owner/repo: puts
// the repo's GitHub link in the blank of the prompt and shows which repo it is. An address that
// names no repo leaves the page as it is, with its blank. No dependency.
(function () {
  "use strict";

  // The repo named after the #, in the form GitHub gives names; null for anything else, so nothing
  // but a repo's name can reach the prompt. tests/daily.rs runs it in Node.
  function repoIn(hash) {
    var name;
    try {
      name = decodeURIComponent(hash.slice(1));
    } catch (error) {
      return null;
    }
    var form = /^[A-Za-z0-9][A-Za-z0-9-]{0,38}\/(?!\.{1,2}$)[A-Za-z0-9._-]{1,100}$/;
    return form.test(name) ? name : null;
  }

  if (typeof module !== "undefined") {
    module.exports = { repoIn: repoIn };
    return;
  }

  var blank = document.querySelector(".pb-prompt__text .pb-hot");
  var line = document.querySelector("[data-install-repo]");
  var link = line.querySelector("a");

  // An address that changes to one without a repo ("Back to top" goes to #main) keeps the last one.
  function fill() {
    var repo = repoIn(window.location.hash);
    if (!repo) return;
    link.href = "https://github.com/" + repo;
    link.textContent = repo;
    blank.textContent = link.href;
    line.hidden = false;
  }

  fill();
  window.addEventListener("hashchange", fill);
})();
