// Ed's Daily: the signup form, the channels of the screen, the bar of an Edition and its Copy
// buttons. Self-hosted, no dependency; without it the form still posts, every channel shows and the
// prompts can be selected.
(function () {
  "use strict";

  // --- The signup form (templates/partials/eds-daily-form.html) ---------------------------------
  // Without this script the form posts to the endpoint and the browser follows its redirect. With
  // it, the endpoint's answer picks one of the form's own messages (data-message-*), shown in the
  // status line, so the visitor never leaves the page. Its answers: "pending" for 202, or an error.
  var KNOWN = ["pending", "invalid_email", "rate_limited", "unavailable"];

  function answerFor(response) {
    if (response.status === 202) return "pending";
    if (response.status === 400) return "invalid_email";
    if (response.status === 429) return "rate_limited";
    return "unavailable";
  }

  if (typeof module !== "undefined") {
    module.exports = { answerFor: answerFor }; // tests/eds_daily.rs, in Node
    return;
  }

  var forms = document.querySelectorAll(".ask");

  function show(form, answer) {
    if (KNOWN.indexOf(answer) < 0) answer = "unavailable";
    form.querySelector(".ask__status").textContent = form.getAttribute("data-message-" + answer);
    form.setAttribute("data-answer", answer);
  }

  forms.forEach(function (form) {
    form.addEventListener("submit", function (event) {
      event.preventDefault();
      if (form.hasAttribute("aria-busy")) return;
      form.setAttribute("aria-busy", "true");
      // A simple CORS request (form encoding, no custom headers but Accept): no preflight.
      fetch(form.action, {
        method: "POST",
        headers: { Accept: "application/json" },
        body: new URLSearchParams(new FormData(form)),
        credentials: "omit",
      })
        .then(answerFor, function () { return "unavailable"; })
        .then(function (answer) {
          show(form, answer);
          if (answer === "pending") form.reset();
          form.removeAttribute("aria-busy");
        });
    });
  });

  // /daily/?error=...: the endpoint's answer to a post sent without this script.
  var error = new URLSearchParams(window.location.search).get("error");
  if (forms.length && KNOWN.indexOf(error) > 0) show(forms[0], error);

  // --- The channels: a key changes the picture on the glass and the story under it --------------
  document.querySelectorAll(".set").forEach(function (set) {
    var glass = set.querySelector("[data-crt]");
    var keys = set.querySelectorAll("[data-channel]");
    var pictures = {};

    // Each key's picture is fetched when the visitor reaches for the keys, not before.
    function fetchPictures() {
      keys.forEach(function (key) {
        var name = key.dataset.channel;
        if (pictures[name]) return;
        pictures[name] = new Image();
        pictures[name].dataset.scale = key.dataset.scale;
        pictures[name].src = key.dataset.picture;
      });
    }

    keys.forEach(function (key) {
      key.addEventListener("pointerenter", fetchPictures);
      key.addEventListener("focus", fetchPictures);
      key.addEventListener("click", function () {
        if (key.getAttribute("aria-pressed") === "true") return;
        fetchPictures();
        keys.forEach(function (other) {
          other.setAttribute("aria-pressed", String(other === key));
          set.querySelector("#" + other.getAttribute("aria-controls")).hidden = other !== key;
        });
        // The photo itself, which shows without WebGL2.
        glass.querySelector("img").src = key.dataset.picture;
        if (glass.crt) glass.crt.show(pictures[key.dataset.channel]).catch(function () {});
      });
    });
  });

  // --- An Edition: its bar marks the part being read, and its prompts copy ----------------------
  var links = [].slice.call(document.querySelectorAll(".channels--bar a"));
  var parts = links.map(function (link) { return document.querySelector(link.hash); });
  if (links.length) {
    var mark = function () {
      var current = -1;
      parts.forEach(function (part, at) {
        if (part.getBoundingClientRect().top < window.innerHeight * 0.45) current = at;
      });
      links.forEach(function (link, at) {
        if (at === current) link.setAttribute("aria-current", "true");
        else link.removeAttribute("aria-current");
      });
    };
    window.addEventListener("scroll", mark, { passive: true });
    mark();
  }

  document.querySelectorAll(".get__copy").forEach(function (button) {
    if (!navigator.clipboard) return;
    button.hidden = false;
    button.addEventListener("click", function () {
      navigator.clipboard.writeText(button.previousElementSibling.textContent).then(
        function () { button.firstChild.textContent = "Copied"; },
        function () { button.firstChild.textContent = "Select and copy"; }
      ).then(function () {
        window.setTimeout(function () { button.firstChild.textContent = "Copy prompt"; }, 2000);
      });
    });
  });
})();
