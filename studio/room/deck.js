// 건반 앞의 앞판: Keys, Chords, Arp. 코드 줄은 건반이 가라앉은 자리에서 올라온다.
import * as T from '../lib/three.module.js';
import { cel } from './ink.js';
import { Kit, Stamp, at, block, slab, flat, hexed } from './kit.js';
import { sheet, picture, text, line, wash, box as frame, LABEL } from './hand.js';
import { C } from './room.js';
import { chordAt } from './machines.js';
import { MODES, ORDERS, RATES, GATES } from './play.js';

const M4 = T.Matrix4, mul = (...m) => m.reduce((a, b) => new M4().multiplyMatrices(a, b)), tmp = new M4(), PX = 128, W = 8.9, H = 1.9;
export const WHITE = { KeyA: 0, KeyS: 2, KeyD: 4, KeyF: 5, KeyG: 7, KeyH: 9, KeyJ: 11, KeyK: 12, KeyL: 14, Semicolon: 16, Quote: 17 }, BLACK = { KeyW: 1, KeyE: 3, KeyT: 6, KeyY: 8, KeyU: 10, KeyO: 13, KeyP: 15 };
export const ROW = { home: ['KeyA', 'KeyS', 'KeyD', 'KeyF', 'KeyG', 'KeyH', 'KeyJ', 'KeyK'], top: ['KeyQ', 'KeyW', 'KeyE', 'KeyR', 'KeyT', 'KeyY', 'KeyU', 'KeyI'], low: ['KeyZ', 'KeyX', 'KeyC', 'KeyV', 'KeyB', 'KeyN', 'KeyM', 'Comma'], digit: ['Digit1', 'Digit2', 'Digit3', 'Digit4', 'Digit5', 'Digit6', 'Digit7', 'Digit8'] };
const PITCH = 1.05, X0 = -3.225, Z0 = 0.66, Y = 1.24, ROOT = '#a8573a', MIN = '#4c7480', MAJ = '#b58a4c';

export class Deck {
  constructor(mac, player, board) {
    Object.assign(this, { mac, P: player, board, M: mac.mind }); const m = this.m = mac.byKey.chord, s = mac.scene; this.flip = 0; this.hits = new Float32Array(48); m.reach = 5.1;
    // 앞판: 건반 앞으로 완만하게 내려오는 판
    const kit = new Kit(mac.maps), put = (g, mm, o) => kit.add(g, mul(m.place, mm), o); put(slab([[2.95, 0], [2.95, 0.9], [4.72, 0.5], [4.72, 0]], 9.0, 0.05), at(), { color: '#3a3a36', size: 1.4 }); for (const k of [-1, 1]) put(slab([[2.95, 0], [2.95, 1.14], [4.86, 0.72], [4.86, 0]], 0.3, 0.05), at(k * 4.65), { color: C.woodRed, map: 'wood', size: 1.2, uv: 0.2 }); kit.bake(this.#group(s));
    const slope = Math.atan2(0.4, 1.77); this.world = mul(m.place, at(0, 0.5, 4.72, slope - Math.PI / 2)); m.planes.push(this.world); this.plane = m.planes.length - 1;
    this.face = this.#sheet(W, H, at(0, H / 2 - 0.02, 0.012)); this.#buttons();
    // 글자 띠: 자판을 쓸 때만 글자가 떠오른다
    this.front = this.#strip(m.place, at(0.45, 1.012, 2.88, -Math.PI / 2), 8.4, 0.24); this.rear = this.#strip(m.world, at(0.45, 0.1, 0.02), 8.4, 0.19, '#4b4841');
    // 코드 줄
    this.bars = new Stamp(s, (() => { const k = new Kit(); k.add(block(1, 1, 1, 0.045), null, { color: '#ffffff', size: 0.7 }); return k.shape(); })(), 48); for (let i = 0; i < 48; i++) this.bars.add(new M4().makeScale(0, 0, 0), '#b58a4c');
    const [c, g] = sheet(2048, 128); this.names = { c, g, t: picture(c, { live: true }) }; const nk = new Kit(); for (let i = 0; i < 8; i++) { const f = flat(0.92, 0.46), uv = f.attributes.uv; for (let j = 0; j < uv.count; j++) uv.setX(j, (i + uv.getX(j)) / 8); nk.add(f, at(X0 + i * PITCH, 0, 0, -Math.PI / 2), { color: '#ffffff', uv: 'own', size: 0 }); } this.plates = nk.bake(new T.Group(), { casts: false, material: cel({ map: this.names.t }) }); this.plates.matrixAutoUpdate = false; s.add(this.plates);
    const keys = m.controls.find((x) => x.kind === 'keys'); keys.gone = () => this.P.mode === 'chords'; const self = this;
    mac.add(m, { kind: 'keys', strips: true, plane: keys.plane, x: X0 + 3.5 * PITCH, y: 0, hw: 4 * PITCH, hh: 1, group: 'chord', name: () => 'Chord strips', text: () => '', gone: () => self.P.mode !== 'chords', find: (x, y) => { const i = Math.floor((x - X0) / PITCH + 0.5); return i < 0 || i > 7 || !self.pal[i] ? null : { i, seg: self.#seg(i, 1 - y) }; } });
  }
  #group(s) { const g = new T.Group(); s.add(g); return g; }
  #sheet(w, h, where) { const [c, g] = sheet(Math.round(w * PX), Math.round(h * PX)), t = picture(c, { live: true }), k = new Kit(); k.add(flat(w, h), mul(this.world, where), { color: '#ffffff', uv: 'own', size: 1.2 }); const mesh = k.bake(new T.Group(), { casts: false, material: cel({ map: t }) }); this.mac.scene.add(mesh); return { c, g, t }; }
  #strip(place, where, w, h, bg = '#2b2d2b') { const [c, g] = sheet(Math.round(w * PX), Math.round(h * PX)), t = picture(c, { live: true }), k = new Kit(); k.add(flat(w, h), mul(place, where), { color: '#ffffff', uv: 'own', size: 0 }); const mesh = k.bake(new T.Group(), { casts: false, material: cel({ map: t }) }); this.mac.scene.add(mesh); g.fillStyle = bg; g.fillRect(0, 0, c.width, c.height); t.needsUpdate = true; return { c, g, t, bg }; }
  get pal() { return this.M.song?.palette ?? []; }
  // ── 단추 ──
  #buttons() {
    const P = this.P, mac = this.mac, m = this.m; this.tags = []; const b = (mode, x, y, w, h, tag, o) => { const only = () => mode !== '' && P.mode !== mode; const c = mac.btn(m, x, y, w, h, { plane: this.plane, deep: 0.18, lit: '#ffb067', color: '#6b6250', text: () => '', ...o, gone: only }); this.tags.push({ mode, x, y: y - h / 2 - 0.115, tag, c }); return c; };
    MODES.forEach(([k, n], i) => b('', -3.88 + i * 0.86, 1.06, 0.74, 0.98, n, { big: true, color: '#8a4a2c', lit: '#ff9b4c', name: () => `${n} mode`, text: () => (P.mode === k ? 'On' : ''), glow: () => (P.mode === k ? 1 : 0), tap: () => P.use(k) }));
    b('keys', -0.9, 1.06, 0.84, 0.5, 'Scale', { name: () => 'Stay in scale', text: () => (P.scale ? `${this.keyName()} only` : 'All notes'), glow: () => (P.scale ? 1 : 0), tap: () => { P.scale = !P.scale; P.version++; } });
    RATES.forEach(([v, n], i) => b('arp', -1.18 + i * 0.48, 1.42, 0.42, 0.34, n, { name: () => `Speed ${n}`, text: () => (P.way.every === v ? 'On' : ''), glow: () => (P.way.every === v ? 1 : 0), tap: () => P.set({ every: v }) })); ORDERS.forEach(([v, n], i) => b('arp', 1.36 + i * 0.48, 1.42, 0.42, 0.34, n, { name: () => `Order ${n}`, text: () => (P.way.order === v ? 'On' : ''), glow: () => (P.way.order === v ? 1 : 0), tap: () => P.set({ order: v }) }));
    [1, 2, 3, 4].forEach((v, i) => b('arp', -1.18 + i * 0.48, 0.62, 0.42, 0.34, `${v} Oct`, { name: () => `${v} octave${v > 1 ? 's' : ''}`, text: () => (P.way.octaves === v ? 'On' : ''), glow: () => (P.way.octaves === v ? 1 : 0), tap: () => P.set({ octaves: v }) })); GATES.forEach(([v, n], i) => b('arp', 0.86 + i * 0.48, 0.62, 0.42, 0.34, n, { name: () => `Gate ${n}`, text: () => (P.way.gate === v ? 'On' : ''), glow: () => (P.way.gate === v ? 1 : 0), tap: () => P.set({ gate: v }) }));
    b('arp', 2.38, 0.62, 0.5, 0.34, 'Chord', { name: () => 'One-finger chords', text: () => (P.full ? 'On' : 'Off'), glow: () => (P.full ? 1 : 0), tap: () => { P.all(); P.full = !P.full; P.version++; } });
    b('arp', 3.04, 0.62, 0.62, 0.42, 'Hold', { color: '#5d6d52', lit: '#a5e08c', name: () => 'Hold', text: () => (P.way.hold ? 'Keeps going' : 'Off'), glow: () => (P.way.hold || P.shift ? 1 : 0), tap: () => P.set({ hold: !P.way.hold }) });
    this.capture = b('', 3.98, 1.06, 0.72, 0.98, 'Capture', { color: '#c9b98c', lit: '#fff0c0', name: () => 'Capture what I just played', text: () => { const n = this.count ?? 0; return n ? `${n} note${n > 1 ? 's' : ''} waiting` : 'Play something first'; }, glow: () => (this.count ? 0.35 + 0.35 * (0.5 + 0.5 * Math.sin(performance.now() / 300)) : 0), tap: () => this.onCapture?.() });
  }
  keyName() { const k = this.M.song?.key; return k ? `${['C', 'D♭', 'D', 'E♭', 'E', 'F', 'G♭', 'G', 'A♭', 'A', 'B♭', 'B'][k.tonic]} ${k.minor ? 'minor' : 'major'}` : ''; }
  #face() {
    const { g, c, t } = this.face, X = (x) => (x + W / 2) * PX, Yy = (y) => (H - y) * PX, P = this.P; g.fillStyle = '#4b4841'; g.fillRect(0, 0, c.width, c.height); wash(g, 0, 0, c.width, c.height, ['#ffffff', '#000000', '#c9a878'], 26, 220, 0.045, 0.6); frame(g, 4, 4, c.width - 8, c.height - 8, 4, '#15181a', 1.2);
    for (const k of this.tags) { if (k.c.gone()) continue; g.fillStyle = 'rgba(12,14,13,.5)'; g.fillRect(X(k.c.x - k.c.w / 2) - 5, Yy(k.c.y + k.c.h / 2) - 5, k.c.w * PX + 10, k.c.h * PX + 10); text(g, k.tag, X(k.x), Yy(k.y), (k.c.big || k.tag === 'Capture' ? 0.19 : 0.14) * PX, '#e6d6a8'); }
    for (const x of [-1.72, 3.5]) line(g, X(x), Yy(0.2), X(x), Yy(1.72), 3); const say = (s, x, y, z = 0.12) => text(g, s, X(x), Yy(y), z * PX, '#b5a57c', { align: 'left' });
    if (P.mode === 'keys') { say(P.scale ? `Every key fits. This song is in ${this.keyName()}.` : 'All twelve notes.', -0.3, 1.06, 0.19); }
    else if (P.mode === 'chords') say('Press a strip for the chord. Slide up and down to strum.', -1.4, 1.2, 0.17), say('The lower end plays the bass.', -1.4, 0.86, 0.17);
    t.needsUpdate = true;
  }
  #letters() {
    const on = this.board.used, P = this.P, draw = (r, list) => { const { g, c, t } = r; g.fillStyle = r.bg; g.fillRect(0, 0, c.width, c.height); if (on) for (const [code, x] of list) if (x > -4 && x < 4.6) { g.font = `${0.2 * PX}px ${LABEL}`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillStyle = '#ffd89a'; g.fillText(this.board.letter(code), (x - 0.45 + 4.2) * PX, c.height / 2 + 1); } t.needsUpdate = true; };
    if (P.mode === 'chords') { const X = (i) => X0 + i * PITCH; draw(this.front, [...ROW.home.map((k, i) => [k, X(i) - 0.22]), ...ROW.low.map((k, i) => [k, X(i) + 0.22])]); draw(this.rear, []); return; }
    const base = 60 + 12 * (this.oct ?? 0), at = (d) => this.m.keys.find((k) => k.p === base + d)?.x ?? 99; draw(this.front, Object.entries(WHITE).map(([k, d]) => [k, at(d)])); draw(this.rear, Object.entries(BLACK).map(([k, d]) => [k, at(d)]));
  }
  // ── 코드 줄 ──
  /** 줄을 위에서부터: 이름, 음들(높은 음이 위), 베이스. y는 뒤에서 앞으로 0~2. */
  #seg(i, y) { const n = this.pal[i].notes.length; if (y < 0.5) return -1; if (y > 1.56) return n; return n - 1 - Math.min(n - 1, Math.floor((y - 0.5) / (1.06 / n))); }
  #layout() { this.boxes = this.pal.slice(0, 8).map((ch) => { const n = ch.notes.length, l = 1.06 / n; return [{ z: 0.25, l: 0.46, k: -1 }, ...ch.notes.map((_, j) => ({ z: 0.5 + (n - 1 - j + 0.5) * l, l: l - 0.05, k: j })), { z: 1.78, l: 0.4, k: n }]; }); const { g, c, t } = this.names; g.fillStyle = '#e6d6a8'; g.fillRect(0, 0, c.width, c.height); this.pal.slice(0, 8).forEach((ch, i) => { wash(g, i * 256, 0, 256, 128, ['#ffffff', '#b98a4a'], 6, 60, 0.06, 0.4); g.fillStyle = '#2a1c14'; g.textAlign = 'center'; g.textBaseline = 'middle'; const s = Math.min(74, 400 / Math.max(2, ch.name.length)); g.font = `${s}px ${LABEL}`; g.fillText(ch.name.replace('b', '♭').replace('#', '♯'), i * 256 + 128, 67); if (this.board.used) { g.font = `34px ${LABEL}`; g.fillStyle = '#a8432a'; g.fillText(this.board.letter(ROW.top[i]), i * 256 + 26, 30); } }); t.needsUpdate = true; }
  tone(i) { const ch = this.pal[i], k = this.M.song.key; return ch.bass % 12 === k.tonic ? ROOT : /^[A-G][b#]?m(?!aj)/.test(ch.name) ? MIN : MAJ; }
  light(i, j) { if (i >= 0 && i < 8) this.hits[i * 6 + j + 1] = 1; }
  // ── 매 순간 ──
  update(dt) {
    const P = this.P, song = this.M.song; if (!song) return; const mark = `${P.version} ${this.M.version} ${this.board.used} ${this.oct} ${P.mode} ${P.scale}`;
    if (mark !== this.mark) { this.mark = mark; this.#layout(); this.#face(); this.#letters(); for (const m of this.mac.list) for (const k of m.keys ?? []) { k.dull = P.scale && !P.inKey(k.p); k.shown = -1; } }
    const want = P.mode === 'chords' ? 1 : 0; if (this.flip !== want) { this.flip = this.mac.still ? want : Math.max(0, Math.min(1, this.flip + (want ? dt : -dt) * 3.4)); this.moved = true; for (const k of this.m.keys) k.shown = -1; } const e = this.flip * this.flip * (3 - 2 * this.flip); this.sink = -0.55 * e;
    const now = chordAt(song, this.M.tick ?? 0), up = e - 1, any = this.hits.some((x) => x > 0.01); if (e > 0 || this.moved) {
      for (let i = 0; i < 8; i++) { const a = this.boxes[i], base = hexed(a ? this.tone(i) : '#444444'), live = a && this.M.playing && this.pal[i].name === now ? 0.28 : 0; for (let j = 0; j < 6; j++) { const o = i * 6 + j, b = a?.[j], h = this.hits[o]; if (!b || e <= 0) this.bars.put(o, tmp.makeScale(0, 0, 0)); else { tmp.makeScale(0.99, 0.3, b.l).setPosition(X0 + i * PITCH, Y + up * 0.75 - h * 0.06, Z0 + b.z); this.bars.put(o, mul(this.m.place, tmp)); } const v = Math.min(1, h + live); if (b) { const dim = b.k === a.length - 2 ? 0.66 : 1; this.bars.tone(o, base[0] * dim + (1 - base[0] * dim) * v * 0.95, base[1] * dim + (0.82 - base[1] * dim) * v, base[2] * dim + (0.5 - base[2] * dim) * v, h * 0.95 + live * 0.5); } } }
      this.plates.visible = e > 0; this.plates.matrix.multiplyMatrices(this.m.place, at(0, Y + 0.156 + up * 0.75, Z0 + 0.25)); this.plates.matrixWorldNeedsUpdate = true; this.moved = e > 0 && e < 1;
    } if (any) for (let k = 0; k < 48; k++) this.hits[k] *= Math.exp(-dt * 6);
    for (const h of P.held.values()) if (h.strip !== undefined) for (const p of h.notes) { const j = this.pal[h.strip]?.notes.indexOf(p); if (j >= 0) this.hits[h.strip * 6 + j + 1] = Math.max(this.hits[h.strip * 6 + j + 1], 0.55); }
    if (performance.now() - (this.countAt ?? 0) > 400) { this.countAt = performance.now(); this.count = P.recent().length; }
  }
}
