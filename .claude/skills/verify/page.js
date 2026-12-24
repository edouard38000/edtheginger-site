// Read by verify.sh in the page under test: what it shows and every URL it names.
(() => {
  const refs = [];
  const add = (raw, kind) => {
    let url;
    try { url = new URL(raw, location.href); } catch { return; }
    if (!/^https?:$/.test(url.protocol)) return;
    url.hash = "";
    refs.push({ url: url.href, kind, local: url.origin === location.origin });
  };
  for (const e of document.querySelectorAll("[src]")) add(e.getAttribute("src"), "asset");
  for (const e of document.querySelectorAll("[srcset]"))
    for (const part of e.getAttribute("srcset").split(",")) add(part.trim().split(/\s+/)[0], "asset");
  for (const e of document.querySelectorAll("video[poster]")) add(e.getAttribute("poster"), "asset");
  for (const e of document.querySelectorAll("link[href]"))
    add(e.getAttribute("href"), /stylesheet|preload|icon|manifest/.test(e.rel) ? "asset" : "link");
  for (const e of document.querySelectorAll("a[href]")) add(e.getAttribute("href"), "link");
  const css = [...document.styleSheets].reduce((n, s) => { try { return n + s.cssRules.length; } catch { return n; } }, 0);
  const broken = [...document.images].filter((i) => i.complete && i.currentSrc && i.naturalWidth === 0).map((i) => i.currentSrc);
  const h1 = document.querySelector("h1");
  const sideways = document.documentElement.scrollWidth - innerWidth;
  // The sections clip what sticks out, so what a phone cuts off is measured one by one. Not the drawings
  // that may leave the sheet, nor what scrolls in its own box.
  const scrolls = (e) => { for (let p = e.parentElement; p && p.tagName !== "MAIN"; p = p.parentElement) if (/auto|scroll/.test(getComputedStyle(p).overflowX)) return true; return false; };
  const cut = [...document.querySelectorAll("main *")].filter((e) => {
    if (e.closest(".print, .halo, .edge, .stamp, .ask__trap, .sr-only, svg")) return false;
    const r = e.getBoundingClientRect();
    return r.width > 0 && r.right > innerWidth + 1 && !scrolls(e);
  }).slice(0, 3).map((e) => `${e.tagName.toLowerCase()}.${e.className} ends at ${Math.round(e.getBoundingClientRect().right)} px`);
  // The pixel font is for large titles only (ADR 0006).
  const small = [...document.querySelectorAll("body *")].filter((e) => {
    if (![...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim()) || !e.getClientRects().length) return false;
    const s = getComputedStyle(e);
    return s.fontFamily.startsWith('"Square 7"') && parseFloat(s.fontSize) < 30;
  }).slice(0, 3).map((e) => `"${e.textContent.trim()}" in the pixel font at ${parseFloat(getComputedStyle(e).fontSize).toFixed(1)} px`);
  return { title: document.title, sideways, cut, small, h1: h1 ? h1.innerText.trim() : "", css, images: document.images.length, broken, refs };
})()
