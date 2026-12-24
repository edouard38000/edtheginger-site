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
  return { title: document.title, sideways, h1: h1 ? h1.innerText.trim() : "", css, images: document.images.length, broken, refs };
})()
