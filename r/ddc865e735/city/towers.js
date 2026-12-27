// 마천루 다섯 = 릴 다섯. 한 채는 열여섯 덩이, 한 덩이는 한 박(열여섯째 음표)과 네 층. 켜진 창이 음이다.
import * as T from './lib/three.module.js';
import { U, AIR, G } from './look.js';
import { sheet, LABEL } from './hand.js';
import { body, H0 } from './body.js';
import { SHARE } from './vu.js';
export const NAMES = ['Beat', 'Chords', 'Melody', 'Sound', 'Story'];
const OUT = `layout(location = 0) out vec4 o; layout(location = 1) out vec4 k;`, ease = (x) => 1 - (1 - x) ** 3, clamp = (x) => Math.max(0, Math.min(1, x));
function sign(name) {
  const [c, g] = sheet(512, 184), draw = () => { g.clearRect(0, 0, 512, 184); g.font = `128px ${LABEL}`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillStyle = '#000'; for (let x = 60; x < 460; x += 56) g.fillRect(x, 132, 7, 52); g.fillRect(30, 146, 452, 7); const w = g.measureText(name.toUpperCase()).width, s = Math.min(1, 492 / w); g.translate(256, 78); g.scale(s, 1); g.lineJoin = 'round'; g.lineWidth = 11; g.strokeStyle = '#000'; g.strokeText(name.toUpperCase(), 0, 0); g.fillStyle = '#fff'; g.fillText(name.toUpperCase(), 0, 0); }; draw();
  const t = new T.CanvasTexture(c); t.generateMipmaps = true; t.minFilter = T.LinearMipmapLinearFilter; t.anisotropy = 4; t.colorSpace = T.NoColorSpace; return { t };
}
const FRAG = /* glsl */`${AIR}
uniform sampler2D uPat; uniform float uTower, uSpinT, uHush; in vec3 vW, vN, vPart; flat in vec4 vS; flat in vec2 vK; ${OUT}
// vS = 비틀림, 맞물림의 번쩍임, 지금 박, 켜짐. vK = 몇째 덩이, 씨앗
void main(){
  int T0 = int(uTower); float part = floor(vPart.z + 0.5), b = texture(uBrush, vec2(vW.x + vW.z, vW.y) * 0.013).r, dist = length(vW - cameraPosition); vec3 n = normalize(vN), C = uLight[T0], hotC = vec3(1.0, 0.955, 0.80);
  float nl = dot(n, normalize(vec3(-0.42, 0.30, 0.86))) + (b - 0.5) * 0.10; vec3 wall = nl > 0.52 ? uFace[0] : nl > 0.12 ? mix(uFace[0], uFace[1], 0.62) : uFace[1]; wall = mix(wall, wall * (0.8 + C * 0.4), 0.55);
  wall = mix(wall, nl > 0.52 ? mix(uWarm[0], uWarm[1], 0.22) * 0.92 : uWarm[0] * (nl > 0.12 ? 0.74 : 0.60), uHot * 0.80); wall = dusk(wall); float lineW = clamp(84.0 / dist, 0.22, 1.0), id = vK.y; vec3 c = wall; float spin = vS.x, on = vS.w;
  float lane = clamp(floor(vPart.x * 4.0), 0.0, 3.0), note = texelFetch(uPat, ivec2(T0 * 4 + int(lane), int(vK.x)), 0).r * on; if(part == 1.0 || part == 5.0) note = 0.0;
  float seam = step(0.02, spin);
  if(part < 0.5){
    // 갈래마다 창이 다르다: 세로로 긴 창, 작은 네모, 둥근 머리 창, 가로띠, 큰 유리
    vec2 N0 = T0 == 0 ? vec2(8.0, 2.0) : T0 == 1 ? vec2(12.0, 5.0) : T0 == 2 ? vec2(8.0, 4.0) : T0 == 3 ? vec2(4.0, 4.0) : vec2(8.0, 2.0), M = T0 == 0 ? vec2(0.10, 0.08) : T0 == 1 ? vec2(0.20, 0.21) : T0 == 2 ? vec2(0.17, 0.13) : T0 == 3 ? vec2(0.015, 0.24) : vec2(0.07, 0.10);
    vec2 q = vPart.xy * N0, cell = floor(q), f = fract(q), aa = fwidth(q) * 0.7; float r = h1(cell + vec2(vK.x * 17.0 + uTower * 5.0, n.x > 0.6 ? 9.0 : 2.0)), hold = floor(N0.y * 0.5);
    vec2 m = smoothstep(M - aa, M + aa, f) * smoothstep(1.0 - M + aa, 1.0 - M - aa, f); float win = m.x * m.y; if(T0 == 2){ vec2 h = vec2((f.x - 0.5) / (0.5 - M.x), max(0.0, f.y - 0.62) / 0.25); win *= 1.0 - smoothstep(0.92, 1.08, length(h * vec2(step(0.62, f.y), 1.0))); } if(T0 == 4) win *= 1.0 - (1.0 - smoothstep(0.02, 0.02 + aa.x, abs(f.x - 0.5))) * step(aa.x, 0.3);
    vec3 glass = mix(uSky[0], uFace[1], 0.55) * 0.72; float sheen = step(0.5, fract((vPart.x * 1.1 + vPart.y * 0.35 + vK.x * 0.31) * 0.8)); glass = mix(glass, uSky[2], 0.10 + 0.10 * sheen); glass = mix(glass, uWarm[2], uHot * 0.18 * (1.0 + sheen));
    // 기둥과 처마가 창에 드리우는 그늘: 평면 색 한 칸으로 깊이를 낸다
    float shade = max(step(fract(vPart.x * 4.0), T0 == 3 ? 0.0 : 0.15), step(0.90, vPart.y)); 
    float lit = 0.0; vec3 l = C;
    if(note > 0.5) lit = step(0.05, r); else if(note > 0.0) lit = step(abs(cell.y - hold), 0.1) * 0.82; else lit = step(r, 0.045 * on) * 0.42;
    l = mix(C, uLight[1], 0.22 * fract(r * 31.0)) * (0.90 + 0.14 * fract(r * 53.0));
    // 돌 때: 창이 저마다 뒤섞인다
    if(spin > 0.01){ float k = floor(uSpinT * 15.0), rr = h1(cell * vec2(1.0, 3.0) + vec2(vK.x * 7.0 + k, uTower * 3.0 + k * 0.5)); float grp = h1(vec2(lane + k, vK.x + uTower * 9.0)); lit = max(lit, step(rr, 0.72) * step(grp, 0.55)); l = uLight[int(floor(grp * 1.8 * 5.0)) % 5]; }
    float now = vS.z; l = mix(l, mix(hotC, uLight[1], 0.38 * vS.y), clamp(now * 0.85 + vS.y, 0.0, 1.0)); lit = max(lit, vS.y * step(r, 0.8)); glass = mix(glass, C, now * 0.16);
    // 사람과 커튼: 가까이 가면 창마다 다르다
    float blind = step(1.0 - 0.45 * fract(r * 71.0), f.y) * step(0.55, fract(r * 19.0)); l *= 1.0 - 0.17 * blind;
    c = mix(wall * 0.84, mix(glass, l, lit), win); c *= 1.0 - shade * mix(0.40, 0.16, lit * win); if(win > 0.5) id = fract(id + 0.011 * mod(cell.x + cell.y, 2.0));
  } else if(part < 1.5){ c = wall * 0.94; }
  else if(part > 2.5 && part < 3.5 && uSnow > 0.01) c = mix(wall, mix(uSky[2], vec3(0.88, 0.93, 0.97), 0.75), uSnow * (1.0 - 0.6 * uHot));
  else if(part < 5.5){ c = part > 4.5 ? mix(wall, uFace[2], (T0 == 0 ? 0.62 : 0.40) * (1.0 - uHot)) * (n.z > 0.35 || nl > 0.4 ? 1.10 : 0.80) : wall * (part > 3.5 && part < 4.5 ? 0.6 : part > 2.5 && part < 3.5 ? 1.15 : 1.12); if(part < 2.5 && nl > 0.4) c = mix(c, uFace[2], 0.30 * (1.0 - uHot)); if(part < 2.5 || part > 4.5) c = mix(c, C, (note > 0.5 ? 0.26 : 0.0) + 0.30 * vS.z + vS.y * 0.5); if(part < 2.5) c = mix(c, mix(uLight[0], uLight[1], 0.6), 0.42 * spin * step(vPart.y, 1.0)); id = fract(id + 0.04); }
  else if(part < 6.5){ float hot = max(seam, vS.y); vec3 g = mix(mix(uLight[0], uLight[1], 0.55), hotC, 0.55); c = mix(uFace[1] * 0.45, mix(g, C, 0.12), hot); id = fract(id + 0.09); }
  else if(part > 7.5 && part < 8.5){ c = mix(mix(uFace[1], vec3(0.24, 0.44, 0.28), 0.55), mix(uFace[2], vec3(0.40, 0.62, 0.36), 0.5), step(0.35, nl)); c = mix(c, uWarm[1] * 0.8, uHot * 0.45); c = mix(c, vec3(0.86, 0.91, 0.95), 0.7 * uSnow * step(0.4, n.y)); c = dusk(c); id = fract(id + vPart.x * 0.2 + 0.21); }
  else if(part > 8.5){ c = mix(uFace[1] * 0.5, C, 0.18 + 0.4 * vS.y); id = fract(id + 0.31); }
  else { c = n.y > 0.7 ? mix(uFace[2], uFace[0], 0.3) : wall; c = mix(c, mix(uSky[2], vec3(0.88, 0.93, 0.97), 0.75), uSnow * step(0.7, n.y)); c = mix(c, uWarm[2], uHot * 0.7 * step(0.7, n.y)); id = fract(id + vPart.x + 0.3); }
  c *= mix(0.62, 1.0, max(on, max(spin, vS.y))); c *= 1.0 - 0.66 * uHush;
  // 아래에서 올라오는 거리의 불빛
  float g = 1.0 - (vW.y - GY) / 62.0 + (b - 0.5) * 0.35, pw = power(vec2(vW.x, vW.z) , 0.0).x; if(part != 0.0 || g > 0.0) c = mix(c, mix(uLight[0], uLight[1], 0.35), pw * (0.10 * step(0.0, g) + 0.14 * step(0.45, g)));
  o = vec4(air(c, vW), 1.0); vec3 vn = normalize(mat3(viewMatrix) * n); k = vec4(vn.xy * 0.5 + 0.5, id, lineW);
}`;

export function towers(scene, spots, still) {
  const pat = new T.DataTexture(new Float32Array(20 * 16), 20, 16, T.RedFormat, T.FloatType); pat.needsUpdate = true; const spinT = { value: 0 };
  const all = spots.map((s, i) => {
    const R = s.w / 2, st = Array.from({ length: 16 }, () => new T.Vector4(0, 0, 0, 1)), at = Array.from({ length: 16 }, () => new T.Vector4()), b = body(i, [0.3, 0.4, 0.6, 0.3, 0.3, 0.6], R);
    const mat = new T.ShaderMaterial({ glslVersion: T.GLSL3, uniforms: { ...U, uPat: { value: pat }, uTower: { value: i }, uSpinT: spinT, uHush: { value: 0 }, uAtK: { value: at }, uStK: { value: st }, uHy: { value: 1 }, uZ0: { value: s.z }, uZk: { value: new Float32Array(16) }, uHk: { value: new Float32Array(16).fill(1) } }, vertexShader: /* glsl */`uniform vec4 uAtK[16], uStK[16]; uniform float uZk[16], uHk[16]; uniform float uHy, uZ0, uTower; in vec3 aPart; in float aK; out vec3 vW, vN, vPart; flat out vec4 vS; flat out vec2 vK; void main(){ int i = int(aK + 0.5); vec4 A = uAtK[i]; float c = cos(A.z), s = sin(A.z); mat2 M = mat2(c, -s, s, c); vec3 P = position; P.xz = M * P.xz * A.w; vec4 w = vec4(P.x + A.x, (min(P.y, 16.0) * uHk[i] + max(P.y - 16.0, 0.0)) * uHy + A.y, P.z + uZ0 + uZk[i], 1.0); vW = w.xyz; vN = vec3(M * normal.xz, normal.y).xzy; vPart = aPart; vS = uStK[i]; vK = vec2(aK, fract(uTower * 0.171 + aK * 0.053 + 0.07)); gl_Position = projectionMatrix * viewMatrix * w; }`, fragmentShader: FRAG, side: T.DoubleSide });
    const mesh = new T.Mesh(b.geo, mat); mesh.frustumCulled = false; scene.add(mesh);
    const sg = sign(NAMES[i]), sw = s.sign, sm = new T.ShaderMaterial({ glslVersion: T.GLSL3, side: T.DoubleSide, uniforms: { ...U, uMap: { value: sg.t }, uOn: { value: 1 }, uTower: { value: i } }, vertexShader: `out vec2 q; out vec3 vW; void main(){ q = uv; vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; gl_Position = projectionMatrix * viewMatrix * w; }`,
      fragmentShader: /* glsl */`${AIR} uniform sampler2D uMap; uniform float uOn, uTower; in vec2 q; in vec3 vW; ${OUT} void main(){ vec4 t = texture(uMap, gl_FrontFacing ? q : vec2(1.0 - q.x, q.y)); if(t.a < 0.5) discard; vec3 C = mix(uLight[int(uTower)], vec3(1.0, 0.95, 0.82), 0.45); vec3 c = mix(uFace[1] * 0.35, mix(uFace[0], C, uOn), step(0.5, t.r)); o = vec4(c, 1.0); k = vec4(0.5, 0.5, 0.71, 0.0); }` });
    const board = new T.Mesh(new T.PlaneGeometry(sw, sw * 0.359), sm); board.renderOrder = 3; scene.add(board);
    return { ...s, i, R, H: s.H, b, pose: at, st, to: null, mat, mesh, board, sm, ch: Array.from({ length: 16 }, () => ({ a: 0, w: 0, amt: 0, flash: 0, on: 1, mode: 0, stop: 0, from: 0, to: 0, t0: 0, began: 0 })), now: -1, on: 1, next: null, vu: 0, calm: 0, lift: 0 };
  });
  const row = (i, k, B) => { for (let c = 0; c < 4; c++) pat.image.data[k * 20 + i * 4 + c] = B[k * 4 + c]; pat.needsUpdate = true; };
  return { all, pat, order: 0,
    /** 새 모양으로: 층들이 가장 빠르게 도는 동안 갈아 끼운다. 줄거나 내려가지 않는다. v = { h, q } */
    shape(i, v, at, now = false) { const a = all[i]; a.to = { ...v, worn: false }; a.toAt = at; if (now) { this.wear(a); a.H = a.to.h; a.to = null; } },
    wear(a) { const v = a.to; a.mesh.geometry.dispose(); a.b = body(a.i, v.q, a.R); a.mesh.geometry = a.b.geo; v.worn = true; v.h = Math.min(v.h, (294 - a.b.top) / 16.4); },
    set(i, B) { for (let k = 0; k < 16; k++) row(i, k, B); },
    dark(i) { for (const c of all[i].ch) c.on = 0; all[i].on = 0; },
    /** 비틀기: 위에서 아래로 물결처럼 번진다. */
    spin(i, t, lag = 0) { all[i].ch.forEach((c, k) => { c.mode = 1; c.began = t + lag + k * 0.032; const pack = Math.floor((k + i) / 3); c.dir = (pack + i) % 2 ? 1 : -1; c.speed = 3.4 + 2.4 * Math.abs(Math.sin(k * 1.7 + i * 2.1)); }); all[i].spun = t + lag; },
    /** 맞물리기: at에 마지막 덩이가 맞는다. 위에서 아래로 착착. */
    land(i, at, B, span = 0.62) { const a = all[i]; a.next = B; a.at = at; a.ch.forEach((c, k) => { c.stop = at - (span * (15 - k)) / 15; }); },
    /** 터짐: 다섯 채의 창이 위에서 아래로 한꺼번에 켜진다. */
    flare(t) { this.flareAt = t; },
    update(dt, t, playing) {
      spinT.value = t; let hit = 0;
      for (const a of all) {
        if (a.to) { const v = a.to; if (t < a.toAt) {} else if (!v.worn) this.wear(a); else { a.H += (v.h - a.H) * Math.min(1, dt * 4); if (Math.abs(a.H - v.h) < 0.004) { a.H = v.h; a.to = null; } } }
        let y = G; const wd = 1, Q = a.b.fold; a.mat.uniforms.uHy.value = a.H / H0; const M = [], H = a.H, still0 = a.ch.every((c) => c.mode !== 1 && c.mode !== 2); a.calm += ((still0 && a.on ? 1 : 0) - a.calm) * Math.min(1, dt * (still0 ? 14 : 9)); a.lift = a.vu * a.calm;
        for (let k = 15; k >= 0; k--) { const c = a.ch[k];
          if (c.mode === 1 && t >= c.began) { c.on = 0; c.amt += (1 - c.amt) * Math.min(1, dt * 5); c.w += (c.dir * c.speed - c.w) * Math.min(1, dt * 3.2); c.a += c.w * dt; if (c.stop && t > c.stop - (Q > 2 ? 0.42 : 0.30)) { c.mode = 2; c.from = c.a; c.t0 = t; const d = c.dir; c.to = d > 0 ? Math.ceil((c.a + 0.5) / Q) * Q : Math.floor((c.a - 0.5) / Q) * Q; } }
          if (c.mode === 2) { const x = clamp((t - c.t0) / Math.max(0.05, c.stop - c.t0)); c.a = c.from + (c.to - c.from) * (x < 1 ? x * x * (2.35 - 1.35 * x) : 1); c.amt = 1 - x ** 6; if (x >= 1) { c.mode = 3; c.t0 = t; c.flash = 1; c.on = 1; c.stop = 0; c.amt = 0; c.w = 0; if (a.next) row(a.i, k, a.next); hit++; } }
          if (c.mode === 3) { const x = t - c.t0; c.a = c.to + c.dir * 0.10 * Math.exp(-x * 13) * Math.sin(x * 40); if (x > 0.5) { c.mode = 0; c.a = 0; } }
          c.flash *= Math.exp(-dt * 6.5); { const x = t - (this.flareAt ?? -99) - [k * 0.03, (15 - k) * 0.03, Math.abs(k - 7.5) * 0.055, a.i * 0.09 + k * 0.012, Math.abs(a.i - 2) * 0.16 + (15 - k) * 0.012][this.order]; if (x >= 0 && x < 1.6) c.flash = Math.max(c.flash, 1 - (x / 1.6) ** 2); } const gone = c.amt * 2.3; y += gone; const g = 1 + a.lift * SHARE[k]; a.mat.uniforms.uHk.value[k] = g; M[k] = y; y += H * g; }
        const bend = (k) => Math.sin(t * 3.1 + k * 0.42 + a.i * 1.9) * 3.4 * a.ch[k].amt * (1 - k / 17) * a.R / 14; for (let k = 0; k < 16; k++) { const c = a.ch[k], beat = playing && a.on && a.now >= 0 ? Math.max(0, 1 - ((a.now - k + 16) % 16) / 1.6) : 0, f = wd * (1 + 0.03 * beat + 0.05 * c.flash); const sl = a.b.slide ? a.b.slide[k] * a.R * (1 - c.amt) * wd : 0; a.pose[k].set(a.x + bend(k) + sl * Math.cos(a.turn), M[k], a.turn + a.b.square + c.a, f); a.mat.uniforms.uZk.value[k] = -sl * Math.sin(a.turn); a.st[k].set(c.amt, c.flash, beat, c.on); }
        a.y = y; if (a.spun && t >= a.spun) { a.on = 0; a.spun = 0; } if (!a.on && a.ch.every((c) => c.on)) a.on = 1;
        const f = a.R * a.b.front * wd + 1.2; a.board.position.set(a.x + bend(0) + Math.sin(a.turn) * f, y + a.sign * 0.176, a.z + Math.cos(a.turn) * f); a.board.rotation.set(-0.12, a.turn, 0, 'YXZ'); a.sm.uniforms.uOn.value = a.on ? 1 : 0.28;
      }
      return hit;
    } };
}
