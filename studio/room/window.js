// 천창 밖: 밤하늘, 겹쳐 선 지붕들, 고가를 지나는 전철, 유리를 타는 비.
import * as T from '../lib/three.module.js';
import { NIGHT } from './ink.js';
import { sheet, picture, line, dice, wash, rnd } from './hand.js';

const W = 2048, H = 512;
/** 도시 한 겹: 색 그림과, 창마다 제 번호를 적은 불빛 그림. */
function city(seed, body, edge, tall, gap) {
  const [c, g] = sheet(W, H), [d, l] = sheet(W, H), r = dice(seed); l.fillStyle = '#000'; l.fillRect(0, 0, W, H);
  let x = -20;
  while (x < W) {
    const w = 60 + r() * 130, h = tall * (0.35 + r() * 0.65) * (r() < 0.16 ? 1.45 : 1), y = H - h, v = r();
    g.fillStyle = body[(v * body.length) | 0]; g.fillRect(x, y, w, h + 4);
    g.save(); wash(g, x, y, w, h, ['#ffffff', '#000000'], 7, 60, 0.05, 1.5); g.restore();
    g.fillStyle = 'rgba(4,14,18,.32)'; g.fillRect(x + w * 0.72, y, w * 0.28, h);
    const kind = r();
    if (kind < 0.3) { g.fillStyle = body[0]; g.beginPath(); g.moveTo(x - 6, y); g.lineTo(x + w / 2, y - 34 - r() * 20); g.lineTo(x + w + 6, y); g.fill(); line(g, x - 6, y, x + w / 2, y - 40, 3, edge); line(g, x + w / 2, y - 40, x + w + 6, y, 3, edge); }
    else if (kind < 0.55) { const a = x + w * 0.2; g.fillStyle = body[1 % body.length]; g.fillRect(a, y - 30, 34, 22); for (const o of [4, 30]) line(g, a + o, y - 8, a + o, y, 2.5, edge); line(g, a, y - 30, a + 34, y - 30, 3, edge); line(g, a, y - 30, a, y - 8, 3, edge); line(g, a + 34, y - 30, a + 34, y - 8, 3, edge); line(g, a, y - 8, a + 34, y - 8, 3, edge); line(g, a - 2, y - 30, a + 17, y - 40, 3, edge); line(g, a + 17, y - 40, a + 36, y - 30, 3, edge); }
    else if (kind < 0.8) { const a = x + w * (0.3 + r() * 0.4), t = 40 + r() * 30; line(g, a, y, a, y - t, 2.4, edge); for (let k = 0; k < 4; k++) line(g, a - 11 + k * 2, y - t + 8 + k * 7, a + 11 - k * 2, y - t + 8 + k * 7, 2, edge); }
    line(g, x, y, x + w, y, 3, edge); line(g, x, y, x, H, 2.4, edge); line(g, x + w, y, x + w, H, 2.4, edge);
    const cw = 13 + r() * 6, ch = 16 + r() * 7;
    for (let b = y + 16; b < H - 12; b += ch + 11) for (let a = x + 11; a < x + w - cw - 6; a += cw + 11) {
      if (r() < 0.2) continue; g.fillStyle = 'rgba(6,20,26,.55)'; g.fillRect(a, b, cw, ch); l.fillStyle = `rgb(${40 + r() * 214 | 0},${r() * 255 | 0},0)`; l.fillRect(a, b, cw, ch);
    }
    x += w + gap * r();
  }
  const a = picture(c), b = picture(d); a.wrapS = b.wrapS = T.RepeatWrapping; b.minFilter = b.magFilter = T.NearestFilter; b.generateMipmaps = false; return [a, b];
}

export function sky() {
  const [far, farLit] = city(11, ['#2b6671', '#27606c', '#2f6c76'], '#1f5260', 190, 8), [near, nearLit] = city(29, ['#173c46', '#1b434d', '#143640'], '#0c2129', 235, 46);
  const u = { ...NIGHT, uFar: { value: far }, uFarLit: { value: farLit }, uNear: { value: near }, uNearLit: { value: nearLit }, uRain: { value: 0.5 }, uFall: { value: 0 }, uBeat: { value: 0 }, uTown: { value: 0.4 }, uTrain: { value: -9 }, uBolt: { value: 0 }, uHue: { value: 0 }, uHot: { value: 0 }, uPhrase: { value: 0 } };
  const m = new T.ShaderMaterial({
    glslVersion: T.GLSL3, uniforms: u,
    vertexShader: `out vec3 vW; out vec2 vP; void main(){ vec4 w = modelMatrix * vec4(position, 1.0); vW = w.xyz; vP = position.xy; gl_Position = projectionMatrix * viewMatrix * w; }`,
    fragmentShader: /* glsl */`precision highp float; in vec3 vW; in vec2 vP; layout(location = 0) out vec4 oColor; layout(location = 1) out vec4 oInk;
uniform sampler2D uBrush, uFar, uFarLit, uNear, uNearLit; uniform float uRain, uFall, uBeat, uTown, uTrain, uBolt, uHue, uHot, uPhrase, uTime;
float h1(float n){ return fract(sin(n * 127.1) * 43758.5453); }
vec4 layer(sampler2D t, vec2 uv){ return uv.y < 0.0 || uv.y > 1.0 ? vec4(0.0) : texture(t, uv); }
void main(){
  vec3 d = vW - cameraPosition; vec2 g = d.xy / -d.z;                      // 눈에서 본 방향
  float up = g.y;
  vec3 b = texture(uBrush, vec2(g.x * 0.5, up * 0.9) + 0.1).rgb, b2 = texture(uBrush, g * vec2(1.3, 3.1) + 0.6).rgb;
  float k = clamp(up * 1.25 + 0.42 + (b.r - 0.5) * 0.28, 0.0, 1.0);
  vec3 lo = mix(vec3(0.235, 0.49, 0.52), vec3(0.33, 0.45, 0.52), uHue), mi = mix(vec3(0.135, 0.36, 0.415), vec3(0.185, 0.32, 0.41), uHue), hi = mix(vec3(0.078, 0.225, 0.285), vec3(0.095, 0.195, 0.285), uHue);
  vec3 c = mix(mix(lo, mi, smoothstep(0.1, 0.55, k)), hi, smoothstep(0.45, 1.0, k));
  float glow = smoothstep(0.9, 0.2, k) * uHot; c = mix(c, mix(vec3(0.92, 0.47, 0.25), vec3(0.47, 0.25, 0.42), smoothstep(0.12, 0.6, k)), glow);   // 도시의 불이 구름 밑을 데운다
  float cl = smoothstep(0.50, 0.56, b.r * 0.6 + b2.g * 0.4 + up * 0.12);   // 붓으로 얹은 구름 두 겹
  c = mix(c, c * vec3(0.86, 0.9, 0.93), cl * 0.75);
  c += vec3(0.16, 0.24, 0.25) * uBolt * smoothstep(0.35, 0.6, b.r + 0.1) ;
  vec2 q = vec2(g.x * 0.30 + 0.37, (up + 0.19) * 1.02);
  vec4 a = layer(uFar, q * vec2(1.0, 1.15)); c = mix(c, mix(a.rgb, vec3(0.34, 0.24, 0.30), uHot * 0.55) * (1.0 + uBolt * 0.35), a.a);
  vec2 w = texture(uFarLit, q * vec2(1.0, 1.15)).rg;
  float on = step(0.1, w.r) * step(w.r, 0.13 + uTown * 0.42 + uHot * 0.5) * step(q.y * 1.15, 1.0) * a.a;
  c = mix(c, mix(vec3(0.80, 0.70, 0.44), vec3(0.52, 0.76, 0.70), step(0.72, w.g)), on * 0.62);
  // 고가와 전철
  float ry = up + 0.022; float deck = step(abs(ry), 0.0055), leg = step(abs(fract(g.x * 5.5) - 0.5), 0.045) * step(ry, 0.0) * step(-0.5, ry);
  c = mix(c, vec3(0.075, 0.19, 0.225), max(deck, leg));
  float tx = g.x - uTrain, body = step(abs(tx), 0.36) * step(0.005, ry) * step(ry, 0.042);
  float car = fract((tx + 0.36) / 0.18), win = step(0.07, car) * step(car, 0.93) * step(0.2, fract(car * 7.0)) * step(0.018, ry) * step(ry, 0.033);
  c = mix(c, mix(vec3(0.13, 0.27, 0.30), vec3(0.96, 0.85, 0.56), win), body);
  vec2 p = vec2(g.x * 0.46 + 0.11, (up + 0.27) * 1.3); vec4 n = layer(uNear, p); c = mix(c, n.rgb * (1.0 + uBolt * 0.2), n.a);
  vec2 v = texture(uNearLit, p).rg; float pop = step(0.55, h1(floor(v.g * 40.0) + uPhrase));
  float lit = step(0.1, v.r) * step(v.r, 0.12 + uTown * 0.3 * (0.6 + 0.6 * pop) + uHot * 0.6) * step(p.y, 1.0) * n.a;
  c = mix(c, mix(vec3(0.93, 0.74, 0.40), vec3(0.58, 0.80, 0.70), step(0.78, v.g)), lit * 0.85);
  // 멀리 떨어지는 비: 가늘고 빠르다
  float farRain = 0.0;
  for(int i = 0; i < 2; i++){ float s = 52.0 + float(i) * 31.0, x = (g.x + up * 0.035) * s, id = floor(x), r = h1(id + float(i) * 57.0), y = up * (2.4 + r) + uFall * (0.9 + r * 0.5) + r * 9.0, cell = floor(y), o = h1(cell * 3.7 + id);
    farRain += step(o, uRain * 0.55) * smoothstep(0.09, 0.03, abs(fract(x) - 0.5)) * smoothstep(0.0, 0.1, fract(y)) * smoothstep(0.42 + 0.3 * r, 0.2, fract(y)); }
  c = mix(c, vec3(0.56, 0.76, 0.77), min(farRain, 1.0) * 0.20);
  // 유리를 타고 내리는 줄기: 머리에 물방울이 맺힌 긴 선
  float s1 = 0.0, head = 0.0;
  for(int i = 0; i < 2; i++){ float cw = i == 0 ? 0.74 : 1.13, x = vP.x / cw + float(i) * 0.37, id = floor(x), r = h1(id * 1.7 + float(i) * 31.0), r2 = h1(id * 2.9 + 7.0 + float(i) * 11.0);
    float T1 = 15.0 + r * 9.0, y = vP.y + uFall * (0.55 + r2 * 0.5) * (i == 0 ? 1.0 : 0.72) + r * 40.0, cy = floor(y / T1), r3 = h1(cy * 5.1 + id * 3.3 + float(i)); if(r3 > 0.30 + uRain * 0.7) continue;
    float f = fract(y / T1) * T1, len = 2.0 + 6.5 * h1(cy + id * 9.1), cx = 0.5 + (r3 - 0.25) * 0.5, off = (fract(x) - cx) * cw, wob = (texture(uBrush, vec2(r, vP.y * 0.05)).g - 0.5) * 0.05;
    float wd = 0.017 + 0.022 * r2; s1 = max(s1, smoothstep(wd + 0.013, wd - 0.006, abs(off + wob)) * step(0.0, f) * step(f, len) * mix(1.0, 0.15, f / len));
    vec2 hp = vec2(off, f - 0.06); head = max(head, smoothstep(0.075, 0.05, length(hp * vec2(1.0, 0.75)))); }
  c = mix(c, vec3(0.60, 0.80, 0.80) * (0.95 + 0.2 * uBeat), s1 * 0.62); c = mix(c, vec3(0.80, 0.93, 0.90), head * 0.8);
  // 앉아 있는 물방울
  vec2 z = vP * 0.92, zi = floor(z); float zr = h1(zi.x * 13.1 + zi.y * 7.7); vec2 zo = fract(z) - vec2(0.2 + 0.6 * h1(zr * 91.0), 0.2 + 0.6 * h1(zr * 37.0)); float zz = length(zo * vec2(1.0, 0.8)), rr = 0.03 + 0.045 * h1(zr * 11.0);
  if(zr < 0.2 + uRain * 0.24) c = mix(c, vec3(0.58, 0.78, 0.78), smoothstep(rr, rr - 0.018, zz) * (1.0 - 0.85 * smoothstep(rr - 0.016, rr - 0.034, zz)) * 0.75);
  c *= 0.97 + 0.07 * (b2.b - 0.5);
  oColor = vec4(c, 1.0); oInk = vec4(0.5, 0.5, 0.003, 0.0);
}`,
  });
  return { material: m, u };
}
