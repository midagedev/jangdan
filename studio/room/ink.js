// 그림의 규칙: 평면 색, 두 단 그림자, 잉크 선, 종이 결.
// 색은 전부 화면에 보일 색 그대로 다룬다(감마 변환 없음). 고른 색이 곧 보이는 색이다.
import * as T from '../lib/three.module.js';

export const NIGHT = {
  uLamp: { value: new T.Vector3(8, 15, 0) },
  uAim: { value: new T.Vector3(0, -1, 0) },
  uOn: { value: 0 },            // 스탠드의 밝기 0~1
  uWarm: { value: new T.Color(1.34, 0.96, 0.52) },
  uCold: { value: new T.Color(0.385, 0.56, 0.625) },
  uSky: { value: new T.Color(0.2, 0.44, 0.5) },   // 천창으로 드는 빛
  uSkyOn: { value: 1 },
  uDeskGlow: { value: 0 },      // 화면과 불빛이 책상에 던지는 약한 빛
  uTime: { value: 0 },
  uBrush: { value: null },
  uShade: { value: null },
  uShadeAt: { value: new T.Matrix4() },
  uPix: { value: 1000 },        // 1만큼 떨어진 길이 1이 화면에서 차지하는 점 수
};

const VERT = /* glsl */`
in vec4 aColor; in vec4 aInk;
#ifdef USE_INSTANCING
in vec4 iTint; in float iId;
#endif
uniform float uPix;
out vec3 vW; out vec3 vN; out vec3 vV; out vec2 vUv; out vec4 vColor; flat out float vId; out float vLine; out float vAo;
void main(){
  mat4 m = modelMatrix; vec4 c = aColor; float id = aInk.x; float glow = aInk.z;
  #ifdef USE_INSTANCING
    m = modelMatrix * instanceMatrix; c.rgb *= iTint.rgb; glow = max(glow, iTint.a); id = fract(id + iId);
  #endif
  vec4 w = m * vec4(position, 1.0);
  vW = w.xyz;
  mat3 n = mat3(m); vec3 s = vec3(dot(n[0],n[0]), dot(n[1],n[1]), dot(n[2],n[2]));
  vN = normalize(n * (normal / max(s, vec3(1e-6))));
  vV = normalize(mat3(viewMatrix) * vN);
  vUv = uv; vColor = vec4(c.rgb, glow); vId = id; vAo = aInk.w;
  gl_Position = projectionMatrix * viewMatrix * w;
  float grow = 1.0;
  #ifdef USE_INSTANCING
    grow = length(instanceMatrix[0].xyz);
  #endif
  // 작거나 먼 것은 선을 가늘게: 그림이 까맣게 뭉치지 않는다.
  vLine = aInk.y <= 0.0 ? 0.0 : clamp(aInk.y * grow * uPix / gl_Position.w / 42.0, 0.08, 1.0);
}`;

const LIGHT = /* glsl */`
uniform vec3 uLamp, uAim, uWarm, uCold, uSky; uniform float uOn, uSkyOn, uDeskGlow, uTime;
uniform sampler2D uBrush; uniform highp sampler2D uShade; uniform mat4 uShadeAt;
vec3 brush(vec3 p, vec3 n){
  vec3 a = abs(n);
  return a.y > a.x && a.y > a.z ? texture(uBrush, p.xz * 0.055).rgb : a.x > a.z ? texture(uBrush, p.zy * 0.055).rgb : texture(uBrush, p.xy * 0.055).rgb;
}
float shade(vec3 p, vec3 n, float j){
  // 빛이 스치는 면일수록 더 띄운다. 안 그러면 모니터 틀 같은 데에 톱니가 선다.
  float g = clamp(dot(n, normalize(uLamp - p)), 0.0, 1.0);
  vec4 q = uShadeAt * vec4(p + n * (0.09 + 0.2 * (1.0 - g) * (1.0 - g)), 1.0); if(q.w <= 0.0) return 1.0;
  vec3 s = q.xyz / q.w; if(any(greaterThan(abs(s.xy - 0.5), vec2(0.499)))) return 1.0;
  s.xy += j * 0.0022; float z = s.z - 0.00016, r = 0.0; vec2 k = s.xy * 2048.0 - 0.5, f = fract(k); k = (floor(k) + 0.5) / 2048.0;
  // 세 칸짜리 부드러운 거름. 그 뒤에 다시 또렷하게 세워 셀화의 그림자 끝을 만든다.
  for(int y = -1; y <= 2; y++) for(int x = -1; x <= 2; x++){ vec2 o = vec2(x, y); vec2 w = clamp(2.0 - abs(o - f), 0.0, 1.0); r += w.x * w.y * step(z, texture(uShade, k + o / 2048.0).r); }
  return smoothstep(0.34, 0.66, r / 9.0);
}
vec3 paint(vec3 c, vec3 p, vec3 n, float ao){
  vec3 b = brush(p, n); float j = b.r - 0.5;
  vec3 l = uLamp - p; float d = length(l); l /= d;
  float nl = dot(n, l) + j * 0.22;
  float lit = smoothstep(0.03, 0.10, nl) * shade(p, n, j);
  float cone = smoothstep(-0.12, 0.62, dot(-l, uAim) + j * 0.12);
  float far = 1.0 / (1.0 + pow(max(d + j * 2.2, 0.0) / 14.5, 2.6));
  float a = cone * far;
  // 물감으로 칠한 듯 세 겹으로 옅어진다.
  float q = a * 5.0 + j * 0.8, st = (floor(q) + smoothstep(0.25, 0.75, fract(q))) / 5.0;
  a = mix(a, st, 0.6) * uOn;
  vec3 up = uCold * (0.8 + 0.2 * n.y) * (0.94 + 0.16 * j);
  // 천창 쪽을 보는 면만 푸른 빛을 한 단 더 받는다.
  vec3 w = normalize(vec3(0.0, 17.0, -4.0) - p);
  float sk = smoothstep(0.12, 0.2, dot(n, w) + j * 0.2) * smoothstep(34.0, 6.0, length(vec3(0.0, 17.0, -4.0) - p) + j * 5.0) * uSkyOn;
  vec3 light = up * ao * (1.0 - 0.25 * a) + uSky * sk * ao * 0.5 + uWarm * (lit * a * 1.12 + 0.11 * a * ao + uOn * 0.05 * ao);
  vec3 o = c * light * (0.96 + 0.1 * (b.g - 0.5) + 0.1 * (b.b - 0.5));
  // 밝은 데가 누렇게 타지 않게: 빛깔은 두고 밝기만 눌러 담는다.
  float m = max(o.r, max(o.g, o.b)); return m > 0.72 ? o * ((0.72 + 0.24 * (1.0 - exp(-(m - 0.72) / 0.24))) / m) : o;
}`;

const FRAG = /* glsl */`
precision highp float;
in vec3 vW; in vec3 vN; in vec3 vV; in vec2 vUv; in vec4 vColor; flat in float vId; in float vLine; in float vAo;
layout(location = 0) out vec4 oColor; layout(location = 1) out vec4 oInk;
uniform sampler2D uMap; uniform float uMapOn; uniform float uGlow;
${LIGHT}
void main(){
  vec3 n = normalize(vN), v = normalize(vV); if(!gl_FrontFacing){ n = -n; v = -v; }
  vec3 c = vColor.rgb; float g = vColor.a;
  if(uMapOn > 0.5){ vec4 t = texture(uMap, vUv); c *= t.rgb; }
  g = max(g, uGlow);
  vec3 o = mix(paint(c, vW, n, vAo), c, g);
  oColor = vec4(o, 1.0); oInk = vec4(v.xy * 0.5 + 0.5, vId, vLine);
}`;

const white = new T.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1); white.needsUpdate = true;
/** 방의 모든 물건이 쓰는 재질. 그림(map)이 없으면 평면 색이다. */
export function cel({ map = null, glow = 0, side = T.FrontSide } = {}) {
  return new T.ShaderMaterial({
    glslVersion: T.GLSL3, vertexShader: VERT, fragmentShader: FRAG, side,
    uniforms: { ...NIGHT, uMap: { value: map ?? white }, uMapOn: { value: map ? 1 : 0 }, uGlow: { value: glow } },
  });
}
export { LIGHT };

const DEPTH = new T.ShaderMaterial({
  side: T.DoubleSide,
  vertexShader: `void main(){ mat4 m = modelMatrix;
    #ifdef USE_INSTANCING
      m = modelMatrix * instanceMatrix;
    #endif
    gl_Position = projectionMatrix * viewMatrix * m * vec4(position, 1.0); }`,
  fragmentShader: `void main(){ gl_FragColor = vec4(1.0); }`,
});

const FULL = `out vec2 q; void main(){ q = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }`;
const FINISH = /* glsl */`
precision highp float; in vec2 q; out vec4 o;
uniform sampler2D uColor, uInk, uBrush; uniform vec2 uSize; uniform float uWide, uBoil, uDim, uPull, uBurst, uSnap, uTick;
float h1(float n){ return fract(sin(n * 127.1) * 43758.5453); }
// 집중선: 가장자리에서 가운데로 모이는 쐐기 획
float rays(vec2 v, float n, float inner, float seed){ float a = atan(v.y, v.x) / 6.28318 + 0.5, r = length(v), i = floor(a * n), h = h1(i + seed * 17.0), f = abs(fract(a * n) - 0.5), from = inner + 0.34 * h1(i * 3.1 + seed); return step(0.42, h) * smoothstep(0.0, 0.03, r - from) * smoothstep(0.06, -0.02, f - clamp((r - from) * 0.9, 0.0, 0.4)); }
float edge(vec4 a, vec4 b){
  float w = max(a.a, b.a); if(w <= 0.0) return 0.0;
  float id = smoothstep(0.006, 0.022, abs(a.b - b.b));
  float cr = smoothstep(0.24, 0.62, length(a.rg - b.rg) * 1.35) * 0.85;
  return max(id, cr) * w;
}
void main(){
  vec2 px = 1.0 / uSize, asp = vec2(uSize.x / uSize.y, 1.0);
  vec3 b1 = texture(uBrush, q * asp * 0.8 + uBoil).rgb, b2 = texture(uBrush, q * asp * 2.7 - uBoil).rgb;
  vec2 at = q + (vec2(b1.r, b2.g) - 0.5) * px * uWide * 3.0;           // 손이 떨린 만큼
  float r = uWide * (0.62 + 0.75 * b1.g);                                // 누르는 힘
  vec4 a = texture(uInk, at + px * r * vec2(-0.7, -0.7)), b = texture(uInk, at + px * r * vec2(0.7, 0.7));
  vec4 c = texture(uInk, at + px * r * vec2(0.7, -0.7)), d = texture(uInk, at + px * r * vec2(-0.7, 0.7));
  float e = max(edge(a, b), edge(c, d));
  vec3 col = texture(uColor, q + (vec2(b2.r, b1.b) - 0.5) * px * 0.8).rgb;
  float dry = 0.80 + 0.30 * smoothstep(0.25, 0.6, b2.b);
  col = mix(col, col * 0.16 + vec3(0.018, 0.034, 0.044), clamp(e * dry, 0.0, 1.0));
  float paper = texture(uBrush, gl_FragCoord.xy / 512.0 / max(1.0, uWide * 0.8)).b;
  col *= 0.965 + 0.07 * paper;
  col = min(col * 1.10 + 0.004, 1.0); vec2 m = (q - 0.5) * vec2(1.0, 0.85); col *= 1.0 - smoothstep(0.16, 0.62, dot(m, m) * 1.9) * 0.45;
  if(uPull > 0.002){ float l = dot(col, vec3(0.3, 0.55, 0.15)), keep = smoothstep(0.16, 0.42, col.r - col.b) * smoothstep(0.3, 0.6, col.r), t = uPull * (1.0 - keep); col = mix(col, vec3(l) * vec3(0.55, 0.88, 1.06), t * 0.6) * (1.0 - 0.12 * t); col *= 1.0 - t * 0.6 * smoothstep(0.12, 0.62, dot(m, m) * 1.9); col = mix(col, vec3(0.012, 0.024, 0.032), rays((q - vec2(0.55, 0.56)) * asp, 110.0, 1.02 - 0.5 * uPull, uTick) * smoothstep(0.25, 0.8, uPull) * 0.9); }
  if(uBurst > 0.002){ vec2 v = (q - vec2(0.5, 0.56)) * asp; float l = dot(col, vec3(0.3, 0.55, 0.15)); col = min(col * (1.0 + 0.42 * uBurst) + vec3(0.09, 0.05, 0.012) * uBurst, 1.0); col = mix(col, vec3(1.0, 0.93, 0.74), rays(v, 84.0, 0.24 + (1.0 - uBurst) * 0.75, uTick) * smoothstep(0.35, 0.75, uBurst) * 0.95); col = mix(col, mix(vec3(0.07, 0.05, 0.05), vec3(1.0, 0.9, 0.68), step(0.2, l + (b1.r - 0.5) * 0.12)), uSnap); }
  col = mix(vec3(0.018, 0.034, 0.044), col, uDim);
  o = vec4(col, 1.0);
}`;

export class Painter {
  constructor(canvas) {
    const g = this.gl = new T.WebGLRenderer({ canvas, antialias: false, powerPreference: 'high-performance', alpha: false, stencil: false });
    g.autoClear = true; g.setClearColor(0x05090b, 1); g.info.autoReset = false;
    this.rt = new T.WebGLRenderTarget(4, 4, { count: 2, samples: 4, minFilter: T.LinearFilter, magFilter: T.LinearFilter, generateMipmaps: false });
    this.shade = new T.WebGLRenderTarget(2048, 2048, { depthTexture: new T.DepthTexture(2048, 2048, T.UnsignedIntType), minFilter: T.NearestFilter, magFilter: T.NearestFilter });
    NIGHT.uShade.value = this.shade.depthTexture;
    this.eye = new T.PerspectiveCamera(128, 1, 0.9, 40); this.eye.layers.set(1);
    this.quad = new T.Mesh(new T.PlaneGeometry(2, 2), new T.ShaderMaterial({
      glslVersion: T.GLSL3, vertexShader: FULL, fragmentShader: FINISH, depthTest: false, depthWrite: false,
      uniforms: { uColor: { value: this.rt.textures[0] }, uInk: { value: this.rt.textures[1] }, uBrush: NIGHT.uBrush, uSize: { value: new T.Vector2() }, uWide: { value: 1.5 }, uBoil: { value: 0 }, uDim: { value: 1 }, uPull: { value: 0 }, uBurst: { value: 0 }, uSnap: { value: 0 }, uTick: { value: 0 } },
    }));
    this.quad.frustumCulled = false; this.flat = new T.Scene(); this.flat.add(this.quad); this.flatEye = new T.OrthographicCamera(-1, 1, 1, -1, 0, 1);
    this.ratio = Math.min(Math.max(devicePixelRatio || 1, 1.5), 2); this.shadeAge = 1e9;
  }
  get u() { return this.quad.material.uniforms; }
  resize(w, h) {
    this.w = w; this.h = h;
    this.gl.setPixelRatio(this.ratio); this.gl.setSize(w, h, false);
    const W = Math.round(w * this.ratio), H = Math.round(h * this.ratio);
    this.rt.setSize(W, H); this.u.uSize.value.set(W, H);
    // 선 굵기는 화면 크기를 따른다: 그림책을 가까이 들든 멀리 들든 같은 붓.
    this.u.uWide.value = Math.max(0.9, Math.min(w, h * 1.5) / 1050) * this.ratio * 0.92;
  }
  aimLamp(from, dir) {
    NIGHT.uLamp.value.copy(from); NIGHT.uAim.value.copy(dir).normalize();
    this.eye.position.copy(from); this.eye.up.set(0, 0, -1); this.eye.lookAt(from.x + dir.x, from.y + dir.y, from.z + dir.z); this.eye.updateMatrixWorld();
    NIGHT.uShadeAt.value.set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.5, 0, 0, 0, 1).multiply(this.eye.projectionMatrix).multiply(this.eye.matrixWorldInverse);
    this.shadeAge = 1e9;
  }
  draw(scene, camera, now) {
    const g = this.gl; g.info.reset();
    if (now - this.shadeAge > 0.125 || this.shadeAge > 1e8) { // 그림자는 셀 애니처럼 띄엄띄엄 다시 그린다
      this.shadeAge = now; scene.overrideMaterial = DEPTH; g.setRenderTarget(this.shade); g.render(scene, this.eye); scene.overrideMaterial = null;
    }
    NIGHT.uPix.value = this.rt.height * 0.5 * camera.projectionMatrix.elements[5] / this.ratio;
    g.setRenderTarget(this.rt); g.render(scene, camera);
    g.setRenderTarget(null); g.render(this.flat, this.flatEye);
  }
}
