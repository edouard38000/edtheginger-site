// The motion layer, on every page. Self-hosted, no dependency.
// Everything here is extra: without this script every page shows in full, and with "reduce
// motion" the script does nothing at all.
//   - the Hero name arrives letter by letter, and still reads as one name to a screen reader;
//   - sections and cards below the first screen fade and rise in, once, as they scroll into view.
// The script puts .js-motion on <html>; sass/_motion.scss hides nothing outside that class.
(function () {
  "use strict";

  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

  var root = document.documentElement;
  root.classList.add("js-motion");

  // Never touched: the Hero (its video) and the Wheel, and anything that holds them.
  var KEEP = ".hero, .wheel";
  function kept(el) {
    return el.closest(KEEP) || el.querySelector(KEEP);
  }

  // --- The Hero name, letter by letter ------------------------------------------------------------
  // The heading keeps the whole name as its label; the letters are hidden from screen readers.
  // A name outside a heading is left alone: a label on a plain span is not read everywhere.
  var letters = 0;
  function split(name) {
    var words = name.textContent.trim().split(/\s+/);
    var shown = document.createElement("span");
    shown.setAttribute("aria-hidden", "true");
    words.forEach(function (word, at) {
      if (at > 0) shown.appendChild(document.createTextNode(" "));
      // A word never breaks between two of its letters.
      var box = document.createElement("span");
      box.className = "motion-word";
      Array.from(word).forEach(function (character) {
        var letter = document.createElement("span");
        letter.className = "motion-letter";
        letter.style.setProperty("--motion-i", letters++);
        letter.textContent = character;
        box.appendChild(letter);
      });
      shown.appendChild(box);
    });
    name.textContent = "";
    name.appendChild(shown);
  }

  var names = Array.from(document.querySelectorAll(".hero__name"));
  var labelled = [];
  names.forEach(function (name) {
    var heading = name.closest("h1, h2, h3");
    if (!heading || !name.textContent.trim()) return;
    if (labelled.indexOf(heading) < 0) {
      labelled.push(heading);
      if (!heading.hasAttribute("aria-label")) {
        heading.setAttribute("aria-label", heading.textContent.trim().replace(/\s+/g, " "));
      }
    }
    split(name);
  });

  // --- Sections and cards, as they scroll into view -----------------------------------------------
  if (!("IntersectionObserver" in window)) return;

  // Sections (not one inside another: a page may lay its cards out away from their group, and a
  // hidden group would hide them with it); the blocks of an article that has no section of its own (a
  // Playbook page); and cards: the items of a list that hold an article or a heading.
  var targets = Array.from(document.querySelectorAll("main section")).filter(function (section) {
    return !section.parentElement.closest("section");
  });
  document.querySelectorAll("main > article").forEach(function (article) {
    if (article.querySelector("section")) return;
    targets = targets.concat(Array.from(article.querySelectorAll(":scope > * > *")));
  });
  var CARD_STAGGER_MAX = 5;
  var cards = [];
  document.querySelectorAll("main li").forEach(function (item) {
    if (item.parentElement.closest("li, nav")) return;
    if (!item.querySelector("article, h2, h3")) return;
    cards.push(item);
    targets.push(item);
  });

  function show(el) {
    revealer.unobserve(el);
    el.classList.add("motion-in");
    // Once in place it is the page's own element again: its own transitions and transforms.
    el.addEventListener("transitionend", function done(event) {
      if (event.target !== el || event.propertyName !== "opacity") return;
      el.removeEventListener("transitionend", done);
      el.classList.remove("motion-reveal", "motion-in");
      el.style.removeProperty("--motion-i");
    });
  }
  var revealer = new IntersectionObserver(function (entries) {
    entries.forEach(function (entry) {
      if (!entry.isIntersecting) return;
      var el = entry.target;
      show(el);
      // A card brings the rest of its row with it: in a rail that scrolls sideways, the cards
      // off to the side are in place before the visitor gets to them.
      if (cards.indexOf(el) < 0) return;
      Array.prototype.forEach.call(el.parentElement.children, function (other) {
        var waits = other.classList.contains("motion-reveal") && !other.classList.contains("motion-in");
        if (waits && other.offsetTop === el.offsetTop) show(other);
      });
    });
  }, { threshold: 0.01 });
  // The keyboard never lands on something still hidden.
  document.addEventListener("focusin", function (event) {
    for (var el = event.target; el && el.closest; el = el.parentElement) {
      if (el.classList.contains("motion-reveal") && !el.classList.contains("motion-in")) show(el);
    }
  });

  // Only what starts below the first screen gets the hidden start state: what the visitor already
  // sees never blinks out. Positions are all read before any class is written.
  var fold = window.innerHeight;
  targets.filter(function (el) {
    return !kept(el) && el.getBoundingClientRect().top > fold;
  }).forEach(function (el) {
    // Cards of one row come in one after the other.
    if (cards.indexOf(el) >= 0) {
      var place = Array.prototype.indexOf.call(el.parentElement.children, el);
      el.style.setProperty("--motion-i", place % CARD_STAGGER_MAX);
    }
    el.classList.add("motion-reveal");
    revealer.observe(el);
  });
})();
