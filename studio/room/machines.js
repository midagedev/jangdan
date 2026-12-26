// 책상 위의 기계들. 기계마다 판(그림)과 손잡이의 자리를 적으면, 찍는 일과 만지는 일은 여기서 함께 한다.
import * as T from '../lib/three.module.js';
import { cel } from './ink.js';
import { Kit, Stamp, at, block, slab, rod, ball, spin, tube, flat, hexed } from './kit.js';
import { sheet, picture, line, ring as circle, text, wash, rnd, box as frame, LABEL } from './hand.js';
import { TOP, SHELF, C } from './room.js';
import { SPEC, GROUPS } from './mind.js';

const PX = 150, X4 = T.Matrix4, V = T.Vector3, tmp = new X4(), tm2 = new X4(), tm3 = new X4(), lie = at(0, 0, 0, Math.PI / 2);
export const LIT = '#ff9b4c', OFF = '#9a4a28', INKY = '#1a1d1c';
const mul = (...m) => m.reduce((a, b) => new X4().multiplyMatrices(a, b));

function knobShape() {
  const k = new Kit(), s = new T.Shape(), n = 14;
  for (let i = 0; i < n * 4; i++) { const a = i / (n * 4) * Math.PI * 2, r = [0.86, 0.86, 0.775, 0.775][i % 4]; i ? s.lineTo(Math.cos(a) * r, Math.sin(a) * r) : s.moveTo(r, 0); } s.closePath();
  k.add(spin([[1, 0], [1, 0.12], [0.9, 0.26], [0, 0.26]], 28), at(), { color: '#2b2e2d', size: 1, id: 0.1 });
  k.add(new T.ExtrudeGeometry(s, { depth: 0.62, bevelEnabled: true, bevelSize: 0.05, bevelThickness: 0.07, bevelSegments: 1, bevelOffset: -0.05 }), at(0, 0.24, 0, -Math.PI / 2), { color: '#343837', size: 0.42, id: 0.1 });
  k.add(spin([[0.58, 0], [0.58, 0.05], [0.5, 0.09], [0, 0.09]], 24), at(0, 0.92, 0), { color: '#8f8b7c', size: 0.5, id: 0.45 });
  k.add(block(0.15, 0.05, 0.62, 0), at(0, 1.02, -0.36), { color: '#f1e6c4', size: 0, id: 0.45 }); k.add(block(0.16, 0.5, 0.05, 0), at(0, 0.62, -0.85), { color: '#f1e6c4', size: 0, id: 0.1 });
  return k.shape();
}
const one = (g, o) => { const k = new Kit(); k.add(g, null, { color: '#ffffff', id: 0.2, ...o }); return k.shape(); };

export class Machines {
  constructor(scene, maps, mind) {
    this.scene = scene; this.maps = maps; this.mind = mind; this.list = []; this.controls = []; this.byKey = {}; this.kit = new Kit(maps); this.screens = []; this.turnOf = 0;
    this.s = {
      knob: new Stamp(scene, knobShape(), 110), mine: new Stamp(scene, one(new T.RingGeometry(1.1, 1.26, 30), { size: 0 }), 110, { casts: false }), arc: new Stamp(scene, one(new T.RingGeometry(1.42, 1.5, 10, 1, 0.25, 0.75), { size: 0 }), 220, { casts: false, material: cel({ side: T.DoubleSide }) }),
      btn: new Stamp(scene, one(block(1, 1, 1, 0.12), { size: 0.5 }), 420), pad: new Stamp(scene, one(block(1, 1, 1, 0.1), { size: 0.8 }), 24), cap: new Stamp(scene, (() => { const k = new Kit(); k.add(block(0.44, 0.3, 0.34, 0.06), at(0, 0, 0.17), { color: '#d9ceb0', size: 0.55, id: 0.2 }); k.add(block(0.46, 0.05, 0.36, 0), at(0, 0, 0.17), { color: '#7a3a22', size: 0, id: 0.2 }); return k.shape(); })(), 40),
      led: new Stamp(scene, one(block(1, 1, 1, 0), { size: 0.12 }), 200, { casts: false }), cone: new Stamp(scene, (() => { const k = new Kit(); k.add(spin([[1, 0.0], [0.93, 0.06], [0.84, 0.0], [0.36, -0.34], [0.34, -0.3], [0.2, -0.17], [0, -0.13]], 30), at(0, 0, 0, Math.PI / 2), { color: '#3a3e3d', size: 1.2 }); return k.shape(); })(), 6, { casts: false }),
      white: new Stamp(scene, one(block(0.385, 0.34, 2.0, 0.035), { color: '#ffffff', size: 0.5 }), 40), black: new Stamp(scene, one(block(0.23, 0.3, 1.2, 0.05), { size: 0.45 }), 30),
    };
    this.#build(); this.kit.bake(scene === null ? undefined : this.#group(scene));
    for (const m of this.list) this.#finish(m);
  }
  #group(s) { const g = new T.Group(); s.add(g); return g; }
  #m(key, name, place, w, front, back, { d = 0, print = '#dccb9f', color = '#4b4842', body = '#3b3b38', cheek = C.woodRed, view = {}, thick = 0.3, base = 0 } = {}) {
    const H = Math.hypot(back[0] - front[0], back[1] - front[1]), panel = at(0, front[1], front[0], Math.atan2(back[0] - front[0], back[1] - front[1]));
    const [canvas, g] = sheet(Math.round(w * PX), Math.round(H * PX));
    const m = { key, name, place, w, H, panel, world: mul(place, panel), canvas, g, color, print, front, back, planes: [mul(place, panel)], controls: [], view, px: (x) => (x + w / 2) * PX, py: (y) => (H - y) * PX, h: Math.max(front[1], back[1]) };
    g.fillStyle = color; g.fillRect(0, 0, canvas.width, canvas.height); wash(g, 0, 0, canvas.width, canvas.height, ['#ffffff', '#000000', '#c9a878'], 60, 260, 0.045, 0.6);
    const zb = Math.min(back[0], d || back[0]) - 0.05, prof = [[front[0], base], [front[0], front[1]], [back[0], back[1]], [zb, back[1]], [zb, base]];
    const put = (geo, mm, o) => this.kit.add(geo, mul(place, mm), o); m.put = put; m.thick = thick;
    put(slab(prof.map(([z, y]) => [z + (z > 0 ? -0.05 : 0.0), y - (y > base ? 0.03 : 0)]), w, 0), at(), { color: body, size: 1.6 });
    if (cheek) for (const s of [-1, 1]) put(slab([[front[0] + 0.12, base], [front[0] + 0.12, front[1] + 0.14], [back[0] + 0.02, back[1] + 0.2], [zb - 0.06, back[1] + 0.2], [zb - 0.06, base]], thick, 0.05), at(s * (w / 2 + thick / 2)), { color: cheek, map: 'wood', size: 1.5, uv: 0.2 });
    this.list.push(m); this.byKey[key] = m; return m;
  }
  // ── 판에 그리기 ──
  #label(m, s, x, y, size = 0.2, color = m.print, o) { text(m.g, s, m.px(x), m.py(y), size * PX, color, o); }
  #zone(m, x0, y0, x1, y1, title) { const [a, b, c, d] = [m.px(x0), m.py(y1), m.px(x1), m.py(y0)]; frame(m.g, a, b, c - a, d - b, 3, 'rgba(18,20,19,.75)', 1.6); if (title) { m.g.fillStyle = m.color; const w = title.length * 0.11 * PX + 14; m.g.fillRect(a + 16, b - 10, w, 20); text(m.g, title, a + 16 + w / 2, b, 0.17 * PX, '#cbb98c'); } }
  #screws(m) { for (const sx of [-1, 1]) for (const y of [0.18, m.H - 0.18]) { const x = m.px(sx * (m.w / 2 - 0.18)), Y = m.py(y); m.g.fillStyle = '#807a69'; m.g.beginPath(); m.g.arc(x, Y, 9, 0, 7); m.g.fill(); circle(m.g, x, Y, 9, 2.4); const a = rnd() * 3; line(m.g, x - Math.cos(a) * 6, Y - Math.sin(a) * 6, x + Math.cos(a) * 6, Y + Math.sin(a) * 6, 2.6); } }
  // ── 손잡이들 ──
  #c(m, c) { c.m = m; c.plane ??= 0; c.id = `${m.key}-${m.controls.length}`; m.controls.push(c); this.controls.push(c); return c; }
  knob(m, x, y, r, o) {
    const g = m.g, X = m.px(x), Y = m.py(y), R = r * PX; g.fillStyle = 'rgba(12,14,13,.33)'; g.beginPath(); g.arc(X, Y, R * 1.16, 0, 7); g.fill();
    for (let i = 0; i <= 10; i++) { const a = (-225 + i * 27) * Math.PI / 180, p = i % 5 ? 1.42 : 1.52; line(g, X + Math.cos(a) * R * 1.28, Y + Math.sin(a) * R * 1.28, X + Math.cos(a) * R * p, Y + Math.sin(a) * R * p, 2.6, m.print, 0.6); }
    const label = o.label ?? SPEC[o.key].short ?? SPEC[o.key].name; this.#label(m, label, x, y - r * 1.5 - 0.1, Math.max(0.15, Math.min(0.2, r * 0.6)));
    const base = mul(m.world, at(x, y, 0.01), lie), c = this.#c(m, { kind: 'knob', x, y, hw: r * 1.15, hh: r * 1.15, r, base, shown: -9, ...o }); c.i = this.s.knob.add(tmp.copy(base)); c.ring = this.s.mine.add(tmp.makeScale(0, 0, 0), LIT, 1); c.arcs = [0, 1].map(() => this.s.arc.add(tmp.makeScale(0, 0, 0), '#f0dfae', 1)); c.whirl = 0; return c;
  }
  /** 파트의 손잡이. 기계가 지금 보여 주는 파트를 따른다. */
  part(m, key, x, y, r, group, o = {}) {
    const M = this.mind, q = () => M.focus[group]; return this.knob(m, x, y, r, { key, name: () => `${q()?.name ?? 'Empty'} ${SPEC[key].name}`, t: () => M.value(q(), key), text: () => M.dead(q(), key) ? 'Not in this sound' : SPEC[key].text(SPEC[key].to(M.value(q(), key))), turn: (t) => M.turn(q(), key, t), free: () => M.free(q(), key), held: () => M.held(q(), key), dead: () => M.dead(q(), key), idle: () => (q()?.busy ?? 0) < 0.002, ...o });
  }
  /** 다른 파일이 만든 손잡이를 이 기계에 단다. */
  add(m, c) { return this.#c(m, c); }
  btn(m, x, y, w, h, o) { const base = mul(m.planes[o.plane ?? 0], at(x, y, 0.07)), c = this.#c(m, { kind: 'button', x, y, hw: w / 2, hh: h / 2, base, w, h, color: OFF, lit: LIT, down: 0, ...o }); c.i = this.s[o.stamp ?? 'btn'].add(mul(base, at(0, 0, 0, 0, 0, 0, w, h, o.deep ?? 0.16)), c.color); m.g.fillStyle = 'rgba(12,14,13,.5)'; if (!o.plane) m.g.fillRect(m.px(x - w / 2) - 5, m.py(y + h / 2) - 5, w * PX + 10, h * PX + 10); if (o.tag) this.#label(m, o.tag, x, y - h / 2 - 0.13, o.tagSize ?? 0.16); return c; }
  fader(m, x, y0, len, o) {
    const g = m.g, X = m.px(x); g.fillStyle = '#121413'; g.fillRect(X - 6, m.py(y0 + len) - 8, 12, len * PX + 16); for (let i = 0; i <= 8; i++) { const Y = m.py(y0 + len * i / 8), w = i === 6 ? 32 : i % 2 ? 14 : 22; line(g, X - w, Y, X - 11, Y, 2.2, '#cbb98c', 0.5); line(g, X + 11, Y, X + w, Y, 2.2, '#cbb98c', 0.5); }
    const c = this.#c(m, { kind: 'fader', x, y: y0 + len / 2, hw: 0.3, hh: len / 2 + 0.18, y0, len, shown: -9, ...o }); c.i = this.s.cap.add(tmp.copy(m.world), o.cap ?? '#ffffff'); return c;
  }
  leds(m, x, y, n, w, h, gap) { const a = []; m.g.fillStyle = '#121413'; m.g.fillRect(m.px(x - w / 2) - 7, m.py(y + n * (h + gap)) - 4, w * PX + 14, n * (h + gap) * PX + 8); for (let i = 0; i < n; i++) a.push(this.s.led.add(mul(m.world, at(x, y + (i + 0.5) * (h + gap), 0.02, 0, 0, 0, w, h, 0.05)), '#2a322c')); return a; }
  /** 작은 녹색 화면. 차례로 돌아가며 다시 그린다. */
  screen(m, x, y, w, h, draw, o = {}) {
    const k = o.res ?? 110, [c, g] = sheet(Math.round(w * k), Math.round(h * k)), t = picture(c, { live: true }); t.generateMipmaps = false; t.minFilter = T.LinearFilter;
    m.put(block(w + 0.24, h + 0.24, 0.16, 0.05), mul(m.panel, at(x, y, 0.03)), { color: o.rim ?? '#23262a', size: 0.7 });
    const kit = new Kit(); kit.add(flat(w, h), mul(m.world, at(x, y, 0.125)), { color: '#ffffff', uv: 'own', size: 0.4 }); const mesh = kit.bake(new T.Group(), { casts: false, material: cel({ map: t, glow: o.glow ?? 0.86 }) }); this.scene.add(mesh);
    const s = { m, c, g, t, w: c.width, h: c.height, draw, x, y, sw: w, sh: h, mesh }; this.screens.push(s); return s;
  }
  #select(m, group, n, x, y, pitch, w = 0.32, h = 0.17) { for (let i = 0; i < n; i++) this.btn(m, x + i * pitch, y, w, h, { name: () => this.mind.groups[group][i]?.name ?? 'Empty', text: () => this.mind.pinned[group] === this.mind.groups[group][i] && this.mind.groups[group][i] ? 'Selected' : '', glow: () => { const q = this.mind.groups[group][i]; return !q ? -1 : q === this.mind.focus[group] ? 1 : q.hit * 0.55; }, tap: () => { const q = this.mind.groups[group][i]; if (q) this.mind.pick(group, q); }, empty: () => !this.mind.groups[group][i] }); }
  #keys(m, group, lo, whites, x0, y, z, len = 2) {
    m.planes.push(mul(m.place, at(0, y, z, -Math.PI / 2))); const list = [], order = [0, 2, 4, 5, 7, 9, 11];
    for (let i = 0; i < whites; i++) { const p = lo + 12 * (i / 7 | 0) + order[i % 7], x = x0 + i * 0.4; list.push({ p, x, black: false }); if ([0, 1, 3, 4, 5].includes(i % 7) && i < whites - 1) list.push({ p: p + 1, x: x + 0.2, black: true }); }
    m.keys = list.map((k) => { const s = k.black ? this.s.black : this.s.white, pivot = mul(m.place, at(k.x, y + (k.black ? 0.12 : 0), z - len / 2)), off = at(0, -0.17, k.black ? 0.62 : 1.0); const i = s.add(mul(pivot, off), k.black ? '#2c2f2e' : '#efe5c8'); return { ...k, s, i, pivot, off, down: 0, want: 0, shown: 0 }; });
    this.#c(m, { kind: 'keys', plane: m.planes.length - 1, x: x0 + (whites - 1) * 0.2, y: 0, hw: whites * 0.2, hh: len / 2, name: () => `${this.mind.focus[group]?.name ?? m.name} keyboard`, text: () => '', group, lo, find: (x, yy) => { let best = null; for (const k of m.keys) if (Math.abs(x - k.x) <= (k.black ? 0.13 : 0.2) && (!k.black || yy > len / 2 - 1.24)) if (!best || k.black) best = k; return best; } });
    m.group = group; m.span = [lo, lo + Math.ceil(whites / 7) * 12];
  }

  #build() {
    const M = this.mind, wing = at(-17.5, 0, 3.5, 0, 0.72);
    // ── 믹서 ──
    const x = this.#m('mixer', 'Mixer', at(0, TOP, 1.75), 8.6, [2.55, 0.55], [-2.3, 1.75], { color: '#4a4942', body: '#393a37', view: { dist: 1.0 } }); this.#screws(x);
    this.meters = GROUPS.map(([g, name], i) => {
      const X = -3.85 + i * 0.72; if (i) line(x.g, x.px(X - 0.36), x.py(0.25), x.px(X - 0.36), x.py(4.85), 1.8, 'rgba(18,20,19,.55)');
      this.#label(x, name, X, 0.32, 0.21); const L = this.leds(x, X, 3.72, 8, 0.34, 0.1, 0.035);
      this.btn(x, X, 3.42, 0.46, 0.2, { name: () => `${name} solo`, text: () => M.gone.solo.has(g) ? 'On' : 'Off', glow: () => M.gone.solo.has(g) ? 1 : 0, tap: () => M.solo(g), color: '#5d6d52', lit: '#a5e08c' }); this.btn(x, X, 3.1, 0.46, 0.2, { name: () => `${name} mute`, text: () => M.gone.mute.has(g) ? 'Muted' : 'On', glow: () => M.gone.mute.has(g) ? 1 : 0, tap: () => M.mute(g), color: '#6d3a2c', lit: '#ff6d4a' });
      this.fader(x, X, 0.72, 1.95, { name: () => `${name} volume`, t: () => M.groupVol(g), text: () => SPEC.vol.text(SPEC.vol.to(M.groupVol(g))), turn: (t) => M.pushVol(g, t), free: () => M.freeVol(g), held: () => M.heldVol(g), dead: () => !M.groups[g].length }); return { g, L, v: 0 };
    });
    line(x.g, x.px(1.62), x.py(0.2), x.px(1.62), x.py(4.8), 3); const mix = (key, X, Y, r, label) => this.knob(x, X, Y, r, { key, label, name: () => `Master ${SPEC[key].name}`, t: () => M.mix[key] ?? SPEC[key].rest, text: () => SPEC[key].text(SPEC[key].to(M.mix[key] ?? SPEC[key].rest)), turn: (t) => M.turnMix(key, t), free: () => M.freeMix(key), held: () => !!M.song && M.e.held(-1, key) });
    this.filter = mix('lp', 3.02, 4.02, 0.6, 'FILTER'); this.filter.easy = true; mix('res', 2.3, 2.62, 0.26, 'Reso'); mix('hp', 3.72, 2.62, 0.26, 'Low Cut');
    this.fader(x, 1.98, 0.72, 1.35, { name: () => 'Master volume', t: () => M.mix.vol ?? 0.75, text: () => SPEC.vol.text(SPEC.vol.to(M.mix.vol ?? 0.75)), turn: (t) => M.turnMix('vol', t), free: () => M.freeMix('vol'), held: () => !!M.song && M.e.held(-1, 'vol'), cap: '#f0b27c' }); this.#label(x, 'Main', 1.98, 0.32, 0.19);
    this.reps = [4, 2, 1, 0.5].map((n, i) => this.btn(x, 2.58 + i * 0.46, 1.76, 0.36, 0.3, { tag: n === 0.5 ? '½' : String(n), name: () => `Beat repeat ${n === 0.5 ? 'half' : n} step${n > 1 ? 's' : ''}`, reach: true, text: () => 'While held', glow: () => M.mix.rep === n ? 1 : 0, press: () => { M.e.turn(-1, 'rep', n); this.repOn = n; }, lift: () => { if (this.repOn === n) { M.e.free(-1, 'rep'); this.repOn = 0; } } }));
    this.stopper = this.btn(x, 2.78, 0.83, 0.74, 0.44, { tag: 'Tape Stop', tagSize: 0.17, color: '#5a5148', lit: '#ffd08a', reach: true, name: () => 'Tape Stop', text: () => 'While held', glow: () => this.stopping ? 1 : 0, press: () => (this.stopping = 1), lift: () => (this.stopping = 0) });
    this.play = this.btn(x, 3.74, 0.86, 0.72, 0.5, { reach: true, tag: 'Play', tagSize: 0.17, deep: 0.24, name: () => M.e.playing ? 'Pause' : 'Play', text: () => '', glow: () => M.e.playing ? 0.75 + 0.25 * (1 - M.beat || 0) : 0, tap: () => M.e.playing ? M.e.pause() : M.e.play() });

    // ── 드럼 ──
    const d = this.#m('drum', 'Drums', at(-7.65, TOP, 1.9, 0, 0.1), 6.2, [2.3, 0.5], [-2.2, 1.7], { color: '#4d4a40', body: '#3a3935' }); this.#screws(d);
    this.steps = Array.from({ length: 16 }, (_, i) => this.btn(d, -2.75 + i * 0.3667, 0.52, 0.29, 0.36, { color: i % 4 ? '#6f3d28' : '#96502f', name: () => `${M.focus.drum?.name ?? ''} step ${i + 1}`, text: () => this.pattern?.[i] ? 'Hit' : 'Rest', glow: () => (this.pattern?.[i] ? 0.8 : 0) + (M.playing && M.step === i ? 0.4 : 0), tap: () => this.onStep?.(i) }));
    for (let i = 0; i < 4; i++) line(d.g, d.px(-2.9 + i * 1.4667), d.py(0.79), d.px(-1.64 + i * 1.4667), d.py(0.79), 3, '#cbb98c');
    ['lp', 'lpq', 'drive', 'plt', 'del', 'vol'].forEach((k, i) => this.part(d, k, -2.42 + (i % 3) * 0.95, i < 3 ? 2.62 : 1.56, 0.28, 'drum'));
    this.pads = Array.from({ length: 12 }, (_, i) => { const X = 0.52 + (i % 4) * 0.72, Y = 1.5 + (i / 4 | 0) * 0.86; const c = this.btn(d, X, Y, 0.62, 0.6, { stamp: 'pad', deep: 0.22, color: '#4a4c49', lit: '#ffb067', name: () => this.pad(i)?.name ?? 'Empty pad', text: () => '', glow: () => { const q = this.pad(i); return !q ? -1 : q.hit; }, chosen: () => this.pad(i) && this.pad(i) === M.focus.drum, press: () => { const q = this.pad(i); if (q) { M.focus.drum = q; M.pinned.drum = q; this.player?.notes(`pad${i}`, q, [60], 0.9); } }, lift: () => this.player?.up(`pad${i}`), empty: () => !this.pad(i) }); c.tagAt = [X, Y - 0.42]; return c; });
    this.screen(d, -1.47, 3.82, 2.66, 0.86, (g, w, h) => this.#drumScreen(g, w, h)); this.#label(d, 'JANGDAN', 1.62, 4.12, 0.34, '#e3cf9c');

    // ── 베이스 ──
    const b = this.#m('bass', 'Bass', at(7.5, TOP, 1.9, 0, -0.1), 6.0, [2.2, 0.5], [-2.0, 1.75], { color: '#5b3b30', body: '#40302a', cheek: '#8a5a3a' }); this.#screws(b);
    ['lp', 'lpq', 'cut', 'res', 'drive', 'crush'].forEach((k, i) => this.part(b, k, -2.4 + i * 0.96, 2.72, 0.32, 'bass')); ['hp', 'duck', 'cho', 'del', 'plt', 'vol'].forEach((k, i) => this.part(b, k, -2.4 + i * 0.96, 1.55, 0.32, 'bass')); line(b.g, b.px(-2.85), b.py(2.05), b.px(2.85), b.py(2.05), 2.4);
    this.bassKeys = Array.from({ length: 24 }, (_, i) => { const n = i % 12, black = [1, 3, 6, 8, 10].includes(n); return this.btn(b, -2.76 + i * 0.24, black ? 0.62 : 0.46, 0.19, black ? 0.24 : 0.36, { color: black ? '#2c2f2e' : '#d9cfb2', lit: '#ffa95e', name: () => `Bass ${['C', 'C♯', 'D', 'D♯', 'E', 'F', 'F♯', 'G', 'G♯', 'A', 'A♯', 'B'][n]}`, text: () => '', glow: () => this.bassOn?.[i] ?? 0, press: () => { const q = M.focus.bass; if (q) this.player?.notes(`bass${i}`, q, [i < 4 ? 48 + i : 24 + i], 0.85); }, lift: () => this.player?.up(`bass${i}`), quiet: true }); });
    this.screen(b, -1.35, 3.76, 2.7, 0.62, (g, w, h) => this.#wave(g, w, h, 'bass')); this.#select(b, 'bass', 5, 0.55, 3.76, 0.46);

    // ── 패드와 아르페지오: 선반 위의 작은 기계 ──
    const p = this.#m('pad', 'Pad', at(-9.05, SHELF, -2.6, 0, 0.1), 3.8, [1.35, 0.35], [-0.35, 3.3], { d: -1.1, color: '#40535a', body: '#2f3d42', cheek: '#7d5038', thick: 0.24 });
    this.screen(p, 0, 2.9, 3.1, 0.56, (g, w, h) => this.#cloud(g, w, h)); this.#select(p, 'pad', 4, -0.75, 2.34, 0.5); ['lp', 'lpq', 'cut'].forEach((k, i) => this.part(p, k, -1.2 + i * 1.2, 1.62, 0.3, 'pad')); ['hp', 'plt', 'vol'].forEach((k, i) => this.part(p, k, -1.2 + i * 1.2, 0.64, 0.25, 'pad'));
    const a = this.#m('arp', 'Arp', at(9.05, SHELF, -2.6, 0, -0.1), 3.8, [1.35, 0.35], [-0.35, 3.3], { d: -1.1, print: '#2c2519', color: '#a39470', body: '#5a5342', cheek: '#7d5038', thick: 0.24 });
    this.slides = Array.from({ length: 16 }, (_, i) => { const X = -1.65 + i * 0.22; a.g.fillStyle = '#1b1d1b'; a.g.fillRect(a.px(X) - 3, a.py(3.05), 6, 1.0 * PX); return { X, t: 0, i: this.s.btn.add(mul(a.world, at(X, 2.1, 0.08, 0, 0, 0, 0.16, 0.13, 0.18)), '#d8cba6') }; });
    this.screen(a, -0.62, 1.62, 1.9, 0.4, (g, w, h) => this.#name(g, w, h, 'arp')); this.#select(a, 'arp', 3, 0.72, 1.62, 0.42, 0.3); ['lp', 'lpq', 'del', 'vol'].forEach((k, i) => this.part(a, k, -1.32 + i * 0.88, 0.78, 0.27, 'arp'));

    // ── 왼쪽 날개: 건반 두 층 ──
    const c = this.#m('chord', 'Keys', mul(wing, at(0, 7.35, 0)), 9.0, [0.55, 1.05], [-1.7, 3.15], { color: '#4b4841', body: '#3a3936', view: { keys: 2.7, deck: 3.3 } }), bed = (m, w, y, z0, z1) => { m.put(block(w, y, z1 - z0, 0.05), at(0, y / 2, (z0 + z1) / 2), { color: '#343532', size: 1.4 }); for (const s of [-1, 1]) m.put(block(0.3, y + 0.42, z1 - z0 + 0.1, 0.06), at(s * (w / 2 + 0.15), (y + 0.42) / 2, (z0 + z1) / 2 + 0.05), { color: C.woodRed, map: 'wood', size: 1.4, uv: 0.2 }); m.put(block(w, 0.36, 0.3, 0.05), at(0, y + 0.1, z1 - 0.12), { color: '#2d2f2d', size: 0.8 }); };
    bed(c, 9.0, 0.72, 0.4, 3.0); this.#keys(c, 'chord', 48, 21, -3.55, 1.02, 1.62); for (const s of [0, 1]) c.put(block(0.2, 0.36, 0.7, 0.08), at(-4.2 + s * 0.32, 0.9, 1.6), { color: '#26292a', size: 0.5 }); this.#screws(c);
    this.screen(c, -2.95, 1.92, 2.5, 1.3, (g, w, h) => this.#spectrum(g, w, h)); this.#select(c, 'chord', 8, -4.02, 0.72, 0.335, 0.27); this.part(c, 'lp', -0.72, 1.95, 0.46, 'chord'); this.part(c, 'lpq', 0.62, 1.95, 0.46, 'chord'); ['cut', 'res', 'drive', 'hp'].forEach((k, i) => this.part(c, k, -1.0 + i * 0.76, 0.72, 0.22, 'chord')); line(c.g, c.px(1.9), c.py(0.2), c.px(1.9), c.py(2.85), 3); ['cho', 'pha', 'plt'].forEach((k, i) => this.part(c, k, 2.35 + i * 0.82, 2.12, 0.27, 'chord')); ['del', 'duck', 'vol'].forEach((k, i) => this.part(c, k, 2.35 + i * 0.82, 0.88, 0.27, 'chord'));
    const l = this.#m('lead', 'Lead', mul(wing, at(0, 11.15, -1.6)), 6.8, [0.25, 0.85], [-1.6, 2.5], { color: '#3f5a4c', body: '#2f4238', view: { keys: 2.3 } }); bed(l, 6.8, 0.55, 0.1, 2.6); this.#keys(l, 'lead', 60, 14, -2.1, 0.85, 1.25); l.put(rod(0.28, 0.28, 0.2, 16), at(-2.85, 0.62, 1.2, 0, 0, Math.PI / 2), { color: '#26292a', size: 0.5 }); this.#screws(l);
    this.screen(l, -2.2, 1.55, 1.8, 0.8, (g, w, h) => this.#wave(g, w, h, 'lead')); this.#select(l, 'lead', 4, -2.82, 0.72, 0.42); this.part(l, 'lp', -0.4, 1.35, 0.44, 'lead'); ['lpq', 'cut', 'res', 'drive'].forEach((k, i) => this.part(l, k, 0.72 + i * 0.74, 1.88, 0.22, 'lead')); ['cho', 'del', 'plt', 'vol'].forEach((k, i) => this.part(l, k, 0.72 + i * 0.74, 0.85, 0.22, 'lead'));
    const post = (m, X, Y0, Y1, Z) => this.kit.add(block(0.34, Y1 - Y0, 0.34, 0.05), mul(wing, at(X, (Y0 + Y1) / 2, Z)), { color: '#33383a', size: 0.7 }); for (const s of [-1, 1]) { post(0, s * 4.2, 0, 11.1, -2.35); this.kit.add(block(0.34, 0.3, 4.6, 0.05), mul(wing, at(s * 4.2, 7.19, 0.1)), { color: '#33383a', size: 0.7 }); this.kit.add(block(0.34, 0.3, 3.4, 0.05), mul(wing, at(s * 3.1, 11.0, -1.2)), { color: '#33383a', size: 0.7 }); this.kit.add(block(0.34, 0.3, 4.8, 0.05), mul(wing, at(s * 4.2, 0.15, -0.6)), { color: '#33383a', size: 0.7 }); } this.kit.add(block(8.4, 0.3, 0.3, 0.05), mul(wing, at(0, 10.8, -2.35)), { color: '#33383a', size: 0.7 }); this.kit.add(block(8.4, 0.3, 0.3, 0.05), mul(wing, at(0, 3.0, -2.35)), { color: '#33383a', size: 0.7 });

    // ── 오른쪽 날개: 장 안의 효과, 위의 테이프 ──
    const w2 = at(16.4, 0, 2.6, 0, -0.52), W = { color: '#855437', map: 'wood', uv: 0.09, size: 2 }, cab = (g, m, o) => this.kit.add(g, mul(w2, m), { ...W, ...o });
    cab(block(7.6, 0.4, 4.8, 0.07), at(0, 6.6, 0)); cab(block(0.4, 6.4, 4.7, 0.07), at(-3.6, 3.2, 0), { turn: true }); cab(block(0.4, 6.4, 4.7, 0.07), at(3.6, 3.2, 0), { turn: true }); cab(block(6.9, 6.2, 0.3, 0), at(0, 3.2, -2.1), { color: '#5b3a28' }); cab(block(6.9, 0.3, 4.4, 0.05), at(0, 3.35, 0)); cab(block(6.9, 0.4, 4.4, 0.05), at(0, 0.3, 0));
    for (let i = 0; i < 17; i++) { const h = 2.45 + rnd() * 0.2, cl = ['#7b4a3a', '#39555a', '#8d7f58', '#4d4a45', '#a8683f', '#5d6b52'][i * 5 % 6]; cab(block(0.2 + rnd() * 0.09, h, 2.9, 0.02), at(-3.1 + i * 0.3, 0.5 + h / 2, 0.4 - rnd() * 0.2, 0, 0, i > 14 ? 0.12 : 0), { color: cl, map: '', size: 0.45 }); }
    const f = this.#m('fx', 'Effects', mul(w2, at(0, 3.55, 2.0)), 6.6, [0.22, 0.05], [0.12, 2.75], { d: -3.4, color: '#46505a', body: '#2b3032', cheek: null, view: { flat: 1, fov: 40 } }); this.#screws(f);
    this.screen(f, -1.85, 1.72, 2.4, 1.15, (g, w, h) => this.#needles(g, w, h), { rim: '#6e5a3a', glow: 0.7 }); this.#select(f, 'fx', 5, -2.85, 0.6, 0.5, 0.38, 0.26); ['lp', 'hp', 'plt', 'del', 'vol'].forEach((k, i) => this.part(f, k, i < 3 ? 0.2 + i * 1.0 : 0.7 + (i - 3) * 1.0, i < 3 ? 1.95 : 0.78, 0.3, 'fx'));
    const t = this.#m('tape', 'Tape', mul(w2, at(0, 6.8, 0.2)), 6.6, [1.0, 0.25], [-0.5, 6.0], { d: -1.6, print: '#2c2519', color: '#a5977a', body: '#544b3c', view: { flat: 1 } }); this.#screws(t); this.#tape(t);

    // ── 스피커와 모니터 ──
    this.cones = []; for (const s of [-1, 1]) { const q = at(s * 5.72, SHELF, -2.7, 0, -s * 0.14), put = (g, m, o) => this.kit.add(g, mul(q, m), o); put(block(2.5, 4.3, 2.6, 0.1), at(0, 2.15, 0), { color: '#7e4e33', map: 'wood', uv: 0.12, turn: true, size: 1.8 }); put(block(2.16, 3.96, 0.1, 0.04), at(0, 2.15, 1.31), { color: '#3d3d39', size: 1 }); put(spin([[0.98, 0], [1.02, 0.06], [0.92, 0.12], [0.86, 0.05]], 30), at(0, 1.42, 1.36, Math.PI / 2), { color: '#6b675b', size: 1 }); put(spin([[0.48, 0], [0.5, 0.05], [0.44, 0.09], [0.4, 0.04]], 24), at(0, 3.25, 1.36, Math.PI / 2), { color: '#6b675b', size: 0.6 }); for (const [y, r] of [[1.42, 0.9], [3.25, 0.42]]) { const m = mul(q, at(0, y, 1.4)); this.cones.push({ m, r, i: this.s.cone.add(mul(m, at(0, 0, 0, 0, 0, 0, r, r, r))), v: 0, big: r > 0.6 }); } }
    const o = this.#m('monitor', 'Screen', at(0, SHELF, -2.35), 8.2, [0.95, 0.42], [0.72, 5.55], { d: -0.6, color: '#c4b48c', body: '#a3956f', cheek: null, view: { flat: 1, screen: true } }); o.put(block(6.2, 4.0, 1.7, 0.4), at(0, 2.9, -1.1), { color: '#8d8162', size: 1.6 }); o.put(block(4.6, 0.42, 2.6, 0.08), at(0, 0.21, -0.2), { color: '#8d8162', size: 1 });
    this.monitor = this.screen(o, 0, 2.86, 7.2, 4.2, (g, w, h) => this.onMonitor?.(g, w, h), { res: 150, rim: '#2a2c2a', glow: 0.92 }); this.#label(o, 'Jangdan', 3.2, 0.32, 0.24, '#5b4c34'); this.#c(o, { kind: 'screen', x: 0, y: 2.86, hw: 3.6, hh: 2.1, name: () => 'Arrangement', text: () => 'Click to open', tap: () => this.onScreen?.() });
  }
  pad(i) { const M = this.mind, all = [...M.groups.kick, ...M.groups.drum]; return all[i]; }
  #tape(m) {
    const M = this.mind, g = m.g; this.ask = { genre: 'house', seed: 7, direct: 2 };
    this.reels = [-1.55, 1.55].map((x) => { const grp = new T.Group(), k = new Kit(); const F = { color: '#c4bfac', size: 1.4, id: 0.3 }; k.add(spin([[1.16, 0], [1.38, 0], [1.38, 0.05], [1.16, 0.05]], 44), at(0, 0.27, 0), F); k.add(spin([[0, 0.05], [0.56, 0], [0.56, 0.05], [0, 0.055]].slice(1), 30), at(0, 0.27, 0), F); for (let i = 0; i < 3; i++) k.add(block(0.66, 0.05, 0.36, 0), new X4().multiplyMatrices(at(0, 0.295, 0, 0, i / 3 * 6.2832), at(0.87, 0, 0)), F); k.add(rod(0.36, 0.33, 0.22, 20), at(0, 0.34, 0), { color: '#7a3a26', size: 0.6, id: 0.9 }); k.add(block(0.1, 0.06, 0.56, 0), at(0, 0.46, 0), { color: '#e8dcb8', size: 0, id: 0.9 }); k.bake(grp, { casts: false }); const pack = new Kit(); pack.add(rod(1, 1, 0.16, 40), null, { color: '#4a3026', size: 1.2 }); const pk = pack.bake(new T.Group(), { casts: false }); const base = mul(m.world, at(x, 4.35, 0.06), lie); grp.matrixAutoUpdate = pk.matrixAutoUpdate = false; this.scene.add(grp, pk); g.fillStyle = 'rgba(12,14,13,.35)'; g.beginPath(); g.arc(m.px(x), m.py(4.35), 1.45 * PX, 0, 7); g.fill(); return { grp, pk, base, a: 0, sign: 1 }; });
    m.put(block(1.7, 0.62, 0.5, 0.08), mul(m.panel, at(0, 2.62, 0.2)), { color: '#5b5548', size: 0.8 }); for (const x of [-1.25, 1.25]) m.put(rod(0.13, 0.13, 0.4, 12), mul(m.panel, at(x, 2.66, 0.2, Math.PI / 2)), { color: '#c9c3b0', size: 0.4 }); line(g, m.px(-2.8), m.py(3.6), m.px(-1.25), m.py(2.5), 5, '#3a251d', 0.6); line(g, m.px(-1.25), m.py(2.52), m.px(1.25), m.py(2.52), 5, '#3a251d', 0.6); line(g, m.px(1.25), m.py(2.5), m.px(2.8), m.py(3.6), 5, '#3a251d', 0.6);
    this.tapeScreen = this.screen(m, 0, 1.88, 4.9, 0.5, (c, w, h) => this.#deck(c, w, h));
    const L = this.genres = [['house', 'House'], ['techno', 'Techno'], ['trance', 'Trance'], ['dubstep', 'Dubstep'], ['futurebass', 'Future Bass'], ['dnb', 'Drum & Bass'], ['trap', 'Trap'], ['synthwave', 'Synthwave'], ['eurobeat', 'Eurobeat'], ['hardcore', 'Hardcore'], ['vocaloid', 'Vocaloid'], ['chiptune', 'Chiptune'], ['lofi', 'Lo-Fi'], ['ambient', 'Ambient']];
    const at14 = () => L.findIndex((x) => x[0] === this.ask.genre); this.knob(m, -2.45, 0.92, 0.42, { label: 'Genre', notch: 13, name: () => 'Genre', t: () => at14() / 13, text: () => L[at14()][1], turn: (t) => { this.ask.genre = L[Math.round(t * 13)][0]; }, free: () => {}, held: () => false });
    this.knob(m, -1.0, 0.92, 0.42, { label: 'Seed', notch: 98, name: () => 'Seed', t: () => (this.ask.seed - 1) % 99 / 98, text: () => String(this.ask.seed), turn: (t) => { this.ask.seed = 1 + Math.round(t * 98); }, free: () => {}, held: () => false }); this.knob(m, 0.32, 0.92, 0.32, { label: 'Arrange', notch: 6, name: () => 'Arrange', t: () => Math.min(1, this.ask.direct / 6), text: () => this.ask.direct ? `Take ${this.ask.direct}` : 'Original', turn: (t) => { this.ask.direct = Math.round(t * 6); }, free: () => {}, held: () => false });
    this.btn(m, 1.32, 0.95, 0.5, 0.5, { color: '#cfc19a', lit: '#fff0c0', tag: 'Dice', tagSize: 0.17, name: () => 'Random seed', text: () => String(this.ask.seed), glow: () => 0, tap: () => { this.ask.seed = 1 + Math.floor(Math.random() * 99); } }); this.maker = this.btn(m, 2.45, 0.95, 1.2, 0.62, { reach: true, tag: 'Make', tagSize: 0.2, deep: 0.26, name: () => 'Make', text: () => this.busy ? 'Working' : '', glow: () => this.busy ? 0.6 + 0.4 * Math.sin(performance.now() / 160) : 0.25, tap: () => this.onMake?.(this.ask) });
  }
  #finish(m) { const [c, g] = sheet(m.canvas.width, m.canvas.height); g.drawImage(m.canvas, 0, 0); m.clean = c; frame(m.g, 3, 3, c.width - 6, c.height - 6, 5, '#15181a', 1.5); g.drawImage(m.canvas, 0, 0); m.map = picture(m.canvas); const k = new Kit(); k.add(flat(m.w, m.H), mul(m.world, at(0, m.H / 2, 0.002)), { color: '#ffffff', uv: 'own', size: 1.6 }); const q = k.bake(new T.Group(), { casts: false, material: cel({ map: m.map }) }); this.scene.add(q); }
  /** 곡이 바뀌면 패드 이름표를 새로 붙인다. */
  relabel() { const m = this.byKey.drum; m.g.drawImage(m.clean, 0, 0); this.pads.forEach((c, i) => { const q = this.pad(i); if (q) this.#label(m, q.name, c.tagAt[0], c.tagAt[1], q.name.length > 7 ? 0.13 : 0.16); }); m.map.needsUpdate = true; }

  // ── 화면들 ──
  #blank(g, w, h) { g.fillStyle = '#0f2a24'; g.fillRect(0, 0, w, h); g.strokeStyle = 'rgba(90,190,150,.16)'; g.lineWidth = 1; g.beginPath(); for (let x = 0; x < w; x += 20) { g.moveTo(x, 0); g.lineTo(x, h); } for (let y = 0; y < h; y += 20) { g.moveTo(0, y); g.lineTo(w, y); } g.stroke(); }
  #say(g, s, x, y, size, align = 'left', color = '#8fe3b4') { g.font = `${size}px ${LABEL}`; g.textAlign = align; g.textBaseline = 'middle'; g.fillStyle = color; g.fillText(s, x, y); }
  #name(g, w, h, group) { this.#blank(g, w, h); this.#say(g, this.mind.focus[group]?.name ?? 'Empty', 10, h / 2 + 1, h * 0.62); }
  #wave(g, w, h, group) { const M = this.mind, q = M.focus[group]; this.#blank(g, w, h); this.#say(g, q?.name ?? 'Empty', 10, h * 0.28, h * 0.36); if (!q) return; const v = Math.min(1, q.loud * 2.2), t = M.tick / 60, edge = 0.4 + 2.4 * (M.value(q, 'lp') * M.value(q, 'cut')); g.strokeStyle = '#7fe0ad'; g.lineWidth = 3; g.beginPath(); for (let x = 0; x <= w - 8; x += 4) { const p = x / w * 9 + t; let y = 0; for (let k = 1; k < 6; k++) y += Math.sin(p * k) / k * Math.max(0, Math.min(1, edge * 2 - k + 1)); const Y = h * 0.62 + y * v * h * 0.22; x ? g.lineTo(x + 4, Y) : g.moveTo(4, Y); } g.stroke(); }
  #cloud(g, w, h) { const M = this.mind, q = M.focus.pad; this.#blank(g, w, h); const v = Math.min(1, (q?.loud ?? 0) * 2.5); for (let k = 0; k < 3; k++) { g.fillStyle = ['rgba(127,224,173,.18)', 'rgba(127,224,173,.28)', 'rgba(127,224,173,.5)'][k]; g.beginPath(); g.moveTo(0, h); for (let x = 0; x <= w; x += 8) g.lineTo(x, h - 6 - (0.25 + 0.6 * v) * h * (0.62 - k * 0.16) * (0.6 + 0.4 * Math.sin(x / 38 + k * 2 + M.tick / (900 + k * 500)))); g.lineTo(w, h); g.fill(); } this.#say(g, q?.name ?? 'Empty', 10, h * 0.28, h * 0.36); }
  #drumScreen(g, w, h) { const M = this.mind; this.#blank(g, w, h); const s = M.song; if (!s) return; const q = M.focus.drum; this.#say(g, q?.name ?? '', 10, h * 0.22, h * 0.26); this.#say(g, s.sections[M.place ?? 0] ? `${M.bar + 1}` : '', w - 10, h * 0.22, h * 0.24, 'right', '#5fb58c'); const all = [...M.groups.kick, ...M.groups.drum].slice(0, 9), y0 = h * 0.4, dy = (h - y0 - 5) / Math.max(6, all.length), from = (M.bar ?? 0) * s.bar; all.forEach((p, i) => { for (const n of near(p.p.notes, from, from + s.bar)) { g.fillStyle = p === q ? '#ffb067' : '#6fd3a0'; g.fillRect(8 + (n[0] - from) / s.bar * (w - 16), y0 + i * dy, (w - 16) / 16 - 3, Math.max(2, dy - 2)); } }); g.fillStyle = 'rgba(230,255,240,.75)'; g.fillRect(8 + (M.tick % s.bar) / s.bar * (w - 16), y0 - 3, 2.5, h - y0); }
  #spectrum(g, w, h) { const M = this.mind, P = this.player; this.#blank(g, w, h); const a = this.fft; if (P?.mode === 'arp' && P.running) { const t = P.trail, lo = Math.min(...t) - 1, hi = Math.max(...t, lo + 12) + 1; t.forEach((p, i) => { const k = i + 32 - t.length, last = i === t.length - 1; g.fillStyle = last ? '#fff0a0' : `rgba(127,224,173,${0.25 + 0.6 * k / 32})`; g.fillRect(8 + k / 32 * (w - 16), h - 12 - (p - lo) / (hi - lo) * h * 0.62, (w - 16) / 32 - 2, 6); }); } else if (a) { g.strokeStyle = '#7fe0ad'; g.lineWidth = 3; g.beginPath(); for (let i = 0; i <= 70; i++) { const f = 30 * 600 ** (i / 70), v = a[Math.min(a.length - 1, f / 24000 * a.length | 0)] / 255, x = i / 70 * w, y = h - 8 - v ** 1.5 * h * 0.62; i ? g.lineTo(x, y) : g.moveTo(x, y); } g.stroke(); } this.#say(g, M.focus.chord?.name ?? 'Empty', 12, h * 0.16, h * 0.2); const c = M.song && chordAt(M.song, M.tick); if (c) this.#say(g, c, w - 12, h * 0.16, h * 0.2, 'right', '#ffb067'); }
  #needles(g, w, h) { const p = this.mind.power ?? 0; void p; g.fillStyle = '#e6d5a2'; g.fillRect(0, 0, w, h); [this.vu?.[0] ?? 0, this.vu?.[1] ?? 0].forEach((v, i) => { const cx = w * (0.26 + i * 0.48), cy = h * 1.02, r = h * 0.74; g.strokeStyle = '#3b3226'; g.lineWidth = 3; g.beginPath(); g.arc(cx, cy, r, -2.35, -0.95); g.stroke(); g.strokeStyle = '#b8452a'; g.lineWidth = 6; g.beginPath(); g.arc(cx, cy, r, -1.25, -0.95); g.stroke(); for (let k = 0; k <= 8; k++) { const a = -2.35 + k * 0.175; g.strokeStyle = '#3b3226'; g.lineWidth = 2; g.beginPath(); g.moveTo(cx + Math.cos(a) * r, cy + Math.sin(a) * r); g.lineTo(cx + Math.cos(a) * (r + 9), cy + Math.sin(a) * (r + 9)); g.stroke(); } const a = -2.35 + Math.min(1.08, v) * 1.4; g.lineWidth = 3.5; g.strokeStyle = '#201b16'; g.beginPath(); g.moveTo(cx, cy); g.lineTo(cx + Math.cos(a) * r * 1.04, cy + Math.sin(a) * r * 1.04); g.stroke(); }); g.fillStyle = '#3b3226'; g.fillRect(w / 2 - 2, 0, 4, h); }
  #deck(g, w, h) { this.#blank(g, w, h); const G = this.genres.find((x) => x[0] === this.ask.genre)[1]; this.#say(g, this.busy ? this.busy : G, 14, h / 2 + 2, h * 0.6, 'left', this.busy ? '#ffb067' : '#8fe3b4'); if (!this.busy) { this.#say(g, `Seed ${this.ask.seed}`, w * 0.62, h / 2 + 2, h * 0.5, 'center'); this.#say(g, this.ask.direct ? `Take ${this.ask.direct}` : 'Original', w - 14, h / 2 + 2, h * 0.5, 'right'); } }

  // ── 매 순간 ──
  update(dt, wall, eye) {
    const M = this.mind, S = this.s, song = M.song; this.wall = wall;
    if (song) this.#read(song);
    for (const c of this.controls) {
      if (c.kind === 'knob') {
        const t = c.t(), held = c.held(), dead = c.dead?.() ?? false, sp = (c.shown > -1 ? (t - c.shown) / Math.max(dt, 0.004) : 0); if (Math.abs(t - c.shown) > 2e-4) { c.shown = t; S.knob.put(c.i, tmp.multiplyMatrices(c.base, tm2.compose(P0, Q0.setFromAxisAngle(YY, (0.5 - t) * 4.712), P1.setScalar(c.r)))); }
        const want = held ? 1 : 0; if (c.wasHeld !== want) { c.wasHeld = want; S.mine.put(c.ring, want ? tmp.multiplyMatrices(c.base, tm2.compose(P2, Q0.setFromAxisAngle(XX, -Math.PI / 2), P1.setScalar(c.r))) : tmp.makeScale(0, 0, 0)); }
        if (c.wasDead !== dead) { c.wasDead = dead; S.knob.paint(c.i, dead ? '#7f8a88' : '#ffffff'); }
        // 저절로 도는 손잡이 곁에 그리는 짧은 효과선
        const fast = !held && !this.still && !c.idle?.() ? Math.min(1, Math.max(0, Math.abs(sp) * 2.2 - 0.12)) : 0; c.whirl += (fast - c.whirl) * Math.min(1, dt * 7); const show = c.whirl > 0.06 ? c.whirl : 0; if (show || c.arcOn) { c.arcOn = show > 0; for (let i = 0; i < 2; i++) S.arc.put(c.arcs[i], show ? tmp.multiplyMatrices(c.base, tm2.compose(P3, Q0.setFromAxisAngle(XX, -Math.PI / 2).multiply(Q1.setFromAxisAngle(ZZ, (0.5 - t) * 4.712 + 1.05 + i * Math.PI)), P1.setScalar(c.r * (0.9 + 0.16 * show)))) : tmp.makeScale(0, 0, 0)); }
      } else if (c.kind === 'button') {
        const gone = c.gone?.() ?? false; if (gone !== (c.wasGone ?? false)) { c.wasGone = gone; c.down = -1; if (gone) S[c.stamp ?? 'btn'].put(c.i, tmp.makeScale(0, 0, 0)); } if (gone) continue;
        let g = c.glow?.() ?? 0; const empty = g < 0; g = empty ? 0 : Math.min(1, g); const down = c.pressed ? 1 : c.stamp === 'pad' ? g * 0.8 : 0; if (Math.abs(down - c.down) > 0.02) { c.down = down; S[c.stamp ?? 'btn'].put(c.i, tmp.multiplyMatrices(c.base, tm2.compose(P1.set(0, 0, -0.07 * down), Q0.identity(), P4.set(c.w, c.h, c.deep ?? 0.16)))); }
        const a = hexed(empty ? '#3a3b38' : c.color), z = hexed(c.lit), k = g; let r = a[0], gg = a[1], b = a[2]; if (c.chosen?.()) { r = 0.62; gg = 0.42; b = 0.28; } S[c.stamp ?? 'btn'].tone(c.i, r + (z[0] - r) * k, gg + (z[1] - gg) * k, b + (z[2] - b) * k, g > 0.02 ? 0.12 + g * 0.88 : 0);
      } else if (c.kind === 'fader') { const t = c.t(); if (Math.abs(t - c.shown) > 2e-4) { c.shown = t; S.cap.put(c.i, tmp.multiplyMatrices(c.m.world, tm2.makeTranslation(c.x, c.y0 + t * c.len, 0.02))); } const h = c.held() ? 1 : 0; if (h !== c.wasHeld) { c.wasHeld = h; S.cap.paint(c.i, h ? '#ffb27a' : c.cap ?? '#ffffff', h ? 0.35 : 0); } }
    }
    // 건반
    for (const m of this.list) if (m.keys) { for (const k of m.keys) k.want = 0; for (const q of M.groups[m.group]) for (const n of q.on) { let p = n[2]; while (p < m.span[0]) p += 12; while (p >= m.span[1]) p -= 12; const k = m.keys.find((x) => x.p === p); if (k) k.want = Math.max(k.want, q === M.focus[m.group] ? 1 : 0.7); } for (const k of m.keys) { if (k.touch) k.want = 1; k.ring = (k.ring ?? 0) * Math.exp(-dt * 7); if (k.ring < 0.01) k.ring = 0; else k.want = Math.max(k.want, k.ring); k.down += (k.want - k.down) * Math.min(1, dt * (k.want > k.down ? 45 : 16)); if (Math.abs(k.down + k.ring - k.shown) > 0.01) { k.shown = k.down + k.ring; const low = m === this.byKey.chord ? this.deck?.sink ?? 0 : 0; k.s.put(k.i, low < -0.54 ? tmp.makeScale(0, 0, 0) : tmp.multiplyMatrices(k.pivot, tm2.makeRotationX(0.065 * k.down).multiply(k.off))); if (low && low >= -0.54) { tmp.multiplyMatrices(tm3.makeTranslation(0, low, 0), tmp); k.s.put(k.i, tmp); } const a = hexed(k.dull ? (k.black ? '#4d504c' : '#a59d86') : k.black ? '#2c2f2e' : '#efe5c8'), z = hexed(k.ring > 0.04 ? '#fff0a0' : k.touch ? '#ffd27a' : '#ff9f58'), v = Math.max(k.down * 0.8, k.ring); k.s.tone(k.i, a[0] + (z[0] - a[0]) * v, a[1] + (z[1] - a[1]) * v, a[2] + (z[2] - a[2]) * v, Math.max(v * 0.55, k.ring, k.touch ? 0.85 : 0)); } } }
    // 채널 미터
    for (const c of this.meters) { let v = 0; for (const q of M.groups[c.g]) v = Math.max(v, q.loud); const n = v <= 0.0005 ? 0 : Math.max(0, Math.min(8, (20 * Math.log10(v) + 42) / 4.6)); c.v = n; for (let i = 0; i < 8; i++) { const on = Math.min(1, Math.max(0, n - i)), z = i > 6 ? RED : i > 4 ? AMB : GRN; S.led.tone(c.L[i], 0.16 + (z[0] - 0.16) * on, 0.2 + (z[1] - 0.2) * on, 0.17 + (z[2] - 0.17) * on, on); } }
    // 스피커 콘
    for (const c of this.cones) { const v = c.big ? (this.low ?? 0) : (this.top ?? 0) * 0.4, push = (this.still ? 0 : v) * (c.big ? 0.26 : 0.12); c.v += (push - c.v) * Math.min(1, dt * 34); S.cone.put(c.i, tmp.multiplyMatrices(c.m, tm2.makeTranslation(0, 0, c.v * 0.7).scale(P1.set(c.r, c.r, c.r * (1 - c.v * 1.4))))); }
    // 아르페지오의 미닫이들
    for (let i = 0; i < 16; i++) { const s = this.slides[i], w = this.arpAt?.[i] ?? 0; s.t += (w - s.t) * Math.min(1, dt * 14); if (Math.abs(s.t - (s.shown ?? -1)) > 0.003 || s.lit) { s.shown = s.t; const on = M.playing && M.step === i && w > 0; s.lit = on; S.btn.put(s.i, tmp.multiplyMatrices(this.byKey.arp.world, tm2.compose(P1.set(s.X, 2.12 + s.t * 0.86, 0.08), Q0.identity(), P4.set(0.16, 0.13, 0.18)))); S.btn.paint(s.i, on ? LIT : w > 0 ? '#e6d9b2' : '#8f866c', on ? 1 : 0); } }
    // 테이프: 곡이 흐른 만큼 왼쪽에서 오른쪽으로 감긴다. 짓는 동안에는 빨리 감는다.
    const part = song ? M.tick / (song.bars * song.bar) : 0, hold = 1 - (M.mix.stop ?? 0); this.spin = (this.spin ?? 0) + ((this.busy ? 15 : M.playing ? 2.1 * hold : 0) - (this.spin ?? 0)) * Math.min(1, dt * (this.busy ? 1.6 : 4)); this.pack = (this.pack ?? 0) + ((this.busy ? 0.5 + 0.42 * Math.sin(wall * 0.7) : part) - (this.pack ?? 0)) * Math.min(1, dt * 2.5);
    this.reels.forEach((r, i) => { const R = 0.62 + 0.62 * Math.sqrt(Math.max(0.02, i ? this.pack : 1 - this.pack)); r.a -= this.spin * dt * 0.9 / R; r.grp.matrix.multiplyMatrices(r.base, tm2.makeRotationY(r.a)); r.pk.matrix.multiplyMatrices(r.base, tm2.makeScale(R, 1, R).setPosition(0, 0.14, 0)); r.grp.matrixWorldNeedsUpdate = r.pk.matrixWorldNeedsUpdate = true; });
    // 작은 화면은 한 번에 하나씩만 다시 그린다.
    this.turnOf = (this.turnOf + 1) % this.screens.length; const s = this.screens[this.turnOf]; if (s === this.monitor && this.hideMonitor) return; s.draw(s.g, s.w, s.h); s.t.needsUpdate = true; void eye;
  }
  #read(song) { // 지금 마디의 격자
    const M = this.mind, q = M.focus.drum, from = M.bar * song.bar; if (q && (this.pq !== q.p.notes || this.pb !== M.bar)) { this.pq = q.p.notes; this.pb = M.bar; const a = this.pattern = new Uint8Array(16); for (const n of near(q.p.notes, from, from + song.bar)) a[Math.min(15, (n[0] - from) / 240 | 0)] = 1; }
    const r = M.focus.arp; if (this.ab !== M.bar || this.aq !== r?.p.notes) { this.ab = M.bar; this.aq = r?.p.notes; const a = this.arpAt = new Float32Array(16); if (r) { const all = r.p.notes; this.arpSpan ??= {}; let lo = 127, hi = 0; for (const n of all) { lo = Math.min(lo, n[2]); hi = Math.max(hi, n[2]); } for (const n of near(all, from, from + song.bar)) { const i = Math.min(15, (n[0] - from) / 240 | 0); a[i] = Math.max(a[i], 0.12 + 0.88 * (n[2] - lo) / Math.max(1, hi - lo)); } } }
    const b = this.bassOn ??= new Float32Array(24); b.fill(0); for (const g of M.groups.bass) for (const n of g.on) b[((n[2] % 24) + 24) % 24] = 1;
  }
}
const YY = new V(0, 1, 0), XX = new V(1, 0, 0), ZZ = new V(0, 0, 1), P0 = new V(), P1 = new V(), P2 = new V(0, 0.03, 0), P3 = new V(0, 0.06, 0), P4 = new V(), Q0 = new T.Quaternion(), Q1 = new T.Quaternion(), GRN = hexed('#8fdc8a'), AMB = hexed('#ffc46a'), RED = hexed('#ff6a48');
/** 시작 순으로 놓인 음에서 두 틱 사이만. */
export function near(n, from, to) { let a = 0, b = n.length; while (a < b) { const m = (a + b) >> 1; n[m][0] < from ? a = m + 1 : b = m; } const out = []; for (; a < n.length && n[a][0] < to; a++) out.push(n[a]); return out; }
export const chordAt = (s, t) => { for (let i = s.chords.length - 1; i >= 0; i--) if (s.chords[i][0] <= t) return t < s.chords[i][0] + s.chords[i][1] ? s.chords[i][2] : ''; return ''; };
