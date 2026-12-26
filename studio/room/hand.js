// 손으로 그은 듯한 선과 붓 자국. 모든 무늬는 여기서 코드로 그린다.
import * as T from '../lib/three.module.js';

export function dice(seed) { let a = seed >>> 0 || 1; return () => { a = (a + 0x6d2b79f5) | 0; let t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }; }
export const rnd = dice(90125);
export const LABEL = '"Do Hyeon","Apple SD Gothic Neo",sans-serif', PEN = 'Gaegu,"Apple SD Gothic Neo",sans-serif';

export function sheet(w, h) { const c = document.createElement('canvas'); c.width = w; c.height = h; return [c, c.getContext('2d')]; }
export function picture(c, { repeat = false, live = false } = {}) {
  const t = new T.CanvasTexture(c); t.colorSpace = T.NoColorSpace; t.anisotropy = live ? 4 : 8;
  if (repeat) t.wrapS = t.wrapT = T.RepeatWrapping;
  t.minFilter = T.LinearMipmapLinearFilter; t.generateMipmaps = true; return t;
}

/** 굵기가 살아 있는 떨리는 선. */
export function line(g, x0, y0, x1, y1, w = 2, color = '#10181b', shake = 1) {
  const d = Math.hypot(x1 - x0, y1 - y0), n = Math.max(2, Math.round(d / 16)), nx = -(y1 - y0) / (d || 1), ny = (x1 - x0) / (d || 1);
  let o = (rnd() - 0.5) * shake; g.strokeStyle = color; g.lineCap = 'round';
  let px = x0 + nx * o, py = y0 + ny * o;
  for (let i = 1; i <= n; i++) {
    o = o * 0.72 + (rnd() - 0.5) * shake * 1.2; const t = i / n, x = x0 + (x1 - x0) * t + nx * o, y = y0 + (y1 - y0) * t + ny * o;
    g.lineWidth = w * (0.72 + 0.5 * rnd()) * (t > 0.92 || t < 0.08 ? 0.75 : 1);
    g.beginPath(); g.moveTo(px, py); g.lineTo(x, y); g.stroke(); px = x; py = y;
  }
}
export function box(g, x, y, w, h, wide = 2, color, shake = 1) {
  line(g, x - 1, y, x + w + 1, y, wide, color, shake); line(g, x + w, y - 1, x + w, y + h + 1, wide, color, shake);
  line(g, x + w + 1, y + h, x - 1, y + h, wide, color, shake); line(g, x, y + h + 1, x, y - 1, wide, color, shake);
}
export function ring(g, x, y, r, wide = 2, color = '#10181b', from = 0, to = 7) {
  const n = Math.max(10, Math.round(r)); g.strokeStyle = color; g.lineCap = 'round'; const span = Math.min(to - from, 6.35); let p = null;
  for (let i = 0; i <= n; i++) { const a = from + span * i / n, q = r + (rnd() - 0.5) * 0.9, c = [x + Math.cos(a) * q, y + Math.sin(a) * q]; if (p) { g.lineWidth = wide * (0.7 + 0.5 * rnd()); g.beginPath(); g.moveTo(...p); g.lineTo(...c); g.stroke(); } p = c; }
}
export function text(g, s, x, y, size, color, { font = LABEL, align = 'center', turn = 0 } = {}) {
  g.save(); g.translate(x, y); g.rotate(turn + (rnd() - 0.5) * 0.012); g.font = `${size}px ${font}`; g.textAlign = align; g.textBaseline = 'middle'; g.fillStyle = color; g.fillText(s, 0, 0); g.restore();
}
/** 붓이 지나간 자국을 여러 겹 얹는다. */
export function wash(g, x, y, w, h, colors, n, size, alpha = 0.12, tilt = 0.25, wrap = false) {
  g.save(); g.beginPath(); g.rect(x, y, w, h); g.clip();
  for (let i = 0; i < n; i++) {
    const cx = x + rnd() * w, cy = y + rnd() * h, len = size * (0.6 + rnd() * 1.6), a = (rnd() - 0.5) * tilt * 2 + (tilt > 1 ? rnd() * 3 : 0);
    g.globalAlpha = alpha * (0.4 + rnd()); g.fillStyle = colors[(rnd() * colors.length) | 0];
    const at = wrap ? [[0, 0], [w, 0], [-w, 0], [0, h], [0, -h]] : [[0, 0]], pts = []; const k = 7;
    for (let j = 0; j <= k * 2; j++) { const t = j <= k ? j / k : 2 - j / k, s = j <= k ? -1 : 1, u = (t - 0.5) * len, v = s * size * 0.2 * (0.6 + rnd() * 0.6) * Math.sin(Math.PI * Math.min(0.96, Math.max(0.04, t))) ** 0.4; const X = cx + u * Math.cos(a) - v * Math.sin(a), Y = cy + u * Math.sin(a) + v * Math.cos(a); pts.push(X, Y); }
    for (const [ox, oy] of at) { g.beginPath(); for (let j = 0; j < pts.length; j += 2) j ? g.lineTo(pts[j] + ox, pts[j + 1] + oy) : g.moveTo(pts[j] + ox, pts[j + 1] + oy); g.fill(); }
  }
  g.restore();
}

/** 이어 붙는 붓 결. R: 넓은 얼룩, G: 중간 붓질, B: 종이 결. */
export function brushes() {
  const N = 512, r = dice(7), out = new Uint8Array(N * N * 4);
  const noise = (cells, seed) => {
    const d = dice(seed), v = Float32Array.from({ length: cells * cells }, d), s = (t) => t * t * (3 - 2 * t);
    return (x, y) => { const X = x / N * cells, Y = y / N * cells, i = X | 0, j = Y | 0, u = s(X - i), w = s(Y - j), at = (a, b) => v[(b % cells) * cells + (a % cells)]; return (at(i, j) * (1 - u) + at(i + 1, j) * u) * (1 - w) + (at(i, j + 1) * (1 - u) + at(i + 1, j + 1) * u) * w; };
  };
  const a = noise(5, 1), b = noise(11, 2), c = noise(27, 3), d = noise(64, 4), e = noise(16, 5), f = noise(170, 6);
  for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) {
    const i = (y * N + x) * 4, wx = (x + 26 * a(x, y)) % N, wy = (y + 34 * b(x, y)) % N;
    const R = 0.5 * a(wx, wy) + 0.3 * b(wx, wy) + 0.2 * c(x, y);
    const G = 0.55 * e((x * 1) % N, (wy * 1) % N) + 0.3 * c((x * 0.5) % N | 0, wy) + 0.15 * d(x, y);
    const B = 0.45 * r() + 0.35 * f(x, y) + 0.2 * d(x, y);
    out[i] = 255 * Math.min(1, Math.max(0, (R - 0.5) * 1.7 + 0.5)); out[i + 1] = 255 * Math.min(1, Math.max(0, (G - 0.5) * 1.6 + 0.5)); out[i + 2] = 255 * B; out[i + 3] = 255;
  }
  const t = new T.DataTexture(out, N, N); t.wrapS = t.wrapT = T.RepeatWrapping; t.minFilter = T.LinearMipmapLinearFilter; t.magFilter = T.LinearFilter; t.generateMipmaps = true; t.needsUpdate = true; return t;
}

/** 흰 바탕 둘레의 밝기 무늬들. 색은 물건이 정하고 무늬는 곱해진다. */
export function patterns() {
  const make = (w, h, f, o) => { const [c, g] = sheet(w, h); f(g, w, h); return picture(c, { repeat: true, ...o }); };
  const wood = make(512, 512, (g, w, h) => {
    g.fillStyle = '#f4f0ea'; g.fillRect(0, 0, w, h); wash(g, 0, 0, w, h, ['#ffffff', '#cbbfb4', '#ddd2c4', '#b7a99c'], 130, 150, 0.16, 0.03, true);
    for (let i = 0; i < 34; i++) { let x = rnd() * w, y = rnd() * h; const n = 3 + rnd() * 9 | 0; for (let k = 0; k < n; k++) { const x2 = x + 22 + rnd() * 50, y2 = y + (rnd() - 0.5) * 5; line(g, x, y, x2, y2, 1 + rnd() * 1.6, 'rgba(40,24,18,.5)', 1); if (rnd() < 0.2) break; x = x2; y = y2; } }
    for (let i = 0; i < 3; i++) { const x = rnd() * w, y = rnd() * h; for (let k = 1; k < 4; k++) { g.save(); g.translate(x, y); g.scale(2.4, 0.7); ring(g, 0, 0, k * 5, 1.2, 'rgba(40,24,18,.45)'); g.restore(); } }
  });
  const floor = make(1024, 1024, (g, w, h) => {
    g.fillStyle = '#eeeae4'; g.fillRect(0, 0, w, h); const n = 8, s = h / n;
    for (let i = 0; i < n; i++) {
      const v = 214 + rnd() * 36 | 0; g.fillStyle = `rgb(${v},${v - 3},${v - 9})`; g.fillRect(0, i * s, w, s); wash(g, 0, i * s, w, s, ['#fff', '#b9b3a9', '#d6cfc4', '#a19a90'], 26, 190, 0.14, 0.02);
      for (let k = 0; k < 9; k++) { const x = rnd() * w, y = i * s + 14 + rnd() * (s - 28); line(g, x, y, x + 40 + rnd() * 150, y + (rnd() - 0.5) * 6, 1.4, 'rgba(20,20,24,.4)', 1.6); }
      line(g, 0, i * s, w, i * s, 5, '#1b2023', 2.2);
      for (let k = 0; k < 2; k++) { const x = (k * 0.5 + 0.13 + rnd() * 0.3) * w; line(g, x, i * s, x, (i + 1) * s, 4, '#1b2023', 1.4); for (const [a, b] of [[-14, 16], [-14, s - 16], [14, 16], [14, s - 16]]) { g.fillStyle = '#23282a'; g.beginPath(); g.arc(x + a, i * s + b, 3, 0, 7); g.fill(); } }
    }
  });
  const wall = make(1024, 1024, (g, w, h) => {
    g.fillStyle = '#ece9e2'; g.fillRect(0, 0, w, h); wash(g, 0, 0, w, h, ['#fff', '#c4c0b8', '#d9d5cc', '#aeb0aa'], 300, 230, 0.10, 0.9, true);
    for (let i = 0; i < 7; i++) { let x = rnd() * w, y = rnd() * h, a = rnd() * 6; for (let k = 0; k < 5; k++) { a += (rnd() - 0.5) * 1.3; const x2 = x + Math.cos(a) * 16, y2 = y + Math.sin(a) * 16; line(g, x, y, x2, y2, 1.6, 'rgba(24,32,34,.5)', 1); x = x2; y = y2; } }
    for (let i = 0; i < 22; i++) { const x = rnd() * w, y = rnd() * h; line(g, x, y, x + 5 + rnd() * 12, y + (rnd() - 0.5) * 6, 1.4, 'rgba(24,32,34,.35)', 1); }
  });
  const plank = make(512, 512, (g, w, h) => { // 벽널
    g.fillStyle = '#efece6'; g.fillRect(0, 0, w, h); wash(g, 0, 0, w, h, ['#fff', '#c1bdb5', '#d5d0c7', '#a9aba6'], 120, 130, 0.12, 1.5, true);
    for (let i = 0; i < 4; i++) { const x = i * w / 4; line(g, x, 0, x, h, 4.4, '#1a2225', 1.6); line(g, x + 7, 0, x + 7, h, 1.4, 'rgba(26,34,37,.55)', 1.2); for (let k = 0; k < 3; k++) { const a = x + 20 + rnd() * 88, b = rnd() * h; line(g, a, b, a + (rnd() - 0.5) * 6, b + 30 + rnd() * 70, 1.4, 'rgba(26,34,37,.4)', 1); } }
  });
  const cloth = make(256, 256, (g, w, h) => { g.fillStyle = '#e6e2da'; g.fillRect(0, 0, w, h); for (let y = 0; y < h; y += 8) for (let x = 0; x < w; x += 8) { const v = 206 + rnd() * 48 | 0; g.fillStyle = `rgb(${v},${v},${v - 6})`; g.fillRect(x, y, 6, 6); } });
  return { wood, floor, wall, plank, cloth };
}
