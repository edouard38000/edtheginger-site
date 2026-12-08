// Playbook pages: the Copy button of each prompt box, and the Reading bar.
// The Copy button is in the page with `hidden`; this script shows it and copies the exact text of
// the prompt (the <pre> next to it, without the example under it). Without this script the
// buttons stay hidden and the text can still be selected.
// The Reading bar (.pb-bar) fills as the reader scrolls, and the list of parts marks the part
// being read. Without this script the bar stays empty and nothing is marked; for a reader who
// asked for reduced motion the bar stays empty and the part is still marked. No third-party code.
(function () {
  "use strict";

  function copyWithSelection(text) {
    var area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.top = "-1000px";
    document.body.appendChild(area);
    area.select();
    var copied = false;
    try {
      copied = document.execCommand("copy");
    } catch (error) {
      copied = false;
    }
    document.body.removeChild(area);
    return copied ? Promise.resolve() : Promise.reject(new Error("copy failed"));
  }

  function copy(text) {
    if (navigator.clipboard && window.isSecureContext) {
      return navigator.clipboard.writeText(text).catch(function () {
        return copyWithSelection(text);
      });
    }
    return copyWithSelection(text);
  }

  function setUp(button) {
    var box = button.closest(".pb-prompt__box");
    var source = box && box.querySelector(".pb-prompt__text");
    if (!source) {
      return;
    }
    var timer = 0;
    button.setAttribute("aria-live", "polite");
    button.hidden = false;
    button.addEventListener("click", function () {
      copy(source.textContent).then(
        function () {
          button.textContent = "Copied";
          button.classList.add("is-copied");
        },
        function () {
          button.textContent = "Select and copy";
        }
      ).then(function () {
        window.clearTimeout(timer);
        timer = window.setTimeout(function () {
          button.textContent = "Copy";
          button.classList.remove("is-copied");
        }, 2000);
      });
    });
  }

  document.querySelectorAll("[data-copy]").forEach(setUp);

  // The Reading bar: how far down the page the reader is, from 0 to 1, as --pb-read.
  function setUpReadingBar(bar, still) {
    var parts = Array.prototype.slice.call(document.querySelectorAll(".pb-part[id]"));
    var allLinks = Array.prototype.slice.call(document.querySelectorAll(".pb__parts a"));
    var links = parts.map(function (part) {
      return allLinks.filter(function (link) {
        return link.getAttribute("href") === "#" + part.id;
      })[0];
    });
    var waiting = false;

    function update() {
      waiting = false;
      var page = document.documentElement;
      var room = page.scrollHeight - window.innerHeight;
      var read = room > 0 ? Math.min(1, Math.max(0, window.scrollY / room)) : 0;
      if (!still) {
        bar.style.setProperty("--pb-read", read.toFixed(4));
      }
      // The part being read: the last one whose heading has passed the top third of the screen.
      var current = -1;
      parts.forEach(function (part, index) {
        if (part.getBoundingClientRect().top < window.innerHeight / 3) {
          current = index;
        }
      });
      links.forEach(function (link, index) {
        if (!link) {
          return;
        }
        if (index === current) {
          link.setAttribute("aria-current", "true");
        } else {
          link.removeAttribute("aria-current");
        }
      });
    }

    function schedule() {
      if (!waiting) {
        waiting = true;
        window.requestAnimationFrame(update);
      }
    }

    window.addEventListener("scroll", schedule, { passive: true });
    window.addEventListener("resize", schedule);
    update();
  }

  var bar = document.querySelector("[data-reading-bar]");
  var still = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (bar) {
    setUpReadingBar(bar, still);
  }
})();
