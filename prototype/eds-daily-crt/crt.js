// PROTOTYPE. The CRT screen of Ed's Daily: a dark, slightly incurved glass where a picture glows in
// brand orange. crt(canvas).show(source, place) draws once; a second show() is a channel change,
// a 300 ms roll. It draws only when something changes, or while a video plays.
(function () {
  "use strict";
  var VERT = "#version 300 es\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);gl_Position=vec4(p*2.-1.,0,1);}";
  var FRAG = `#version 300 es
precision highp float;
uniform sampler2D uNow,uOld; uniform vec2 uRes; uniform float uRoll,uDpr,uSeed; uniform vec4 uFade; uniform float uGain;
out vec4 o;
vec3 ramp(float l){
  l=clamp(l,0.,1.);
  vec3 a=vec3(.063,.055,.051),b=vec3(.29,.086,.008),c=vec3(.776,.231,0.),d=vec3(1.,.486,.22),e=vec3(1.,.886,.784);
  vec3 k=l<.25?mix(a,b,l/.25):l<.55?mix(b,c,(l-.25)/.3):l<.8?mix(c,d,(l-.55)/.25):mix(d,e,(l-.8)/.2);
  return pow(k,vec3(2.2));
}
float hash(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
// The picture at q, for a level of blur; while the channel changes, the old one rolls off the top.
float lum(vec2 q,float lod){
  if(uRoll>=1.) return textureLod(uNow,q,lod).r;
  float y=q.y+uRoll*1.12; float tear=(1.-uRoll)*uRoll*4.;
  q.x+=tear*.05*(hash(vec2(floor(q.y*90.),uSeed))-.5);
  if(y<1.) return textureLod(uOld,vec2(q.x,y),lod).r;
  if(y<1.12) return .04+.25*hash(vec2(floor(q.x*160.),floor(q.y*240.)+uSeed));
  return textureLod(uNow,vec2(q.x,y-1.12),lod).r;
}
void main(){
  vec2 px=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y);
  vec2 p=px/uRes*2.-1.; float asp=uRes.y/uRes.x;
  float r2=dot(p*vec2(1.,min(asp,1.)),p*vec2(1.,min(asp,1.)));
  vec2 c=p*(1.+.055*r2)/(1.+.055*(1.+min(asp,1.)*min(asp,1.)));
  c*=1.0; vec2 q=c*.5+.5;
  float beam=1.1*uDpr/uRes.x;
  vec3 col=vec3(ramp(lum(q-vec2(beam,0.),.6)*uGain).r,ramp(lum(q,.6)*uGain).g,ramp(lum(q+vec2(beam,0.),.6)*uGain).b);
  // Halation: light spread in the glass.
  float g=0.; for(int i=0;i<6;i++){float a=float(i)*1.0472+.3;g+=lum(q+vec2(cos(a)*asp,sin(a))*.018,3.);}
  float w=0.; for(int i=0;i<6;i++){float a=float(i)*1.0472;w+=lum(q+vec2(cos(a)*asp,sin(a))*.07,5.);}
  vec3 glow=vec3(.60,.13,.012);
  // Scanlines, wider where the picture is brighter.
  float period=max(3.,floor(2.6*uDpr+.5)); float line=q.y*uRes.y/period;
  float d=abs(fract(line)-.5)*2.; float l=clamp(max(col.r,max(col.g,col.b)),0.,1.);
  float s=exp(-d*d/(2.*pow(mix(.38,.72,l),2.)));
  // The aperture grille: stripes of three device pixels.
  float m=mod(floor(px.x),3.); vec3 grille=vec3(m<1.?1.25:.875,m>=1.&&m<2.?1.25:.875,m>=2.?1.25:.875);
  col=col*mix(1.,s*1.32,.82)*grille;
  col+=glow*(pow(g/6.*uGain,2.)*.20+pow(w/6.*uGain,1.6)*.20);
  col*=1.-.42*smoothstep(.35,1.75,r2);
  // The reflection of a window, barely.
  col+=vec3(.006,.0055,.005)*smoothstep(.0,.9,1.-length((p-vec2(-.55,-.75))*vec2(.9,1.4)));
  // The edge of the glass bows out a little where the screen has a side to show.
  vec2 bow=vec2(uFade.x+uFade.z>0.?1.:0.,uFade.y+uFade.w>0.?1.:0.); vec2 b=p; b.x*=1.+.03*p.y*p.y*bow.x; b.y*=1.+.05*p.x*p.x*bow.y*bow.x;
  vec2 bx=(b*.5+.5)*uRes; vec4 f=vec4(bx.x,bx.y,uRes.x-bx.x,uRes.y-bx.y);
  vec4 e=smoothstep(vec4(0.),max(uFade*uDpr,vec4(.001)),f); float a=e.x*e.y*e.z*e.w;
  col=pow(clamp(col,0.,1.),vec3(1./2.2));
  o=vec4(col*a,a);
}`;
  function program(gl) {
    var p = gl.createProgram();
    [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]].forEach(function (s) {
      var h = gl.createShader(s[0]); gl.shaderSource(h, s[1]); gl.compileShader(h);
      if (!gl.getShaderParameter(h, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(h));
      gl.attachShader(p, h);
    });
    gl.linkProgram(p); return p;
  }
  window.crt = function (canvas, options) {
    options = options || {};
    var gl = canvas.getContext("webgl2", { alpha: true, premultipliedAlpha: true, preserveDrawingBuffer: true });
    if (!gl) return null;
    var prog = program(gl); gl.useProgram(prog); gl.bindVertexArray(gl.createVertexArray());
    var u = {}; ["uNow", "uOld", "uRes", "uRoll", "uDpr", "uFade", "uSeed", "uGain"].forEach(function (n) { u[n] = gl.getUniformLocation(prog, n); });
    var tex = [0, 1].map(function () {
      var t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([0, 0, 0, 255]));
      return t;
    });
    var scene = document.createElement("canvas"), ctx = scene.getContext("2d");
    var still = matchMedia("(prefers-reduced-motion: reduce)");
    var paint = null, roll = 1, dpr = 1;
    function size() {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      var w = Math.round(canvas.clientWidth * dpr), h = Math.round(canvas.clientHeight * dpr);
      if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
      // The picture at the size of the glass in CSS pixels: scanlines do the rest.
      scene.width = Math.max(2, canvas.clientWidth); scene.height = Math.max(2, canvas.clientHeight);
    }
    function upload() {
      ctx.save(); ctx.globalAlpha = 1; ctx.fillStyle = "#000"; ctx.fillRect(0, 0, scene.width, scene.height);
      if (paint) paint(ctx, scene.width, scene.height);
      ctx.restore();
      gl.bindTexture(gl.TEXTURE_2D, tex[0]);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, scene);
      gl.generateMipmap(gl.TEXTURE_2D);
    }
    function draw() {
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
      gl.activeTexture(gl.TEXTURE1); gl.bindTexture(gl.TEXTURE_2D, tex[1]);
      gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tex[0]);
      gl.uniform1i(u.uNow, 0); gl.uniform1i(u.uOld, 1);
      gl.uniform2f(u.uRes, canvas.width, canvas.height); gl.uniform1f(u.uDpr, dpr);
      gl.uniform1f(u.uRoll, roll); gl.uniform1f(u.uSeed, Math.floor(roll * 20));
      gl.uniform1f(u.uGain, options.gain || 1);
      gl.uniform4fv(u.uFade, options.fade || [28, 28, 28, 28]);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    var self = {
      show: function (next) {
        var first = !paint;
        if (!first) { tex.reverse(); }
        paint = next; size(); upload();
        if (first || still.matches) { roll = 1; draw(); return; }
        var start = performance.now();
        (function step(now) {
          var t = Math.min(1, Math.max(0, (now - start) / 300)); roll = 1 - Math.pow(1 - t, 3); draw();
          if (t < 1) requestAnimationFrame(step); else { roll = 1; draw(); }
        })(start);
      },
      redraw: function () { size(); upload(); draw(); },
    };
    new ResizeObserver(function () { if (paint) self.redraw(); }).observe(canvas);
    return self;
  };
  // --- Pictures ---
  function glow(ctx, x, y, r, a) {
    var g = ctx.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, "rgba(255,255,255," + a + ")"); g.addColorStop(1, "rgba(255,255,255,0)");
    ctx.fillStyle = g; ctx.fillRect(0, 0, ctx.canvas.width, ctx.canvas.height);
  }
  var cache = {};
  window.picture = function (src) {
    return cache[src] || (cache[src] = new Promise(function (ok, no) { var i = new Image(); i.onload = function () { ok(i); }; i.onerror = no; i.src = src; }));
  };
  // An object on the glass: where its middle is and how tall it is, in parts of the glass.
  window.object = function (img, at) {
    return function (ctx, w, h) {
      var tall = Math.min(at.size * h, (at.wide || 9) * w), wide = tall * img.width / img.height, x = at.x * w, y = at.y * h;
      glow(ctx, x, y, tall * 1.1, .34);
      ctx.filter = "grayscale(1) contrast(1.25) brightness(" + (at.light || 1) + ")";
      ctx.drawImage(img, x - wide / 2, y - tall / 2, wide, tall); ctx.filter = "none";
    };
  };
  // A video or a photo that covers the glass.
  window.cover = function (src, focus) {
    // On a wide glass the face moves right of the words; the video's own black fills the left.
    var aside = focus && focus[2] || 0;
    return function (ctx, w, h) {
      var sw = src.videoWidth || src.width, sh = src.videoHeight || src.height; if (!sw) return;
      var k = Math.max(w / sw, h / sh); ctx.filter = "grayscale(1) contrast(1.15) brightness(1.1)";
      ctx.drawImage(src, (w - sw * k) * (focus ? focus[0] : .5) + (w > 860 ? aside * w : 0), (h - sh * k) * (focus ? focus[1] : .5), sw * k, sh * k); ctx.filter = "none";
    };
  };
})();
