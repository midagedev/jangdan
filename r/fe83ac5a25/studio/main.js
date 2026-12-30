// 원반 하나가 곡이고 믹서이고 편집기다. 고리를 돌리면 그 겹을 새로 짓고, 누르면 펼쳐서 음을 고친다.
import { Engine } from '../engine/engine.js';
import { GENRES } from '../play/reels.js';
import { Disc, RIM } from './disc.js';
import { KEYS as PADS, LANES, LEVELS, Run, chart } from './game.js';
import { LAYERS, mix, numbers, palette } from './look.js';

const $ = (id) => document.getElementById(id), TAU = Math.PI * 2, sleep = (ms) => new Promise((r) => setTimeout(r, ms)), clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const still = matchMedia('(prefers-reduced-motion:reduce)').matches, phone = () => innerWidth <= 760;
const svg = (d) => `<svg viewBox="0 0 24 24" aria-hidden="true">${d}</svg>`;
const ICON = {
  roll: svg('<path d="M20 12a8 8 0 1 1-2.6-5.9M20 3v4.6h-4.6"/>'), on: svg('<path d="M4 9.5v5h3.5L12 18.5v-13L7.5 9.5zM15.5 9a4.4 4.4 0 0 1 0 6M18.3 6.4a8 8 0 0 1 0 11.2"/>'), off: svg('<path d="M4 9.5v5h3.5L12 18.5v-13L7.5 9.5zM16 9.5l5 5M21 9.5l-5 5"/>'),
  undo: svg('<path d="M8 5 4 9l4 4M4 9h10a6 6 0 0 1 0 12h-3"/>'), link: svg('<path d="M10 14a4.5 4.5 0 0 0 6.4 0l3-3A4.5 4.5 0 0 0 13 4.600l-1 1M14 10a4.500 4.500 0 0 0-6.400 0l-3 3A4.500 4.500 0 0 0 11 19.400l1-1"/>'), save: svg('<path d="M12 4v11M7.500 11 12 15.500 16.500 11M5 20h14"/>'),
  left: svg('<path d="M15 5l-7 7 7 7"/>'), right: svg('<path d="M9 5l7 7-7 7"/>'), play: svg('<path d="M7 4.500v15l13-7.500z"/>'), pause: svg('<path d="M6 4.500h4.200v15H6zM13.800 4.500H18v15h-4.200z"/>'),
};
const LABEL = { beat: 'Beat', bass: 'Bass', chords: 'Chords', melody: 'Melody', air: 'Effects' };
const SEED = { beat: 'rhythm', bass: 'rhythm', melody: 'melody', air: 'direct' };
const TELL = { beat: 'New groove', bass: 'New groove', chords: 'New chords, same tune', melody: 'New melody', air: 'New effects' };
const AIR = /crash|rise|riser|fall|swell|climb|radio|far|shout|boom|breeze|^air|fog|fill/, LOW = /bass|^sub|808|^low|^deep|cello|reese|growl|grr|talk|bite|zap|under/, TUNE = /violin|second|lead|song|twin|voice|harmony|line|reply|melody|crown|gem|arp|riff|acid|bell|^top|flip|stream|hum/;
const KIND = ['kick', 'snare', 'perc', 'hat', 'fx'];
const layerOf = (p) => (AIR.test(p.name) ? 'air' : p.drum ? 'beat' : LOW.test(p.name) ? 'bass' : TUNE.test(p.name) ? 'melody' : LOW.test(p.role) ? 'bass' : 'chords');

let e = null, song = null, G = {}, genre = 'house', pal = palette(genre), col = numbers(pal), goal = col, busy = null, looping = null, starting = null;
let run = null, level = 'Easy', base = 0, over = false; const press = [0, 0, 0, 0], chips = [];
let sel = null, win = 0, edge = [1.05, 2.2, 2.7, 3.6, 4.9, RIM - 0.3], sizes = { beat: 1.2, bass: 0.62, chords: 0.95, melody: 1.2, air: 0.3 }, grow = 0, growTo = 1, flat = false, hot = -1;
const spin = Object.fromEntries(LAYERS.map((l) => [l, { off: 0, v: 0, on: false, dip: 0 }])), lit = [0, 0, 0, 0, 0], kicks = [], disc = new Disc($('stage'));

// ── 곡을 읽는다 ──
const cellOf = () => song.bar / 16;
function read() {
  song = e.song ?? e.waiting; if (!song) return;
  G = Object.fromEntries(LAYERS.map((l) => [l, { parts: [], lanes: [], bars: [], lo: 127, hi: 0, all: [] }]));
  song.parts.forEach((p, i) => { const g = G[layerOf(p.layer !== null ? song.parts[p.layer] : p)]; g.all.push(i); if (p.layer === null && p.notes.length) g.parts.push(i); });
  for (const l of LAYERS) {
    const g = G[l]; g.parts.sort((a, b) => KIND.indexOf(song.parts[a].role) - KIND.indexOf(song.parts[b].role)); g.bars = Array.from({ length: song.bars }, () => []); g.long = 1;
    g.parts.forEach((i, k) => { const p = song.parts[i]; for (const n of p.notes) { const b = Math.floor(n[0] / song.bar); if (b >= song.bars) continue; if (!p.drum) { g.lo = Math.min(g.lo, n[2]); g.hi = Math.max(g.hi, n[2]); } g.long = Math.max(g.long, Math.ceil(n[1] / song.bar)); g.bars[b].push({ s: n[0], d: n[1], p: n[2], v: n[3], i, k, drum: p.drum }); } });
    for (const b of g.bars) b.sort((a, c) => a.s - c.s);
  }
  face(); map();
}
/** 이 고리에 줄이 몇 개이고, 음은 어느 줄인가. 펼친 고리는 곡의 음계만 줄로 세운다. */
const SCALE = { true: [0, 2, 3, 5, 7, 8, 10], false: [0, 2, 4, 5, 7, 9, 11] };
function lanes(l) {
  const g = G[l]; if (!g) return { n: 1, at: () => 0 };
  if (l === 'beat' || l === 'air') return { n: Math.max(1, g.parts.length), at: (x) => x.k };
  if (l !== sel) { const n = Math.max(6, g.hi - g.lo + 1); return { n, at: (x) => x.p - g.lo + (n - (g.hi - g.lo + 1)) / 2 }; }
  if (!g.list) { const main = lead(l), used = new Set(main < 0 ? [] : song.parts[main].notes.map((n) => n[2])), lo = Math.min(...used), hi = Math.max(...used); g.list = []; for (let p = lo - 2; p <= hi + 2; p++) if (used.has(p) || SCALE[!!song.key.minor].includes((p - song.key.tonic + 120) % 12)) g.list.push(p); }
  return { n: Math.max(1, g.list.length), at: (x) => { const k = g.list.indexOf(x.p); return k >= 0 ? k : -1; }, pitch: (k) => g.list[k] };
}
/** 펼쳤을 때 손이 닿는 파트: 지금 마디들에서 음이 가장 많은 것. */
function lead(l) { const g = G[l], a = win * song.bar, b = a + span() * song.bar, c = (i, f) => song.parts[i].notes.filter(f).length; if (g.main !== undefined && g.mainAt === win) return g.main; const best = [...g.parts].sort((x, y) => c(y, (n) => n[0] >= a && n[0] < b) - c(x, (n) => n[0] >= a && n[0] < b) || c(y, () => 1) - c(x, () => 1))[0] ?? -1; g.main = best; g.mainAt = win; g.list = null; return best; }
const span = () => (flat ? (phone() ? 1 : 2) : run ? (song?.tempo > 145 ? 3 : 2) : 4);

// ── 시계 ──
const seen = { tick: 0, at: 0 }; let cold = 0;
function tickNow() {
  if (!song) return 0; const now = performance.now(), rate = (song.tempo / 60000) * (song.bar / 4), all = song.bars * song.bar;
  if (!starting) return cold; if (!e.playing) return (seen.tick = e.now.tick);
  if (e.now.tick !== seen.tick) { seen.tick = e.now.tick; seen.at = now; }
  const t = seen.tick + Math.min(140, now - seen.at) * rate - Math.min(0.2, e.ctx.outputLatency || 0) * 1000 * rate; return ((t % all) + all) % all;
}
const firstDrop = (s) => { const x = s.sections.filter((x) => x.start >= 3), d = x.find((x) => /drop|peak|chorus|sabi|tune|show|run|lift/i.test(x.name)) ?? x.find((x) => /hook|again|groove|verse/i.test(x.name)); return d ? Math.max(0, d.start - 2) : 0; };

// ── 듣기 ──
const bins = 32, REACH = 24, trail = [], loudAt = new Float32Array(64); let spec = null, wave = null, loud = 0, loudWas = 0, lastCell = -1;
function listen() {
  const now = new Float32Array(bins); const a = e?.analyser;
  if (a && e.playing) {
    spec ??= new Uint8Array(a.frequencyBinCount); wave ??= new Float32Array(1024); a.getByteFrequencyData(spec); a.getFloatTimeDomainData(wave);
    for (let k = 0; k < bins; k++) { const f0 = 3 * 2 ** (k * 0.265), f1 = Math.max(f0 + 1, 3 * 2 ** ((k + 1) * 0.265)); let m = 0; for (let i = Math.floor(f0); i < f1 && i < spec.length; i++) m = Math.max(m, spec[i]); now[k] = clamp((m / 255 - 0.3 + k * 0.004) * 1.75, 0, 1) ** 1.35; }
    let s = 0; for (const x of wave) s += x * x; loud = clamp(Math.sqrt(s / wave.length) * 3.2, 0, 1);
  } else { loud *= 0.9; const t = performance.now() / 1000; for (let k = 0; k < bins; k++) now[k] = 0.1 + 0.09 * Math.sin(t * 1.3 + k * 0.4); }
  trail.unshift(now); if (trail.length > 100) trail.length = 100;
}

// ── 그린다 ──
const W = { main: 4 }; let ribbon = [], t0 = performance.now(), energy = 0, tilt = 0.86, view = null;
function camera(dt) {
  const w = innerWidth, h = innerHeight, m = phone(); let x, y, px, to;
  const foot = $('line').getBoundingClientRect().top;
  if (run) { const low = $('pads').getBoundingClientRect().top, lanesWide = m ? w * 0.91 : Math.min(680, w * 0.6, (low - 40) * 1.25); px = (lanesWide * RIM) / (edge[4] - edge[0]); x = (m ? w / 2 : w * 0.56) - (px * (edge[4] + edge[0])) / 2 / RIM; y = low - (m ? 46 : 58); to = m ? 0.98 : 0.86; }
  else if (m) { const top = 92, low = sel ? $('shift').getBoundingClientRect().top : $('all').getBoundingClientRect().top; x = w / 2; y = (top + low) / 2; px = Math.min(w * 0.47, ((low - top) / 2) * 0.98); to = sel ? 1.5 : 1.0; }
  else { const left = $('side').getBoundingClientRect().right; x = (left + w) / 2 + 6; const top = sel ? 76 : 20; y = (top + foot) / 2 - (sel ? 0 : 6); px = sel ? Math.min((w - left) * 0.48, (foot - top) * 0.485) : Math.min((w - left) * 0.47, (foot - top) * 0.55); to = sel ? 1.5 : 0.86; }
  px *= 1 + 0.03 * energy; const k = 1 - Math.exp(-dt * 6); view ??= { x, y, px }; view.x += (x - view.x) * k; view.y += (y - view.y) * k; view.px += (px - view.px) * k; tilt += (to - tilt) * k; base += ((run ? Math.PI / 2 : 0) - base) * k;
  disc.look({ tilt, px: view.px, cx: view.x, cy: view.y });
  if (run) { LANES.forEach((_, i) => { const [a] = disc.place(base, edge[i] + 0.05, 0), [b] = disc.place(base, edge[i + 1] - 0.05, 0), q = $('pads').children[i].style; q.left = `${a}px`; q.width = `${b - a}px`; }); const [hx, hy] = disc.place(0, 0, 0.3), c = $('combo').style; c.transform = hx > 90 ? `translate(-50%,-50%) translate(${hx}px,${hy}px)` : ''; c.position = hx > 90 ? 'fixed' : ''; }
  const [cx, cy] = disc.place(0, 0, 0.1), d = clamp(view.px * 0.3, 60, 130), b = $('play').style; b.width = b.height = `${d}px`; b.margin = `${-d / 2}px 0 0 ${-d / 2}px`; b.transform = `translate(${cx}px,${cy}px)`;
}
/** 고리의 폭. 펼친 고리가 나머지를 밀어낸다. */
function face(dt = 1) {
  const base = run ? { beat: 1, bass: 1, chords: 1, melody: 1, air: 0.12 } : { beat: 1.2, bass: 0.62, chords: 0.95, melody: 1.2, air: 0.3 }, total = RIM - 0.3 - 1.05, want = {}; let sum = 0;
  for (const l of LAYERS) { want[l] = sel ? (l === sel ? 5 : 0.28) : base[l]; sum += want[l]; } const k = 1 - Math.exp(-dt * 9); let r = 1.05;
  LAYERS.forEach((l, i) => { sizes[l] += ((want[l] * total) / sum - sizes[l]) * k; edge[i] = r; r += sizes[l]; }); edge[5] = r;
}
const HIT = [1, 0.985, 0.94];
function frame() {
  requestAnimationFrame(frame); const nowMs = performance.now(), dt = Math.min(0.05, (nowMs - t0) / 1000); t0 = nowMs;
  col = Object.fromEntries(Object.entries(goal).map(([k, v]) => [k, mix(col[k], v, 1 - Math.exp(-dt * 4))])); face(dt); camera(dt); listen();
  if (growTo !== grow) { grow = growTo > grow ? Math.min(growTo, grow + dt * 4) : Math.max(growTo, grow - dt * 6); }
  const { fine, coarse } = disc; fine.clear(); coarse.clear(); ribbon = [];
  const t = tickNow(), turn = []; let mode = -1;
  if (song) {
    const bar = song.bar, S = span(), Wt = S * bar, per = TAU / Wt, [A, B] = flat ? [win * bar, win * bar + Wt] : looping ? looping : [0, song.bars * bar], L = B - A, kickRate = Math.exp(-dt * 7);
    if (e.playing && e.now.parts.length) { let en = 0; const s = song.sections.findLast((x) => x.start * bar <= t); en = s ? (fullness[song.sections.indexOf(s)] ?? 0) : 0; energy += (en - energy) * dt; }
    LAYERS.forEach((l, li) => {
      const g = G[l], sp = spin[l], c = goalMix(l), ln = lanes(l), r0 = edge[li] + 0.05, wide = edge[li + 1] - edge[li] - 0.1, lane = wide / ln.n, main = sel === l && l !== 'beat' && l !== 'air' ? lead(l) : -1;
      if (sp.on) { sp.v += (11 - sp.v) * Math.min(1, dt * 4); sp.off += sp.v * dt; sp.dip = Math.min(1, sp.dip + dt * 5); } else if (sp.hold) { sp.dip = Math.min(0.5, sp.dip + dt * 5); } else { const to = Math.round(sp.land ?? 0) * TAU; sp.off += (to - sp.off) * (1 - Math.exp(-dt * 7)); sp.dip *= Math.exp(-dt * 6); if (Math.abs(sp.off - to) < 0.002 && sp.land) { sp.off = 0; sp.land = 0; } }
      turn.push(flat ? Math.PI : sp.off - t * per + base); lit[li] *= kickRate; if (!g) return;
      const up = grow * (1 - sp.dip * 0.8), quiet = g.all.length > 0 && g.all.every((i) => e.silent?.(i)), other = sel && sel !== l;
      const show = (n, at) => {
        const d = at - t, end = d + n.d; let a0, a1, sink = 1;
        if (flat) { a0 = (at - A) * per; a1 = (Math.min(at + n.d, B) - A) * per; if (at < A) return; [a0, a1] = [Math.PI - a1, Math.PI - a0]; }
        else { const tail = -0.06 * Wt, far = 0.84 * Wt; if (end < tail || d > far) return; a0 = Math.max(d, tail) * per; a1 = Math.min(end, far) * per; if (n.drum) a1 = a0; a0 += base; a1 += base; sink = clamp((far - d) / (0.1 * Wt), 0, 1) * (end < 0 ? clamp(1 - end / tail, 0, 1) : 1); }
        const k = ln.at(n); if (k < 0) return; const cell = bar / 16, passed = e.playing && !quiet ? -d : -1, on = passed >= 0 && (n.drum ? passed < cell * 1.6 : end > 0), age = (passed / bar) * (240 / song.tempo);
        const hit = on ? (n.drum ? Math.exp(-age * 9) : 0.55 + 0.45 * Math.exp(-age * 8)) : 0, jump = passed >= 0 && age < 0.7 ? n.v * Math.exp(-age * 7) * Math.abs(Math.cos(age * 13)) : 0;
        if (passed >= 0 && age < 0.05) { lit[li] = Math.max(lit[li], n.v); if (n.drum && song.parts[n.i].role === 'kick') boom(at); }
        const pad = 0.12 * cell * per, len = Math.max(cell * (n.drum ? 0.74 : 0.6) * per, a1 - a0 - pad), ghost = (main >= 0 && n.i !== main) || quiet; let q = c; if (ghost) q = mix(c, goalCol('disc'), 0.62); if (hit > 0.02) q = mix(q, HIT, hit * 0.75);
        const norm = l === 'beat' || l === 'air' ? 0.5 : (n.p - g.lo) / Math.max(1, g.hi - g.lo), thin = other ? 0.35 : 1; let y0 = 0, h, r, w;
        if (l === 'beat') { w = Math.min(lane * 0.8, 0.42); r = r0 + (k + 0.5) * lane; h = (0.08 + 0.22 * n.v) * (KIND.indexOf(song.parts[n.i].role) === 0 ? 1.25 : 0.9); }
        else if (l === 'bass') { w = sel === l ? lane * 0.82 : Math.max(0.17, lane * 1.3); r = r0 + clamp((k + 0.5) * lane, w / 2, wide - w / 2); h = 0.3; }
        else if (l === 'chords') { w = sel === l ? lane * 0.82 : Math.max(0.085, lane * 0.95); r = r0 + clamp((k + 0.5) * lane, w / 2, wide - w / 2); h = 0.12 + 0.1 * n.v; }
        else if (l === 'melody') { w = sel === l ? lane * 0.82 : 0.15; r = r0 + clamp((k + 0.5) * lane, w / 2, wide - w / 2); y0 = sel || ghost ? 0 : 0.3 + 0.75 * norm; h = 0.13; }
        else { w = lane * 0.8; r = r0 + (k + 0.5) * lane; h = 0.14; }
        if (run && l !== 'air') return; if (flat && a1 - a0 < len) a0 = a1 - len; const s = up * sink * thin * (quiet ? 0.25 : 1) * (run ? 0.3 : 1), y = (y0 + jump * (l === 'melody' ? 0.45 : 0.6)) * s; if (s < 0.03) return;
        fine.add(a0 + sp.off, a0 + len + sp.off, r - w / 2, r + w / 2, l === 'melody' || jump > 0.02 ? y : 0, y + h * s, q); return { a0: a0 + sp.off, a1: a0 + len + sp.off, r, y: y + h * s * 0.5, c: q, d: n.d, at };
      };
      const vb0 = Math.floor((t - A) / bar) - g.long - 1, vb1 = flat ? 0 : Math.floor((t - A + 0.84 * Wt) / bar), last = new Map(), bars = Math.max(1, Math.round(L / bar)), first = Math.round(A / bar);
      const each = (n, at) => { const m = show(n, at); if (!m || l !== 'melody' || sel) return; const w = last.get(n.i); if (w && m.at - w.at - w.d < song.bar / 4 && m.a0 > w.a0) tie(w, m); last.set(n.i, m); };
      if (flat) for (let b = first; b < first + bars; b++) for (const n of g.bars[b] ?? []) each(n, n.s); else for (let v = Math.max(vb0, looping || t > bar * 4 ? -99 : 0); v <= vb1; v++) { const m = ((v % bars) + bars) % bars, b = first + m, shift = (v - m) * bar; for (const n of g.bars[b] ?? []) each(n, n.s + shift); }
    });
    // 바늘
    const hand = flat ? Math.PI - ((((t - A) % L) + L) % L) * per : base, hc = goalCol('ink'); if (!sel || flat) fine.add(hand - 0.006, hand + 0.006, 1.0, RIM + 0.1, 0.02, sel ? 0.07 : 0.1, mix(hc, goalCol('text'), 0.92));
    // 바깥 테: 한 바퀴 동안 실제로 난 소리의 크기가 새겨진다.
    const cells = 64, now = Math.floor((t / Wt) * cells); if (now !== lastCell) { loudAt[((now % cells) + cells) % cells] = loud; lastCell = now; } else loudAt[((now % cells) + cells) % cells] = Math.max(loudAt[((now % cells) + cells) % cells], loud);
    for (let k = 0; k < cells; k++) { const d = flat ? Math.PI - (k + 1) * (TAU / cells) : ((now - k) / cells) * TAU - (t / Wt) * TAU + base, i = flat ? k : (((now - k) % cells) + cells) % cells, h = loudAt[i] * (flat ? 1 : 1 - (k / cells) * 0.7); coarse.add(d + 0.012, d + TAU / cells - 0.012, RIM - 0.22, RIM - 0.05, 0, 0.02 + h * 0.45, mix(goalCol('disc'), goalCol('text'), 0.25 + h * 0.6)); }
    if (run) lanesDraw(t, per, dt); mode = LAYERS.indexOf(sel); progress(t);
  }
  sea(); for (let i = 0; i < 6; i++) { const k = kicks[i]; disc.kicks[i * 2] = k ? (nowMs - k) / 1000 : 9; disc.kicks[i * 2 + 1] = k ? 1 : 0; }
  // 가운데 판: 소리의 크기만큼 부푼다.
  for (let k = 0; k < 12; k++) coarse.add((k * TAU) / 12, ((k + 1) * TAU) / 12, 0, 0.92, 0, 0.12 + loud * 0.14, goalCol('ink'));
  disc.draw(col, { edge, turn: turn.length ? turn : [0, 0, 0, 0, 0], lit, steps: span() * 16, hot, open: flat ? mode : -1, lanes: sel && song ? lanes(sel).n : 1 }, new Float32Array(ribbon)); meters();
}
const goalCol = (k) => col[k], goalMix = (l) => col[l];
/** 이웃한 가락의 음을 띠로 잇는다. */
function tie(a, b) {
  const N = 8, w = 0.035, c = mix(b.c, col.ink, 0.18), at = (x) => { const s = x * x * (3 - 2 * x), g = a.a1 + (b.a0 - a.a1) * x; return [g, a.y + (b.y - a.y) * s, a.r + (b.r - a.r) * s]; }; if (b.a0 - a.a1 < 0.001) return;
  for (let i = 0; i < N; i++) { const p = at(i / N), q = at((i + 1) / N); for (const [v, d] of [[p, -w], [p, w], [q, w], [p, -w], [q, w], [q, -w]]) ribbon.push(v[0], v[1], v[2] + d, ...c); }
}
/** 원반 둘레의 바다: 지금 나는 소리의 높낮이가 둘레를 따라 놓이고, 물결로 퍼져 나간다. 낮은 소리가 먼 쪽이다. */
function sea() {
  const { coarse } = disc, half = bins, step = Math.PI / half, swell = 1 + Math.min(run?.combo ?? 0, 60) / 75, lo = mix(col.bg, col.ink, 0.2), hi = mix(col.bg, col.disc, 0.62), peak = mix(col.disc, col.chords, 0.55);
  for (let k = 0; k < REACH; k++) {
    const r = RIM + 0.12 + k * 0.42 + k * k * 0.008, w = 0.42 + k * 0.016, h = trail[Math.min(trail.length - 1, k * 3)]; if (!h) break; const fade = 0.55 + 0.45 * Math.min(1, k / 6);
    for (let i = 0; i < half; i++) { const x = h[half - 1 - i], v = Math.round(x * 7) / 7, y = -0.55 + (x * 1.25 * swell + k * 0.012) * fade, c = v > 0.8 ? mix(hi, peak, (v - 0.7) * 2.6 * (1 - k / REACH)) : mix(lo, hi, v * v * 1.1 + (k % 2) * 0.06); for (const s of [1, -1]) { const a = s > 0 ? i * step : -(i + 1) * step; coarse.add(a, a + step, r, r + w, -2, y, c); } }
  }
}
let lastBoom = -1; function boom(at) { if (at === lastBoom) return; lastBoom = at; kicks.unshift(performance.now()); kicks.length = Math.min(kicks.length, 6); }

// ── 아래 띠 ──
let fullness = [], paper = null;
function map() {
  const c = $('map'), d = Math.min(2, devicePixelRatio || 1), w = (c.width = Math.max(1, Math.round(c.clientWidth * d))), h = (c.height = Math.round(c.clientHeight * d)); if (!song) return;
  paper = new OffscreenCanvas(w, h); const x = paper.getContext('2d'), all = song.bars * song.bar, row = h / 5, order = ['air', 'melody', 'chords', 'bass', 'beat'], p = palette(genre);
  order.forEach((l, k) => { const g = G[l], ln = Math.max(1, l === 'beat' || l === 'air' ? g.parts.length : g.hi - g.lo + 1); x.fillStyle = p[l]; const th = Math.max(1.5 * d, (row - 4 * d) / ln); for (const b of g.bars) for (const n of b) { const q = l === 'beat' || l === 'air' ? n.k : n.p - g.lo; x.fillRect((n.s / all) * w, row * (k + 1) - 2 * d - (q + 1) * ((row - 4 * d) / ln), Math.max(d, (n.d / all) * w - 0.5 * d), th); } });
  const by = song.sections.map((s) => { let n = 0; for (const l of LAYERS) for (let b = s.start; b < s.start + s.bars; b++) n += G[l].bars[b]?.length ?? 0; return n / s.bars; }), top = Math.max(...by, 1); fullness = by.map((v) => v / top);
  const names = []; for (const s of song.sections) { const n = s.name.replace(/^\d+-/, '').replace(/[_\d].*/, ''), z = names.at(-1); if (z && z.n === n) z.bars += s.bars; else names.push({ n, start: s.start, bars: s.bars }); }
  $('names').replaceChildren(...names.map((s) => { const b = document.createElement('button'); b.textContent = s.n; b.title = `${s.n}, ${s.bars} bars`; b.style.left = `${(s.start / song.bars) * 100}%`; b.style.width = `${(s.bars / song.bars) * 100}%`; b.dataset.a = s.start; b.dataset.b = s.start + s.bars; b.onclick = () => { if (looping) loopAt(s.start, s.start + s.bars); go(s.start); }; return b; }));
}
function progress(t) {
  const c = $('map'), x = c.getContext('2d'), w = c.width, h = c.height, all = song.bars * song.bar; if (!paper || paper.width !== w) return; x.clearRect(0, 0, w, h); const sh = (a, b, f) => { x.fillStyle = f; x.fillRect((a / all) * w, 0, ((b - a) / all) * w, h); };
  if (sel) sh(win * song.bar, (win + span()) * song.bar, 'rgba(255,255,255,.2)'); else if (looping) sh(...looping, 'rgba(255,255,255,.14)'); x.drawImage(paper, 0, 0); x.fillStyle = '#f6efe2'; x.fillRect((t / all) * w - 1.5, 0, 3, h);
  const bar = t / song.bar; for (const b of $('names').children) b.classList.toggle('now', bar >= +b.dataset.a && bar < +b.dataset.b);
}
function go(bar) { if (!song) return; cold = bar * song.bar; if (e.song && starting) { e.go(bar * song.bar, false); e.now.tick = bar * song.bar; } if (sel) { win = clamp(Math.floor(bar / span()) * span(), 0, song.bars - span()); shown(); } }
{ const c = $('map'); let on = false; const to = (ev) => { const r = c.getBoundingClientRect(); go(Math.floor(clamp((ev.clientX - r.left) / r.width, 0, 0.999) * song.bars)); }; c.onpointerdown = (ev) => { if (!song) return; on = true; c.setPointerCapture(ev.pointerId); if (looping && !sel) setLoop(false); to(ev); }; c.onpointermove = (ev) => { if (on) to(ev); }; c.onpointerup = c.onpointercancel = () => (on = false); }
function loopAt(a, b) { looping = [a * song.bar, b * song.bar]; if (!sel) e.cycle(...looping); }
function setLoop(on) { if (!song) return; if (on) { const b = tickNow() / song.bar, n = [...$('names').children].find((x) => b >= +x.dataset.a && b < +x.dataset.b); if (n) loopAt(+n.dataset.a, +n.dataset.b); } else { looping = null; if (!sel) e.cycle(0, 0); } $('loop').setAttribute('aria-pressed', !!looping); }
$('loop').onclick = () => setLoop(!looping);

// ── 말 ──
let hush = 0; function say(text, ms = 2600) { $('say').textContent = text; $('say').classList.add('up'); clearTimeout(hush); hush = setTimeout(() => $('say').classList.remove('up'), ms); }
const KEYS = ['C', 'D♭', 'D', 'E♭', 'E', 'F', 'F♯', 'G', 'A♭', 'A', 'B♭', 'B'], NAMES = { dnb: 'Drum & bass', futurebass: 'Future bass', twostep: 'Two-step', vocaloid: 'Vocaloid style' }, nice = (g) => NAMES[g] ?? g[0].toUpperCase() + g.slice(1);
function facts() {
  $('title').textContent = song?.title ?? 'Jangdan Studio'; $('style').textContent = nice(genre); $('facts').textContent = song ? `${Math.round(song.tempo)} BPM  ${KEYS[((song.key.tonic % 12) + 12) % 12]} ${song.key.minor ? 'minor' : 'major'}` : '';
  pal = palette(genre); goal = numbers(pal); for (const [k, v] of Object.entries(pal)) document.documentElement.style.setProperty(`--${k}`, v); $('undo').disabled = !e?.takes; document.title = song ? `${song.title}, Jangdan Studio` : 'Jangdan Studio';
}

// ── 겹의 줄 ──
const row = {};
for (const l of LAYERS) {
  const r = document.createElement('div'); r.className = 'row'; r.style.setProperty('--c', `var(--${l})`);
  r.innerHTML = `<div class="head"><span class="dot"></span><button class="name" aria-expanded="false">${LABEL[l]}</button><button class="icon roll" aria-label="${TELL[l]}" title="${TELL[l]}">${ICON.roll}</button><button class="icon mute" aria-label="Mute ${LABEL[l]}">${ICON.on}</button></div><div class="more" hidden></div>`;
  $('rows').append(r); row[l] = { el: r, more: r.querySelector('.more'), dot: r.querySelector('.dot'), name: r.querySelector('.name'), mute: r.querySelector('.mute') };
  row[l].name.onclick = () => (sel === l ? close() : open(l)); r.querySelector('.roll').onclick = () => roll(l); row[l].mute.onclick = () => mute(l);
  r.onpointerenter = () => (hot = LAYERS.indexOf(l)); r.onpointerleave = () => (hot = -1);
}
function rows() { for (const l of LAYERS) { const g = G[l], R = row[l], off = !!g?.all.length && g.all.every((i) => e.muted(i)); R.el.classList.toggle('off', off); R.el.classList.toggle('none', !g?.parts.length); R.el.classList.toggle('sel', sel === l); R.name.setAttribute('aria-expanded', sel === l); R.mute.innerHTML = off ? ICON.off : ICON.on; } }
function meters() { if (!e?.song || !G.beat) return; for (const l of LAYERS) { let m = 0; for (const i of G[l].all) m = Math.max(m, e.now.parts[i]?.loud ?? 0); row[l].dot.style.transform = `scaleY(${(0.35 + 0.65 * clamp(m * 2.4, 0, 1)).toFixed(3)})`; } }
function mute(l, on) { if (!e?.song) return; const all = G[l].all, want = on ?? !all.every((i) => e.muted(i)); for (const i of all) e.mute(i, want); rows(); if (sel === l) panel(); }
/** 믹서의 손잡이 셋. 값은 곡 전체에 적힌다. */
const DIAL = {
  vol: { name: 'Volume', min: -18, max: 9, def: 0, to: (x) => x, tell: (x) => `${x > 0 ? '+' : ''}${x.toFixed(0)} dB` },
  lp: { name: 'Brightness', min: 0, max: 1, def: 1, to: (x) => 250 * 2 ** (x * 6.1) },
  plt: { name: 'Space', min: 0, max: 1, def: null, to: (x) => x * 0.9 },
};
const dialed = {}; // `${겹} ${손잡이}` → 0~1 자리. 곡이 바뀌면 비운다
function panel() {
  const box = row[sel].more, l = sel, g = G[l]; box.replaceChildren();
  for (const [key, d] of Object.entries(DIAL)) {
    const lab = document.createElement('label'), inp = document.createElement('input'), had = dialed[`${l} ${key}`], first = g.parts[0]; inp.type = 'range'; inp.min = d.min; inp.max = d.max; inp.step = 0.01; const def = d.def ?? clamp((e.now.parts[first]?.[key] ?? 0.2) / 0.9, 0, 1); inp.value = had ?? def; const paint = () => inp.style.setProperty('--v', `${((inp.value - d.min) / (d.max - d.min)) * 100}%`); paint();
    inp.oninput = () => { paint(); const v = d.to(+inp.value); if (!e.song) return; for (const i of g.all) if (!e.muted(i)) e.nudge(i, key, v); }; inp.onchange = () => { if (!e.song) return; const x = +inp.value, back = Math.abs(x - def) < 0.02 && (key !== 'plt'); for (const i of g.all) back ? e.clear(i, key) : e.fix(i, key, d.to(x)); if (back) delete dialed[`${l} ${key}`]; else dialed[`${l} ${key}`] = x; };
    inp.ondblclick = () => { inp.value = def; paint(); for (const i of g.all) e.clear(i, key); delete dialed[`${l} ${key}`]; }; lab.append(d.name, inp); box.append(lab);
  }
  if (l === 'chords' && song.chords.length) chordRow(box);
  const pair = document.createElement('div'), solo = document.createElement('button'), mu = document.createElement('button'), re = document.createElement('button'); pair.className = 'pair'; solo.textContent = 'Solo'; solo.setAttribute('aria-pressed', e.soloed.length > 0); solo.onclick = () => { if (!e.song) return; e.solo(e.soloed.length ? null : g.all, -60); solo.setAttribute('aria-pressed', e.soloed.length > 0); };
  mu.textContent = 'Mute'; mu.setAttribute('aria-pressed', g.all.every((i) => e.muted(i))); mu.onclick = () => mute(l); re.textContent = 'Rewrite'; re.onclick = () => roll(l); pair.append(solo, mu, ...(phone() ? [re] : [])); box.append(pair);
}
let picked = -1;
function chordRow(box) {
  const wrap = document.createElement('div'), moods = document.createElement('div'); wrap.className = 'chords'; moods.className = 'moods'; const a = win * song.bar, b = a + span() * song.bar; let list = song.chords.map((c, i) => [c, i]).filter(([c]) => c[0] < b && c[0] + c[1] > a); if (!list.length) return;
  for (const [c, i] of list) { const q = document.createElement('button'); q.textContent = c[2]; q.dataset.i = i; q.setAttribute('aria-pressed', picked === i); q.onclick = async () => { picked = i; for (const z of wrap.children) z.setAttribute('aria-pressed', z === q); const o = await e.offers(i); moods.replaceChildren(...o.slice(0, 6).map(([how, name]) => { const m = document.createElement('button'); m.innerHTML = `<span></span><i></i>`; m.firstChild.textContent = how; m.lastChild.textContent = name; m.onclick = async () => { e.mark(); await e.swap(i, name, true); say(`${c[2]} is now ${name}`); picked = -1; }; return m; })); }; wrap.append(q); }
  box.append(wrap, moods);
}

// ── 펼치고 접기 ──
async function regrow(f) { growTo = 0; await sleep(still ? 0 : 170); f(); growTo = 1; }
function open(l) {
  if (!e?.song) { say('Press play first'); return; } if (!G[l].parts.length) { say(`This song has no ${LABEL[l].toLowerCase()}`); return; } const was = sel; if (was) { row[was].more.hidden = true; if (e.soloed.length) e.solo(null); } sel = l; document.body.classList.add('open'); $('shift').hidden = false; $('stage').classList.add('edit');
  regrow(() => { if (!flat) { flat = true; const b = Math.floor(tickNow() / song.bar); win = nearest(l, Math.floor(b / span()) * span()); } else win = nearest(l, win); shown(); });
}
/** 이 겹이 울리는 가장 가까운 자리. */
function nearest(l, from) { const S = span(), has = (w) => { for (let b = w; b < w + S; b++) if (G[l].bars[b]?.length) return true; return false; }; from = clamp(from, 0, Math.max(0, song.bars - S)); for (let k = 0; k < song.bars; k += S) { if (from + k < song.bars && has(from + k)) return from + k; if (from - k >= 0 && has(from - k)) return from - k; } return from; }
function shown() { if (!sel) return; for (const l of LAYERS) row[l].more.hidden = l !== sel; picked = -1; if (G[sel]) G[sel].list = null; $('where').textContent = span() > 1 ? `Bars ${win + 1} to ${win + span()}` : `Bar ${win + 1}`; const a = win * song.bar, b = a + span() * song.bar, t = tickNow(); e.cycle(a, b); if (t < a || t >= b) e.go(a, false); panel(); rows(); }
function close() { if (!sel) return; row[sel].more.hidden = true; sel = null; if (e.soloed.length) e.solo(null); document.body.classList.remove('open'); $('shift').hidden = true; $('stage').classList.remove('edit'); regrow(() => { flat = false; if (looping) e.cycle(...looping); else e.cycle(0, 0); }); rows(); }
$('prev').innerHTML = ICON.left; $('nextbars').innerHTML = ICON.right; $('done').onclick = close; const step = (d) => { win = clamp(win + d * span(), 0, song.bars - span()); shown(); }; $('prev').onclick = () => step(-1); $('nextbars').onclick = () => step(1);

// ── 새로 짓기 ──
async function work(list, f, text) {
  if (busy || !e?.song) { if (!e?.song) say('Press play first'); return false; } busy = list; for (const l of list) { spin[l].on = !still; spin[l].hold = false; row[l].el.classList.add('busy'); }
  try { const ok = await f(); if (ok === false) say('Nothing new to try there'); else if (text) say(text); return true; } catch (x) { console.error(x); say("That didn't work. Try again"); return false; }
  finally { for (const l of list) { const s = spin[l]; s.on = false; s.land = Math.ceil(s.off / TAU + 0.25); if (still) s.off = s.land = 0; row[l].el.classList.remove('busy'); } busy = null; facts(); }
}
function roll(l) { if (l === 'chords') return work(['chords', 'bass'], rechord, TELL.chords); return work(SEED[l] === 'rhythm' ? ['beat', 'bass'] : [l], () => e.roll(SEED[l]), TELL[l]); }
/** 조와 가락은 두고 그 밑의 코드 여섯 할을 갈아 끼운다. */
async function rechord() {
  if (!song.chords.length) return false; await sleep(500); e.mark(); const names = [...new Set(song.chords.map((c) => c[2]))], dice = names.map((n) => [Math.random(), n]).sort((a, b) => a[0] - b[0]).map((x) => x[1]).slice(0, Math.max(1, Math.ceil(names.length * 0.6))); let n = 0;
  for (const name of dice) { const k = e.song.chords.findIndex((c) => c[2] === name); if (k < 0) continue; const o = (await e.offers(k)).filter((x) => x[1] !== name); if (o.length) { await e.swap(k, o[Math.floor(Math.random() * o.length)][1], true); n++; } } return n > 0;
}
$('sounds').onclick = () => work(LAYERS, () => e.roll('sound'), 'Same notes, new sounds'); $('form').onclick = () => { if (sel) close(); return work(LAYERS, () => e.roll('form', 'direct'), 'Same tune, new arrangement'); };
async function fresh(g = genre) {
  if (busy) return; if (!e?.song) return begin(true); if (sel) close(); setLoop(false); $('new').disabled = true; $('new').textContent = e.stocked && g === genre ? 'New song' : 'Writing…';
  const was = genre; await work(LAYERS, async () => { const s = await e.next(g, firstDrop); if (!s) return; genre = e.genre ?? g; if (!e.playing) { go(firstDrop(s)); await play(); } }, null); $('new').disabled = false; $('new').textContent = 'New song'; if (genre !== was) facts(); stock();
}
const stock = () => e.stock(genre).catch(() => {});
$('new').onclick = () => fresh();

// ── 재생 ──
async function play() { await e.play(); icon(); }
function icon() { const on = !!e?.playing; $('play').innerHTML = on ? ICON.pause : ICON.play; $('play').setAttribute('aria-label', on ? 'Pause' : 'Play'); }
async function begin() { if (starting) return starting; return (starting = (async () => { e.ctx.resume().catch(() => {}); while (!e.song) await sleep(20); e.go(cold); e.now.tick = cold; await play(); rows(); facts(); stock(); say(phone() ? 'Spin a ring to rewrite it. Tap it to edit' : 'Spin a ring to rewrite it. Click it to edit the notes', 6000); })()); }
$('play').onclick = () => { if (!song) return; if (!e.song || !starting) return begin(); if (e.playing) { e.pause(); icon(); } else play(); };

// ── 놀이 ──
// 고리 넷이 레인이다. 맞히면 그 겹이 또렷이 울리고, 놓치면 다음에 맞힐 때까지 먹먹해진다.
const REWARD = ['melody', 'chords', 'beat'], EVERY = 24; let given = 0, dull = {}, tickWas = 0;
const msPer = () => 60000 / song.tempo / (song.bar / 4);
function muffle(l, on) { if (!!dull[l] === on || !G[l]) return; dull[l] = on; for (const i of G[l].all) { if (e.muted(i)) continue; e.nudge(i, 'lp', on ? 420 : null); e.nudge(i, 'vol', on ? -9 : null); } }
function burst(k, perfect) {
  const r = (edge[k] + edge[k + 1]) / 2, c = perfect ? mix(col[LANES[k]], HIT, 0.5) : col[LANES[k]]; for (let i = 0; i < (perfect ? 11 : 6); i++) { const z = Math.random() * TAU, v = 1.2 + Math.random() * 2.4; chips.push({ x: r, z: 0, y: 0.3, vx: Math.cos(z) * v, vz: Math.sin(z) * v, vy: 3 + Math.random() * 4.5, c, s: 0.05 + Math.random() * 0.07, t: 0 }); } while (chips.length > 130) chips.shift();
}
function lanesDraw(t, per, dt) {
  const { fine } = disc, ms = msPer(), text = col.text, cell = cellOf() * per;
  if (t < tickWas - song.bar * 4 && !over) return finish(); tickWas = t;
  if (e.playing && !over) for (const x of run.pass(t, ms, (k) => spin[LANES[k]].on)) { if (x.miss) { muffle(LANES[x.n.k], true); if (x.broke > 7) judge('Miss', 'bad'); tally(); } else { muffle(LANES[x.n.k], false); burst(x.n.k, true); tally(); } }
  $('prog').style.transform = `scaleX(${t / (song.bars * song.bar)})`;
  for (let k = 0; k < 4; k++) { // 바늘 위의 과녁
    press[k] *= Math.exp(-dt * 11); const a = 0.5 * cell, r0 = edge[k] + 0.08, r1 = edge[k + 1] - 0.08, q = mix(col[LANES[k]], HIT, press[k] * 0.8), h = 0.05 + 0.05 * (1 - press[k]); fine.add(base - a, base - a + 0.02, r0, r1, 0, h, mix(text, q, 0.4)); fine.add(base + a - 0.02, base + a, r0, r1, 0, h, mix(text, q, 0.4)); if (press[k] > 0.04) fine.add(base - a, base + a, r0, r1, 0, 0.03 + press[k] * 0.05, q); }
  for (const n of run.notes) {
    const d = n.at - t; if (d > (0.52 * TAU) / per) break; if (d < (-0.12 * TAU) / per || n.done === 'hit') continue; const r0 = edge[n.k] + 0.1, r1 = edge[n.k + 1] - 0.1, a = base + d * per, near = clamp(1 - (d * per) / 2.6, 0, 1), miss = n.done === 'miss', c = miss ? mix(col[LANES[n.k]], col.disc, 0.75) : col[LANES[n.k]], h = miss ? 0.05 : 0.14 + 0.16 * near, w = cell * 0.36;
    fine.add(a - w, a + w, r0, r1, 0, h, c); if (!miss) fine.add(a - w * 0.34, a + w * 0.34, r0 + 0.12, r1 - 0.12, h, h + 0.05, HIT);
  }
  for (let i = chips.length - 1; i >= 0; i--) { const p = chips[i]; p.t += dt; p.vy -= dt * 15; p.x += p.vx * dt; p.z += p.vz * dt; p.y += p.vy * dt; if (p.y < 0 || p.t > 1.2) { chips.splice(i, 1); continue; } const r = Math.hypot(p.x, p.z), a = base + Math.atan2(-p.z, p.x); disc.coarse.add(a - p.s / r, a + p.s / r, r - p.s, r + p.s, p.y, p.y + p.s * 1.6, p.c, 0.3); }
}
let fadeJ = 0; function judge(text, how) { const j = $('judge'); j.textContent = text; j.className = `up ${how}`; clearTimeout(fadeJ); fadeJ = setTimeout(() => (j.className = how), 380); }
function tally() { $('score').textContent = run.score.toLocaleString('en'); $('combo').textContent = run.combo > 2 ? run.combo : ''; const next = Math.floor(run.combo / EVERY); if (next > given && !busy) { given = next; const l = REWARD[(next - 1) % 3]; if (G[l].parts.length) { judge(`${run.combo} in a row`, 'good'); roll(l); } } if (run.combo === 0) given = 0; }
function tap(k) {
  if (!run || over) return; press[k] = 1; const pad = $('pads').children[k]; pad.classList.add('down'); setTimeout(() => pad.classList.remove('down'), 90); if (!e.playing) return; const got = run.tap(k, tickNow(), msPer()); if (!got) return; muffle(LANES[k], false); burst(k, got.perfect); lit[k] = 1; judge(got.perfect ? 'Perfect' : 'Good', got.perfect ? 'good' : 'ok'); tally();
}
function rechart(near) { const t = tickNow(); run.load(chart(song, G, level, 0), t, near); }
async function start(from) {
  if (!song || busy) return; if (!e.song || !starting) await begin(); if (sel) close(); setLoop(false); if (e.soloed.length) e.solo(null); over = false; $('over').hidden = true; const bar = from ?? firstDrop(song); run = new Run(level); given = 0; dull = {}; chips.length = 0; go(bar); tickWas = bar * song.bar; seen.tick = e.now.tick = tickWas; seen.at = performance.now(); run.load(chart(song, G, level, 0), bar * song.bar, song.bar * 0.99);
  document.body.classList.add('game'); $('pads').hidden = $('hud').hidden = false; $('say').classList.remove('up'); tally(); for (const [k, l] of LANES.entries()) $('pads').children[k].classList.toggle('none', !G[l].parts.length); if (!e.playing) await play(); judge('Ready', 'ok');
}
function leave() { if (!run) return; for (const l of LANES) muffle(l, false); run = null; over = false; document.body.classList.remove('game'); $('pads').hidden = $('hud').hidden = $('over').hidden = true; $('judge').className = ''; facts(); requestAnimationFrame(map); }
function finish() { over = true; for (const l of LANES) muffle(l, false); $('done-title').textContent = song.title; $('done-rate').textContent = `${Math.round(run.rate * 100)}%`; $('done-more').textContent = `${run.score.toLocaleString('en')} points, ${run.best} in a row at best`; $('over').hidden = false; $('again').focus(); }
$('along').onclick = () => start(); $('quit').onclick = leave; $('again').onclick = () => start(); $('edit').onclick = () => { leave(); open('melody'); };
$('another').onclick = async () => { $('another').disabled = true; $('another').textContent = 'Writing…'; await fresh(); $('another').disabled = false; $('another').textContent = 'Next song'; start(); };
LANES.forEach((l, k) => { const b = document.createElement('button'); b.style.setProperty('--c', `var(--${l})`); b.innerHTML = `<b>${PADS[k].toUpperCase()}</b><span>${LABEL[l]}</span>`; b.onpointerdown = (ev) => { ev.preventDefault(); tap(k); }; $('pads').append(b); });
for (const l of Object.keys(LEVELS)) { const b = document.createElement('button'); b.textContent = l; b.setAttribute('aria-pressed', l === level); b.onclick = () => { level = l; for (const z of $('levels').children) z.setAttribute('aria-pressed', z === b); if (run && !over) { run.level = l; rechart(song.bar / 4); } b.blur(); }; $('levels').append(b); }

// ── 손 ──
{
  const c = $('stage'); let g = null, preview = null;
  const at = (ev) => { const s = disc.spot(ev.clientX, ev.clientY); if (!s) return null; const li = LAYERS.findIndex((_, i) => s.r >= edge[i] && s.r < edge[i + 1]); return { ...s, li, l: LAYERS[li] }; };
  const cellAt = (s) => { const li = LAYERS.indexOf(sel), n = lanes(sel).n, k = Math.floor(((s.r - edge[li] - 0.05) / (edge[li + 1] - edge[li] - 0.1)) * n), a = (((Math.PI - s.a) % TAU) + TAU) % TAU; return { k: clamp(k, 0, n - 1), step: Math.floor((a / TAU) * span() * 16) }; };
  c.onpointerdown = (ev) => {
    const s = at(ev); if (!s || !song) return; if (run) { if (s.li >= 0 && s.li < 4) tap(s.li); return; } if (s.li < 0) { if (sel && s.r > RIM + 0.4) close(); return; } c.setPointerCapture(ev.pointerId);
    if (sel && flat && s.l === sel) { g = pen(cellAt(s)); return; }
    g = { spin: s.l, a: s.a, x: ev.clientX, y: ev.clientY, sum: 0, moved: false };
  };
  c.onpointermove = (ev) => {
    const s = at(ev); if (!g) { hot = run ? -1 : (s?.li ?? -1); return; } if (g.pen) { if (s) g.pen(cellAt(s)); return; } if (!s || sel) return;
    if (!g.moved && Math.hypot(ev.clientX - g.x, ev.clientY - g.y) < 9) return; g.moved = true; c.classList.add('spin'); let d = s.a - g.a; if (d > Math.PI) d -= TAU; if (d < -Math.PI) d += TAU; g.a = s.a; g.sum += d; if (!busy) for (const l of mates(g.spin)) { spin[l].hold = true; spin[l].off += d; }
  };
  c.onpointerup = c.onpointercancel = (ev) => {
    const z = g; g = null; c.classList.remove('spin'); if (!z) return; if (z.pen) return z.end(ev.type === 'pointercancel'); for (const l of LAYERS) spin[l].hold = false; if (ev.type === 'pointercancel') return;
    if (!z.moved) return open(z.spin); if (Math.abs(z.sum) > 0.3) { if (!G[z.spin].parts.length) say(`This song has no ${LABEL[z.spin].toLowerCase()}`); else roll(z.spin); }
  };
  c.onpointerleave = () => { if (!g) hot = -1; };
  const mates = (l) => (SEED[l] === 'rhythm' ? ['beat', 'bass'] : [l]);
  /** 빈 칸에서 시작하면 그리고(끌면 길어진다), 음에서 시작하면 지운다. 똑같이 치는 마디는 함께 고친다. */
  function pen(from) {
    const l = sel, G0 = G[l], drum = l === 'beat' || l === 'air', part = drum ? G0.parts[from.k] : lead(l), cell = cellOf(), bar = win + Math.floor(from.step / 16), k = from.step % 16, pitch = drum ? (song.parts[part]?.notes[0]?.[2] ?? 60) : lanes(l).pitch(from.k), P = song.parts[part]; if (!P) return null;
    const sig = (b) => P.notes.filter((n) => Math.floor(n[0] / song.bar) === b).map((n) => `${n[0] % song.bar},${n[2]},${n[1]}`).join('|'), me = sig(bar), twins = me ? Array.from({ length: song.bars }, (_, b) => b).filter((b) => sig(b) === me) : [bar], t = (b) => (b * 16 + k) * cell;
    const hit = P.notes.filter((n) => Math.floor(n[0] / song.bar) === bar && (drum ? Math.floor(n[0] / cell) === bar * 16 + k : n[2] === pitch && n[0] < t(bar) + cell && n[0] + Math.max(n[1], cell * 0.5) > t(bar))); let long = 1; const more = () => (twins.length > 1 ? ` in ${twins.length} matching bars` : ''); e.mark();
    if (hit.length) { for (const b of twins) for (const n of hit) e.note(part, n[0] + (b - bar) * song.bar, 0, n[2], 0); touch(); say(`Removed${more()}`, 1400); return { pen() {}, end() {} }; }
    e.press(part, pitch, 0.8); preview = [part, pitch]; const v = 0.82; for (const b of twins) e.note(part, t(b), cell, pitch, v); touch();
    return { pen(to) { if (drum) return; const n = clamp(to.step - from.step + 1, 1, 16 - k); if (n === long) return; long = n; for (const b of twins) e.note(part, t(b), cell * n, pitch, v); touch(); }, end() { if (preview) { e.release(...preview); preview = null; } say(`Added${more()}`, 1400); } };
  }
  function touch() { const keep = { main: G[sel].main, mainAt: G[sel].mainAt, list: G[sel].list }; read(); Object.assign(G[sel], keep); facts(); }
}
addEventListener('keydown', (ev) => {
  if (!$('styles').hidden) { if (ev.key === 'Escape') $('styles').hidden = true; return; } if (ev.metaKey || ev.ctrlKey) { if (ev.key === 'z') { ev.preventDefault(); undo(); } return; } if (ev.altKey) return;
  if (run) { const k = PADS.indexOf(ev.key.toLowerCase()); if (k >= 0) { if (!ev.repeat) tap(k); return; } if (ev.key === 'Escape') return leave(); if (ev.code === 'Space' && !over) { ev.preventDefault(); $('play').click(); } return; }
  const n = '12345'.indexOf(ev.key), typing = /INPUT/.test(ev.target.tagName); if (ev.code === 'Space') { ev.preventDefault(); $('play').click(); } else if (typing) return; else if (ev.key === 'Escape') close(); else if (n >= 0) sel === LAYERS[n] ? close() : open(LAYERS[n]); else if (ev.key === 'n') fresh(); else if (ev.key === 'p') start(); else if (ev.key === 'l' && !sel) setLoop(!looping); else if (ev.key === 'm' && sel) mute(sel); else if (ev.key === 'r' && sel) roll(sel); else if (sel && ev.key === 'ArrowLeft') step(-1); else if (sel && ev.key === 'ArrowRight') step(1);
});
addEventListener('resize', () => { map(); if (sel) { win = clamp(Math.floor(win / span()) * span(), 0, song.bars - span()); shown(); } });

// ── 되돌리기, 보내기, 데려가기 ──
async function undo() { if (busy || !e?.takes) return; await work([], () => e.back(), 'Undone'); genre = e.genre ?? genre; facts(); }
const give = (name, blob) => { const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = name; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 60000); }, clean = () => song.title.replace(/[^\p{L}\p{N} '-]/gu, '');
const tool = (id, icon, text, f) => { const b = document.createElement('button'); b.className = 'tool'; b.id = id; b.innerHTML = `${icon}<span>${text}</span>`; b.setAttribute('aria-label', text); b.onclick = f; $('top').append(b); return b; };
tool('undo', ICON.undo, 'Undo', undo).disabled = true;
tool('share', ICON.link, 'Copy link', async () => { if (!e?.song) return say('Press play first'); const u = `${location.origin}${location.pathname}#${await e.share()}`; try { await navigator.clipboard.writeText(u); say('Link copied. It opens this exact song'); } catch { location.hash = u.split('#')[1]; say('The link is in the address bar'); } });
tool('wav', ICON.save, 'WAV', async () => { if (!e?.song) return say('Press play first'); $('wav').disabled = true; say('Rendering the whole song…', 60000); try { give(`${clean()}.wav`, new Blob([await e.wav()], { type: 'audio/wav' })); say('WAV saved'); } catch (x) { console.error(x); say("Couldn't render the song. Try again"); } finally { $('wav').disabled = false; } });
tool('midi', ICON.save, 'MIDI', async () => { if (!e?.song) return say('Press play first'); give(`${clean()}.mid`, new Blob([await e.midi()], { type: 'audio/midi' })); say('MIDI saved'); });
$('style').onclick = () => { const s = $('styles'); s.hidden = false; s.replaceChildren(...GENRES.map((g) => { const b = document.createElement('button'); b.textContent = nice(g); b.style.setProperty('--c', 'var(--beat)'); if (g === genre) b.className = 'now'; b.onclick = () => { s.hidden = true; pick(g); }; return b; })); s.querySelector('.now')?.focus(); };
async function pick(g) { if (g === genre && e?.song) return fresh(); if (!e?.song) { if (!song) return; genre = g; await e.open(await (await fetch(`../songs/${g}.jd`)).text(), false); return; } return fresh(g); }

// ── 시작 ──
icon(); facts(); requestAnimationFrame(frame);
try {
  e = await Engine.start(); e.record(false); let first = true;
  e.on('song', () => { for (const k of Object.keys(dialed)) if (!e.moves.length) delete dialed[k]; genre = e.genre ?? genre; read(); if (sel) { win = nearest(sel, win); shown(); } else if (looping) setLoop(false); rows(); facts(); if (run && !over) { dull = {}; rechart(song.bar / 8); } }).on('chords', () => { read(); if (sel) shown(); facts(); }).on('takes', facts);
  const start = /^#[sf]\./.test(location.hash) ? e.receive(location.hash) : e.open(await (await fetch(`../songs/${genre}.jd`)).text(), false); start.catch((x) => { console.error(x); say("Couldn't open that link", 5000); e.open('', false).catch(() => {}); });
  while (!(song = e.song ?? e.waiting)) await sleep(30); if (first) { first = false; read(); cold = firstDrop(song) * song.bar; rows(); facts(); }
} catch (x) { console.error(x); say(String(x.message || x), 60000); }
window.studio = { get e() { return e; }, get song() { return song; }, get sel() { return sel; }, get run() { return run; }, tap, tickNow, start, disc, open, close, roll, fresh, spin };
