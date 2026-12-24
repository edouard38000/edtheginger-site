// The Real or BS game: one claim at a time, its Verdict hidden until the visitor votes. Then the
// stamp lands and the bull puts its orange glasses on (static/js/paper.js prints it).
(function () {
  "use strict";
  var claims = [].slice.call(document.querySelectorAll("[data-claim]"));
  if (!claims.length) return;
  var game = document.querySelector("[data-game]");
  var stamp = game.querySelector("[data-stamp]");
  var bull = game.querySelector(".print")._p;

  function show(at, focus) {
    claims.forEach(function (claim, index) {
      claim.hidden = index !== at;
      claim.querySelector("[data-vote]").hidden = false;
      claim.querySelector("[data-answer]").hidden = true;
    });
    game.classList.remove("done");
    if (bull && bull.tex) { bull.off(); bull.draw(bull.ink, 0); }
    if (focus) claims[at].querySelector("[data-vote] button").focus({ preventScroll: true });
  }

  claims.forEach(function (claim, at) {
    var answer = claim.querySelector("[data-answer]");
    var next = claim.querySelector("[data-next]");
    next.hidden = claims.length < 2;
    claim.querySelectorAll("[data-vote] button").forEach(function (button) {
      button.addEventListener("click", function () {
        claim.querySelector("[data-guess]").textContent = button.value === claim.dataset.claim ? "You got it. " : "It got you. ";
        claim.querySelector("[data-vote]").hidden = true;
        answer.hidden = false;
        stamp.textContent = stamp.dataset.says = claim.dataset.claim.toUpperCase();
        game.classList.add("done");
        if (bull) bull.load().then(function () { bull.dev = 1; bull.orange(); });
        answer.focus({ preventScroll: true });
      });
    });
    next.addEventListener("click", function () { show((at + 1) % claims.length, true); });
  });
  show(0, false);
  document.querySelector(".claims").classList.add("ready");
})();
