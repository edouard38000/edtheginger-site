// The signup form, the phone's menu, the copy buttons, and the bar of an Edition of Ed's Daily. On every page, no
// dependency; without it the form still posts, and the email and the prompts can be selected.
(function () {
  "use strict";

  // --- The signup form (templates/partials/eds-daily-form.html) ---------------------------------
  // Without this script the form posts to the endpoint and the browser follows its redirect. With
  // it, the endpoint's answer picks one of the form's own messages (data-message-*), shown in the
  // status line, so the visitor never leaves the page. Its answers: "pending" for 202, or an error.
  // A signup service that is off, or silent for twenty seconds, is "unavailable", and what was typed stays.
  var KNOWN = ["pending", "invalid_email", "rate_limited", "unavailable"];
  var PATIENCE = 20000;

  function answerFor(response) {
    if (response.status === 202) return "pending";
    if (response.status === 400) return "invalid_email";
    if (response.status === 429) return "rate_limited";
    return "unavailable";
  }

  // /daily/?error=...: the endpoint sent the browser back. With this script a signup never leaves its
  // page, so "unavailable" there is the link of the email that could not be confirmed.
  function cameBack(search) {
    var error = new URLSearchParams(search).get("error");
    if (error === "unavailable") return "unconfirmed";
    return KNOWN.indexOf(error) > 0 ? error : null;
  }

  if (typeof module !== "undefined") {
    module.exports = { answerFor: answerFor, cameBack: cameBack }; // tests/eds_daily.rs, in Node
    return;
  }

  var forms = document.querySelectorAll(".ask");

  function show(form, answer) {
    form.querySelector(".ask__status").textContent = form.getAttribute("data-message-" + answer);
    form.setAttribute("data-answer", answer);
  }

  forms.forEach(function (form) {
    var button = form.querySelector(".ask__button");
    var label = button.textContent;
    form.addEventListener("submit", function (event) {
      event.preventDefault();
      if (form.hasAttribute("aria-busy")) return;
      form.setAttribute("aria-busy", "true");
      button.textContent = "Sending...";
      var giveUp = new AbortController();
      var timer = window.setTimeout(function () { giveUp.abort(); }, PATIENCE);
      // A simple CORS request (form encoding, no custom headers but Accept): no preflight.
      fetch(form.action, {
        method: "POST",
        headers: { Accept: "application/json" },
        body: new URLSearchParams(new FormData(form)),
        credentials: "omit",
        signal: giveUp.signal,
      })
        .then(answerFor, function () { return "unavailable"; })
        .then(function (answer) {
          window.clearTimeout(timer);
          show(form, answer);
          button.textContent = label;
          form.removeAttribute("aria-busy");
          if (answer !== "pending") return;
          form.querySelector(".ask__input").value = "";
          if (window.count) window.count("signup");
        });
    });
  });

  var error = cameBack(window.location.search);
  if (forms.length && error) show(forms[0], error);

  // --- The menu of a phone closes behind the visitor, also for a place on the same page ------------
  var pages = document.getElementById("pages");
  pages.addEventListener("click", function (event) {
    if (event.target.closest("a") && pages.hidePopover) pages.hidePopover();
  });

  // --- Copy buttons: the partnerships email, and the prompts of an Edition ----------------------
  function copies(button, text) {
    if (!navigator.clipboard) return;
    var says = button.firstElementChild;
    var label = says.textContent;
    button.hidden = false;
    button.addEventListener("click", function () {
      navigator.clipboard.writeText(text).then(
        function () {
          says.textContent = "Copied";
          if (window.count && button.dataset.counts) window.count(button.dataset.counts);
        },
        function () { says.textContent = "Select it and copy"; }
      ).then(function () {
        window.setTimeout(function () { says.textContent = label; }, 2000);
      });
    });
  }

  document.querySelectorAll("[data-copy-text]").forEach(function (button) {
    copies(button, button.dataset.copyText);
  });
  document.querySelectorAll(".get__copy").forEach(function (button) {
    copies(button, button.previousElementSibling.textContent);
  });

  // --- An Edition: its bar marks the part being read --------------------------------------------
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
})();
