// The CRT screen of Ed's Daily (docs/adr/0005-one-look-with-the-email.md): dark, slightly curved
// glass where a grey picture glows in brand orange. WebGL2, self-hosted, no dependency.
// Each [data-crt] holds one <img>; the script draws it on a canvas it adds, once, and again only
// when the glass changes size or `el.crt.show(img)` changes the picture: a 300 ms roll, or at once
// with "reduce motion". Where the picture sits is the stylesheet's (--crt-x, --crt-y, --crt-tall,
// --crt-wide, in parts of the glass) and so are the edges that fade into the page (--crt-fade: top
// right bottom left, in pixels). Without the script or WebGL2, the picture shows as it is.
(function () {
  "use strict";

  var VERTEX = "#version 300 es\n" +
    "void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0,1);}";

  var FRAGMENT = `#version 300 es
precision highp float;
uniform sampler2D uNow, uOld;  // the picture, and the one it replaces
uniform vec2 uSize;            // the glass, in device pixels
uniform float uRoll, uDpr, uSeed;
uniform vec4 uFade;            // top, right, bottom, left, in CSS pixels
out vec4 color;

// Grey to glass, brand orange #C63B00, its lighter tint, then near white.
vec3 phosphor(float l) {
  l = clamp(l, 0., 1.);
  vec3 a = vec3(.063, .055, .051), b = vec3(.29, .086, .008), c = vec3(.776, .231, 0.),
       d = vec3(1., .486, .22), e = vec3(1., .886, .784);
  vec3 k = l < .25 ? mix(a, b, l / .25) : l < .55 ? mix(b, c, (l - .25) / .3)
         : l < .8 ? mix(c, d, (l - .55) / .25) : mix(d, e, (l - .8) / .2);
  return pow(k, vec3(2.2));
}

float hash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * .1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

// How bright the glass is at q. While the picture changes, the old one rolls off the top.
float bright(vec2 q, float blur) {
  if (uRoll >= 1.) return textureLod(uNow, q, blur).r;
  float y = q.y + uRoll * 1.12;
  q.x += (1. - uRoll) * uRoll * .2 * (hash(vec2(floor(q.y * 90.), uSeed)) - .5);
  if (y < 1.) return textureLod(uOld, vec2(q.x, y), blur).r;
  if (y < 1.12) return .04 + .25 * hash(vec2(floor(q.x * 160.), floor(q.y * 240.) + uSeed));
  return textureLod(uNow, vec2(q.x, y - 1.12), blur).r;
}

void main() {
  vec2 pixel = vec2(gl_FragCoord.x, uSize.y - gl_FragCoord.y);
  vec2 p = pixel / uSize * 2. - 1.;
  float tall = uSize.y / uSize.x, side = min(tall, 1.);
  float r2 = dot(p * vec2(1., side), p * vec2(1., side));
  // The curve of the glass.
  vec2 q = p * (1. + .055 * r2) / (1. + .055 * (1. + side * side)) * .5 + .5;

  // The three beams don't quite meet.
  vec2 beam = vec2(1.1 * uDpr / uSize.x, 0.);
  vec3 light = vec3(phosphor(bright(q - beam, .6)).r, phosphor(bright(q, .6)).g, phosphor(bright(q + beam, .6)).b);

  // Light spreads in the glass, close and far.
  float near = 0., far = 0.;
  for (int i = 0; i < 6; i++) {
    float a = float(i) * 1.0472;
    near += bright(q + vec2(cos(a + .3) * tall, sin(a + .3)) * .018, 3.);
    far += bright(q + vec2(cos(a) * tall, sin(a)) * .07, 5.);
  }

  // Scanlines, wider where the picture is brighter, and stripes three device pixels wide.
  float period = max(3., floor(2.6 * uDpr + .5));
  float line = abs(fract(q.y * uSize.y / period) - .5) * 2.;
  float width = mix(.38, .72, clamp(max(light.r, max(light.g, light.b)), 0., 1.));
  float scan = exp(-line * line / (2. * width * width));
  float stripe = mod(floor(pixel.x), 3.);
  vec3 grille = vec3(stripe < 1. ? 1.25 : .875, stripe >= 1. && stripe < 2. ? 1.25 : .875, stripe >= 2. ? 1.25 : .875);

  light *= mix(1., scan * 1.32, .82) * grille;
  light += vec3(.6, .13, .012) * (pow(near / 6., 2.) * .2 + pow(far / 6., 1.6) * .2);
  light *= 1. - .42 * smoothstep(.35, 1.75, r2);
  // A window reflected in the glass, barely.
  light += vec3(.006, .0055, .005) * smoothstep(0., .9, 1. - length((p + vec2(.55, .75)) * vec2(.9, 1.4)));

  // The edges: they fade into the page, and bow out a little where all four show.
  float sides = uFade.y + uFade.w > 0. ? 1. : 0.;
  vec2 b = p * vec2(1. + .03 * p.y * p.y * sides, 1. + .05 * p.x * p.x * sides);
  vec2 at = (b * .5 + .5) * uSize;
  vec4 edge = smoothstep(vec4(0.), max(uFade * uDpr, vec4(.001)), vec4(at.y, uSize.x - at.x, uSize.y - at.y, at.x));
  float alpha = edge.x * edge.y * edge.z * edge.w;
  color = vec4(pow(clamp(light, 0., 1.), vec3(1. / 2.2)) * alpha, alpha);
}`;

  function program(gl) {
    var made = gl.createProgram();
    [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]].forEach(function (part) {
      var shader = gl.createShader(part[0]);
      gl.shaderSource(shader, part[1]);
      gl.compileShader(shader);
      gl.attachShader(made, shader);
    });
    gl.linkProgram(made);
    return gl.getProgramParameter(made, gl.LINK_STATUS) ? made : null;
  }

  function texture(gl) {
    var made = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, made);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    return made;
  }

  function loaded(img) {
    img.loading = "eager";
    return img.decode();
  }

  // Turns one [data-crt] into a screen, or leaves its picture as it is.
  function screen(el) {
    var canvas = document.createElement("canvas");
    canvas.setAttribute("aria-hidden", "true");
    var gl = canvas.getContext("webgl2", { preserveDrawingBuffer: true });
    var shader = gl && program(gl);
    if (!shader) return;

    gl.useProgram(shader);
    gl.bindVertexArray(gl.createVertexArray());
    function uniform(name) { return gl.getUniformLocation(shader, name); }
    var at = { size: uniform("uSize"), roll: uniform("uRoll"), dpr: uniform("uDpr"), seed: uniform("uSeed"), fade: uniform("uFade") };
    gl.uniform1i(uniform("uNow"), 0);
    gl.uniform1i(uniform("uOld"), 1);

    var now = texture(gl);
    var old = texture(gl);
    // The picture at the size of the glass in CSS pixels: the scanlines hide the rest.
    var scene = document.createElement("canvas");
    var ctx = scene.getContext("2d");
    var still = window.matchMedia("(prefers-reduced-motion: reduce)");
    var picture = null;
    var dpr = 1;
    var move = 0;

    function compose() {
      var style = getComputedStyle(el);
      function part(name) { return parseFloat(style.getPropertyValue("--crt-" + name)); }
      var width = el.clientWidth;
      var height = el.clientHeight;
      if (!width || !height) return false;
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      scene.width = width;
      scene.height = height;
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.uniform2f(at.size, canvas.width, canvas.height);
      gl.uniform1f(at.dpr, dpr);
      gl.uniform4fv(at.fade, style.getPropertyValue("--crt-fade").trim().split(/\s+/).map(parseFloat));

      var scale = parseFloat(picture.dataset.scale || 1);
      var tall = Math.min(part("tall") * scale * height, part("wide") * width);
      var wide = tall * picture.naturalWidth / picture.naturalHeight;
      var x = part("x") * width;
      var y = part("y") * height;
      ctx.fillStyle = "#000";
      ctx.fillRect(0, 0, width, height);
      var glow = ctx.createRadialGradient(x, y, 0, x, y, tall * 1.1);
      glow.addColorStop(0, "rgba(255,255,255,.34)");
      glow.addColorStop(1, "rgba(255,255,255,0)");
      ctx.fillStyle = glow;
      ctx.fillRect(0, 0, width, height);
      ctx.drawImage(picture, x - wide / 2, y - tall / 2, wide, tall);

      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, now);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, scene);
      gl.generateMipmap(gl.TEXTURE_2D);
      return true;
    }

    function draw(roll) {
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, old);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, now);
      gl.uniform1f(at.roll, roll);
      gl.uniform1f(at.seed, Math.floor(roll * 20));
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }

    var asked = null;
    el.crt = {
      show: function (img) {
        asked = img;
        return loaded(img).then(function () {
          if (asked !== img || picture === img) return;
          var first = !picture;
          if (!first) {
            var was = old;
            old = now;
            now = was;
          }
          picture = img;
          cancelAnimationFrame(move);
          if (!compose()) return;
          if (first) el.appendChild(canvas);
          if (first || still.matches) return draw(1);
          var start = performance.now();
          (function step(time) {
            var done = Math.min(1, Math.max(0, (time - start) / 300));
            draw(1 - Math.pow(1 - done, 3));
            if (done < 1) move = requestAnimationFrame(step);
          })(start);
        });
      },
    };
    el.crt.show(el.querySelector("img")).catch(function () {});

    new ResizeObserver(function () {
      if (!picture) return;
      cancelAnimationFrame(move);
      if (compose()) draw(1);
    }).observe(el);
    canvas.addEventListener("webglcontextlost", function () { canvas.remove(); });
  }

  // A screen is made when the reader gets near it.
  var near = new IntersectionObserver(function (entries) {
    entries.forEach(function (entry) {
      if (!entry.isIntersecting) return;
      near.unobserve(entry.target);
      screen(entry.target);
    });
  }, { rootMargin: "400px" });
  document.querySelectorAll("[data-crt]").forEach(function (el) { near.observe(el); });
})();
