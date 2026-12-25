// The paper look: prints the drawings of static/prints/ in black toner with one orange plate, writes the
// titles in, and drifts the toner at the foot of a section. One WebGL2 context draws everything, and
// each drawing is two plain canvases, black over orange. Without this file, or without WebGL2, the titles
// are plain text and the drawings take no room (sass/_paper.scss). With "reduce motion" everything is
// printed at once and stays still. An element's print is its `_p`, for the pages' own scripts.
(() => {
"use strict";
const root = document.documentElement, prints_at = new URL("../prints/", document.currentScript.src);
const $ = (s, r = document) => r.querySelector(s), $$ = (s, r = document) => [...r.querySelectorAll(s)];
const still = matchMedia("(prefers-reduced-motion:reduce)").matches;
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const picture = async name => { const i = new Image(); i.src = new URL(name + ".webp", prints_at); await i.decode(); return i; };
// The grain button's choice, on this device only. A browser that blocks storage just forgets it.
const kept = () => { try { return localStorage.getItem("grain"); } catch { return null; } };
const keep = v => { try { localStorage.setItem("grain", v); } catch { /* forgotten */ } };

/* ---------- the photocopier ---------- */
const glc = document.createElement("canvas");
const gl = glc.getContext("webgl2", { alpha: true, premultipliedAlpha: true, preserveDrawingBuffer: true, antialias: false });
if (!gl) { root.classList.remove("js"); return; }
const VERT = "#version 300 es\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0,1);}";
const PRINT = `#version 300 es
precision highp float;
uniform sampler2D uTex,uNoise;uniform vec2 uRes,uTexel;uniform float uDev,uLand,uDpr,uOrange,uTime;uniform vec3 uLamp;uniform vec2 uFade;out vec4 c;
/* The moving grain. Two copies of the noise ride along the shapes of the picture; while one fades out the other
   takes over. They are stored as normal deviates, so any mix whose squared weights add up to 1 keeps the exact density. */
const float LIFE=2.6;
float g(vec2 p){return texelFetch(uNoise,ivec2(floor(p))&255,0).g*6.4-3.2;}
float soft(vec2 uv){return textureLod(uTex,vec2(uv.x,clamp(uv.y*2./3.,.02,.64)),4.).r;}
vec2 grain(vec2 px,vec2 uv){
  if(uTime<0.){vec4 a=texelFetch(uNoise,ivec2(px)&255,0),b=texelFetch(uNoise,(ivec2(px)+ivec2(97,41))&255,0);return vec2(a.r,b.r);}
  vec2 e=vec2(.02,.02*uRes.x/uRes.y),d=vec2(soft(uv+vec2(e.x,0.))-soft(uv-vec2(e.x,0.)),soft(uv+vec2(0.,e.y))-soft(uv-vec2(0.,e.y)));
  vec2 way=vec2(-d.y,d.x)/(length(d)+.05)*17.+vec2(3.,8.),q=px/uDpr;
  float s=uTime/LIFE+.22*sin(q.x/61.+1.7*sin(q.y/83.))+.22*sin(q.y/71.-1.3*sin(q.x/97.));
  float a=fract(s),b=fract(s+.5),ka=floor(s),kb=floor(s+.5)+500.,w=1.5708*(1.-abs(2.*a-1.));
  vec2 pa=px-way*uDpr*LIFE*(a-.5)+vec2(ka*37.,ka*91.),pb=px-way*uDpr*LIFE*(b-.5)+vec2(kb*37.,kb*91.);
  vec2 z=sin(w)*vec2(g(pa),g(pa+vec2(97.,41.)))+cos(w)*vec2(g(pb),g(pb+vec2(97.,41.)));
  return 1./(1.+exp(-1.702*z));
}
void main(){
  vec2 px=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y),uv=px/uRes;
    if(uOrange>.5){
    float n=texture(uNoise,px/256.).r,n2=texture(uNoise,(px+vec2(97.,41.))/256.).r;
    // The orange plate: a distance field, so its edge is sharp at any size; a few specks don't take.
    float s=texture(uTex,vec2(clamp(uv.x*.5,uTexel.x,.5-uTexel.x),clamp(2./3.+uv.y/3.,2./3.+uTexel.y,1.-uTexel.y))).r;
    float d=(s-.5)*40.*uRes.x*uTexel.x+(n-.5)*1.1*uDpr;
    float a=smoothstep(-.7,.7,d)*step(n2,.985);
    c=vec4(vec3(198.,59.,0.)/255.*a,a);return;
  }
  vec2 nn=grain(px,uv);float n=nn.x,n2=nn.y;
  float t=texture(uTex,vec2(uv.x,min(uv.y*2./3.,2./3.-uTexel.y))).r;
  // A slow light rolls over the object, so the grain thins and thickens as it passes.
  if(uTime>=0.){vec2 q=px/uDpr/150.;t+=.08*sin(q.x*1.3+uTime*.7+1.4*sin(q.y*.9-uTime*.31))*sin(q.y*1.5-uTime*.53+1.2*sin(q.x*.8+uTime*.23))*(1.-smoothstep(.7,.93,t));}
  float K=texture(uTex,vec2(clamp(.5+uv.x*.5,.5+uTexel.x,1.-uTexel.x),clamp(2./3.+uv.y/3.,2./3.+uTexel.y,1.-uTexel.y))).r;
  // No dust on the bare sheet, and a picture that has to end does it in its own grain.
  t+=smoothstep(uFade.x,uFade.y,uv.y);
  float l=length((px-uLamp.xy)/uDpr)/130.;
  t+=uLamp.z*.42*exp(-l*l*2.2);
  // The sheet comes out from the top: grain first, then the picture.
  float m=uDev>=1.?1.:clamp((uDev*1.22-uv.y+(n2-.5)*.05)/.16,0.,1.);
  t=mix(1.,min(t,1.),m);t+=smoothstep(.84,.95,t)*.12;
  float ink=1.-smoothstep(-.07,.07,t-(.5+(n-.5)*.95));
  ink*=step(K*uLand,n2+.001);
  c=vec4(vec3(18.,14.,12.)/255.*ink,ink);
  if(uDev<1.&&uDev>0.){float b=(uv.y-uDev*1.22+.02)*uRes.y/uDpr;float g=exp(-b*b/900.)*.75+exp(-abs(b)/2.)*.25;g*=smoothstep(0.,.16,uv.x)*smoothstep(1.,.84,uv.x);c=c*(1.-g)+vec4(1.,.957,.878,1.)*g;}
}`;
/* The foot of a sheet: toner drifts like sand and piles up against the cut, with a hair of the orange plate under it. */
const EDGE = `#version 300 es
precision highp float;
uniform sampler2D uNoise;uniform vec2 uRes;uniform float uDpr,uTime,uSeed;out vec4 c;
float h(float n){uint x=uint(int(n)+4096)*1597334677u;x=(x^(x>>15))*2246822519u;x^=x>>13;return float(x&65535u)/65535.;}
float v(float x,float s){float i=floor(x),f=x-i;f=f*f*(3.-2.*f);return mix(h(i+s*57.),h(i+1.+s*57.),f);}
float v2(vec2 p,float s){float i=floor(p.y),f=p.y-i;f=f*f*(3.-2.*f);return mix(v(p.x,s+i*3.),v(p.x,s+i*3.+3.),f);}
float g(vec2 p){return texelFetch(uNoise,ivec2(floor(p))&255,0).g*6.4-3.2;}
void main(){
  vec2 px=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y),q=px/uDpr;float H=uRes.y/uDpr,t=max(uTime,0.),y=q.y/H,S=uSeed;
  float dune=.56*v2(vec2(q.x/310.+t*.045,t*.07),S)+.28*v2(vec2(q.x/118.-t*.07,t*.11),S+40.)+.16*v2(vec2(q.x/39.+t*.1,t*.2),S+80.);
  float k=clamp((y-dune*.62)/(1.-dune*.62),0.,1.),dens=pow(k,2.1)*1.1;
  vec2 way=vec2(20.+26.*(dune-.5),-3.-9.*(dune-.5));float L=2.6,s=t/L+.2*sin(q.x/67.+1.3*sin(q.y/41.)),a=fract(s),b=fract(s+.5),ka=floor(s),kb=floor(s+.5)+500.,w=1.5708*(1.-abs(2.*a-1.));
  float z=uTime<0.?g(px):sin(w)*g(px-way*uDpr*L*(a-.5)+vec2(ka*37.,ka*91.))+cos(w)*g(px-way*uDpr*L*(b-.5)+vec2(kb*37.,kb*91.));
  float n=1./(1.+exp(-1.702*z)),ink=smoothstep(-.07,.07,dens-(.03+n*.97));
  float cut=H-10.+2.6*(v(q.x/9.,S+7.)-.5)+1.3*(v(q.x/2.3,S+9.)-.5),slip=cut+2.4+2.8*(v(q.x/170.,S+11.)-.3);
  ink*=1.-smoothstep(-.6,.6,(q.y-cut)*uDpr);
  float org=(1.-smoothstep(-.6,.6,(q.y-slip)*uDpr))*step(cut-6.,q.y);
  vec4 o=vec4(vec3(198.,59.,0.)/255.*org,org);c=o*(1.-ink)+vec4(vec3(18.,14.,12.)/255.*ink,ink);
}`;
function program(frag, names) {
  const p = gl.createProgram();
  for (const [k, s] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, frag]]) { const h = gl.createShader(k); gl.shaderSource(h, s); gl.compileShader(h); if (!gl.getShaderParameter(h, gl.COMPILE_STATUS) && !gl.isContextLost()) { root.classList.remove("js"); throw new Error(gl.getShaderInfoLog(h)); } gl.attachShader(p, h); }
  gl.linkProgram(p); const u = { p }; for (const n of names) u[n] = gl.getUniformLocation(p, n); return u;
}
const P = program(PRINT, ["uTex", "uNoise", "uRes", "uTexel", "uDev", "uLand", "uDpr", "uOrange", "uLamp", "uFade", "uTime"]);
const E = program(EDGE, ["uNoise", "uRes", "uDpr", "uTime", "uSeed"]);
gl.bindVertexArray(gl.createVertexArray());
function tex(src, o = {}) {
  const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
  gl.texImage2D(gl.TEXTURE_2D, 0, o.f || gl.RGBA, ...(o.w ? [o.w, o.h, 0, o.f, gl.UNSIGNED_BYTE, src] : [gl.RGBA, gl.UNSIGNED_BYTE, src]));
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, o.wrap || gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, o.wrap || gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, o.near ? gl.NEAREST : o.mip ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, o.near ? gl.NEAREST : gl.LINEAR);
  if (o.mip) gl.generateMipmap(gl.TEXTURE_2D);
  return t;
}
const dpr = Math.min(devicePixelRatio || 1, 2);
// Toner grain: noise with only clumps of about a dot in it, spread evenly from black to white.
const noise = (() => {
  const N = 256; let a = new Float32Array(N * N), s = 7;
  for (let i = 0; i < a.length; i++) { s = (s * 16807) % 2147483647; a[i] = s / 2147483647; }
  const blur = (src, sig) => { const r = Math.ceil(sig * 3), k = []; let z = 0; for (let i = -r; i <= r; i++) { const v = Math.exp(-i * i / (2 * sig * sig)); k.push(v); z += v; }
    const run = (inp, dx, dy) => { const o = new Float32Array(N * N); for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { let v = 0; for (let i = -r; i <= r; i++) v += inp[((y + dy * i) & 255) * N + ((x + dx * i) & 255)] * k[i + r]; o[y * N + x] = v / z; } return o; };
    return run(run(src, 1, 0), 0, 1); };
  const lo = blur(a, .42 * dpr), hi = blur(a, 1.2 * dpr), d = lo.map((v, i) => v - hi[i]);
  const order = Uint32Array.from(d.keys()).sort((i, j) => d[i] - d[j]), out = new Uint8Array(N * N * 4);
  const normal = u => { const p = Math.min(u, 1 - u), t = Math.sqrt(-2 * Math.log(p)), z = t - (2.515517 + t * (.802853 + t * .010328)) / (1 + t * (1.432788 + t * (.189269 + t * .001308))); return u < .5 ? -z : z; };
  order.forEach((i, r) => { const u = (r + .5) / order.length; out[i * 4] = u * 256; out[i * 4 + 1] = clamp((normal(u) / 6.4 + .5) * 255, 0, 255); });
  return tex(out, { f: gl.RGBA, w: N, h: N, wrap: gl.REPEAT, near: true });
})();
function size(w, h) { if (glc.width < w || glc.height < h) { glc.width = Math.max(glc.width, w); glc.height = Math.max(glc.height, h); } gl.viewport(0, glc.height - h, w, h); }

let clock = 0, prints_ = 0;
class Print {
  constructor(el) {
    this.el = el; this.name = el.dataset.i; 
    this.dev = still ? 1 : 0; this.land = 0; this.lamp = [0, 0, 0]; this.since = prints_++ * 7.3; this.held = el.classList.contains("hold"); this.fade = (el.dataset.fade || "2,3").split(",").map(Number);
    el.innerHTML = '<span class="shift"><canvas class="org"></canvas></span>' + '<canvas class="ink"></canvas>';
    this.ink = $(".ink", el); this.org = $(".org", el); this.shift = $(".shift", el);
    new ResizeObserver(() => this.fit()).observe(el);
  }
  async load() {
    if (this.loading) return this.loading;
    return this.loading = (async () => { this.take(await picture(this.name)); this.fit(); })();
  }
  // A texture file holds the picture on its top two thirds and the two plates below it.
  take(i) { if (this.tex) gl.deleteTexture(this.tex); this.W = i.naturalWidth; this.H = i.naturalHeight / 1.5; this.tex = tex(i, { mip: true }); }
  fit() {
    const w = Math.round(this.el.clientWidth * dpr), h = Math.round(this.el.clientHeight * dpr); if (!w || !h) return;
    if (w !== this.ink.width || h !== this.ink.height) for (const c of [this.ink, this.org]) if (c) { c.width = w; c.height = h; }
    if (this.tex) { this.draw(this.ink, 0); if (this.org) this.draw(this.org, 1); }
  }
  draw(cv, orange) {
    if (gl.isContextLost()) return; // a phone took the GPU back: what is printed stays
    const w = cv.width, h = cv.height; size(w, h);
    // A viewport away from the corner would shift gl_FragCoord, so draw at the bottom left and copy from there.
    gl.viewport(0, 0, w, h); gl.useProgram(P.p); gl.disable(gl.BLEND);
    gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, this.tex); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, noise);
    gl.uniform1i(P.uTex, 0); gl.uniform1i(P.uNoise, 1); gl.uniform2f(P.uRes, w, h); gl.uniform2f(P.uTexel, 1 / this.W, 1 / (this.H * 1.5));
    gl.uniform1f(P.uDev, this.dev); gl.uniform1f(P.uLand, this.land); gl.uniform1f(P.uDpr, dpr); gl.uniform1f(P.uOrange, orange); gl.uniform1f(P.uTime, still ? -1 : clock + this.since);
    gl.uniform2f(P.uFade, ...this.fade); gl.uniform3f(P.uLamp, this.lamp[0] * dpr, this.lamp[1] * dpr, this.lamp[2]); gl.drawArrays(gl.TRIANGLES, 0, 3);
    const x = cv.getContext("2d"); x.clearRect(0, 0, w, h); x.drawImage(glc, 0, glc.height - h, w, h, 0, 0, w, h);
  }
  run(ms, f) { return new Promise(done => { const t0 = performance.now(); const id = this.job = {}; const go = t => { if (this.job !== id) return done(false); const k = clamp((t - t0) / ms, 0, 1); f(k); this.draw(this.ink, 0); if (k < 1) requestAnimationFrame(go); else { this.job = null; done(true); } }; requestAnimationFrame(go); }); }
  async print(ms = 1000) {
    await this.load();
    if (still) { this.dev = 1; if (!this.held) this.orange(); else this.draw(this.ink, 0); return; }
    if (!await this.run(ms, k => this.dev = k)) return;
    if (!this.held) this.orange();
  }
  async orange() {
    this.el.classList.add("on");
    if (still) { this.land = 1; this.draw(this.ink, 0); return; }
    await this.run(260, k => this.land = k);
  }
  async become(name, current, box) {
    const i = await picture(name); if (!current()) return;
    this.name = name; this.take(i); this.loading = Promise.resolve();
    this.off(); this.dev = still ? 1 : 0; box(); this.fit(); await this.print(620);
  }
  off() { this.el.classList.remove("on"); this.land = 0; }
  // For a page's own script: the orange of a `hold` drawing lands at a click, and lifts again.
  async strike() { if (this.wanted) return; this.wanted = true; await this.load(); if (!this.wanted) return; this.dev = 1; await this.orange(); }
  lift() { if (!this.wanted) return; this.wanted = false; this.job = null; this.off(); if (this.tex) this.draw(this.ink, 0); }
  async again() { if (still || !this.tex || this.dev < 1) return; this.off(); this.dev = 0; this.draw(this.ink, 0); await this.print(560); }
}
class Edge {
  constructor(el, i) { this.el = el; this.cv = $("canvas", el); this.seed = i * 5 + location.pathname.length; el._p = this; new ResizeObserver(() => this.fit()).observe(el); }
  fit() { const w = Math.round(this.el.clientWidth * dpr), h = Math.round(this.el.clientHeight * dpr); if (!w || !h) return; if (w !== this.cv.width || h !== this.cv.height) { this.cv.width = w; this.cv.height = h; } this.draw(); }
  draw() {
    if (gl.isContextLost()) return;
    const { width: w, height: h } = this.cv; size(w, h); gl.viewport(0, 0, w, h); gl.useProgram(E.p); gl.disable(gl.BLEND); gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, noise);
    gl.uniform1i(E.uNoise, 1); gl.uniform2f(E.uRes, w, h); gl.uniform1f(E.uDpr, dpr); gl.uniform1f(E.uTime, still ? -1 : clock + this.seed); gl.uniform1f(E.uSeed, this.seed); gl.drawArrays(gl.TRIANGLES, 0, 3);
    const x = this.cv.getContext("2d"); x.clearRect(0, 0, w, h); x.drawImage(glc, 0, glc.height - h, w, h, 0, 0, w, h);
  }
}
const edges = $$(".edge").map((el, i) => new Edge(el, i));
const prints = new Map($$(".print").map(el => { const p = new Print(el); el._p = p; return [el, p]; }));

/* Load a screen ahead, print once it is really there. */
const near = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { near.unobserve(e.target); e.target._p.load(); } }), { rootMargin: "700px 0px" });
const here = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { here.unobserve(e.target); e.target._p.print(e.target.closest(".book") ? 700 : 1050); } }), { threshold: .3 });
prints.forEach((p, el) => { if ("now" in el.dataset) setTimeout(() => p.print(1200), still ? 0 : +el.dataset.now || 0); else { near.observe(el); here.observe(el); } });
const titles = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { titles.unobserve(e.target); e.target.addEventListener("animationend", v => v.target.classList.add("dry")); e.target.classList.add("seen"); } }), { threshold: .35 });
$$(".hook[data-in]").forEach(h => titles.observe(h));
/* A Playbook with no drawing shows its cover, so a card may hold no print. */
$$(".book").forEach(b => { const p = $(".print", b)?._p; if (p) b.addEventListener("pointerenter", e => e.pointerType === "mouse" && p.again()); });

/* The plates slip a little with the scroll and the pointer; the lamp follows the pointer over the paper. */
if (!still) {
  let mx = 0, my = 0, sx = 0, sy = 0, last = scrollY, v = 0, live = false; const lit = new Set();
  const shown = new Set(), strips = new Set(), ev = new IntersectionObserver(es => es.forEach(e => strips[e.isIntersecting ? "add" : "delete"](e.target._p)), { rootMargin: "60px 0px" }), vis = new IntersectionObserver(es => es.forEach(e => shown[e.isIntersecting ? "add" : "delete"](e.target._p)), {}); prints.forEach((p, el) => vis.observe(el)); edges.forEach(e => ev.observe(e.el));
  const boat = $("#boat"), sea = $(".sea"), halo = $(".halo");
  const tick = () => {
    const dy = scrollY - last; last = scrollY; v += (clamp(dy * .35, -16, 16) - v) * .25; sx += (mx - sx) * .12; sy += (my - sy) * .12;
    shown.forEach(p => { if (p.shift) p.shift.style.transform = `translate(${(sx * 5).toFixed(2)}px,${(sy * 4 + v).toFixed(2)}px)`; });
    lit.forEach(p => { p.lamp[2] += ((p.over ? 1 : 0) - p.lamp[2]) * .14; if (!p.over && p.lamp[2] < .01) { p.lamp[2] = 0; lit.delete(p); } if (p.dev >= 1 && !moving) p.draw(p.ink, 0); });
    if (halo) { halo.style.setProperty("--mx", sx.toFixed(3)); halo.style.setProperty("--my", sy.toFixed(3)); }
    const r = sea?.getBoundingClientRect();
    if (r && r.top < innerHeight && r.bottom > 0) { const k = clamp((innerHeight - r.top) / (innerHeight * .55 + r.height), 0, 1), room = sea.clientWidth - boat.clientWidth; boat.style.transform = `translateX(${(k * room).toFixed(1)}px) rotate(${(Math.sin(k * 9) * 2.4).toFixed(2)}deg)`; }
    if (Math.abs(v) > .02 || Math.abs(sx - mx) > .002 || Math.abs(sy - my) > .002 || lit.size) requestAnimationFrame(tick); else live = false;
  };
  /* The grain never stops: about 30 pictures a second, only for what is on screen, and one button stops it. */
  let moving = kept() !== "off", then = 0; const knob = $("#grain"); knob.hidden = false;
  const say = () => { root.classList.toggle("calm", !moving); knob.setAttribute("aria-label", moving ? "Stop the moving grain" : "Move the grain again"); }; say();
  const flow = t => { if (!moving) return; requestAnimationFrame(flow); if (t - then < 31) return; clock += Math.min(t - then, 60) / 1000; then = t; shown.forEach(p => { if (p.tex && p.dev >= 1 && !p.job) p.draw(p.ink, 0); }); strips.forEach(e => e.draw()); };
  requestAnimationFrame(flow);
  knob.addEventListener("click", () => { moving = !moving; keep(moving ? "on" : "off"); say(); if (moving) requestAnimationFrame(flow); });
  const wake = () => { if (!live) { live = true; requestAnimationFrame(tick); } };
  addEventListener("scroll", wake, { passive: true }); wake();
  addEventListener("pointermove", e => {
    if (e.pointerType !== "mouse") return; mx = e.clientX / innerWidth * 2 - 1; my = e.clientY / innerHeight * 2 - 1;
    shown.forEach(p => { const r = p.el.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top; p.over = x > -40 && y > -40 && x < r.width + 40 && y < r.height + 40; if (p.over) { p.lamp[0] = x * p.el.clientWidth / r.width; p.lamp[1] = y * p.el.clientHeight / r.height; lit.add(p); } });
    wake();
  }, { passive: true });
}
})();
