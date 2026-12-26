// 연주하는 손과 엔진 사이. 화면의 건반도 노트북 자판도 여기 한 곳을 지나고, 방금 친 것을 늘 기억한다.
export const ORDERS = [['up', 'Up'], ['down', 'Down'], ['updown', 'Up-Down'], ['played', 'Played'], ['random', 'Random']], RATES = [[480, '1/8'], [320, '1/8T'], [240, '1/16'], [160, '1/16T'], [120, '1/32']], GATES = [[0.3, 'Short'], [0.6, 'Medium'], [0.95, 'Long']], MODES = [['keys', 'Keys'], ['chords', 'Chords'], ['arp', 'Arp']];
const MAJOR = [0, 2, 4, 5, 7, 9, 11], MINOR = [0, 2, 3, 5, 7, 8, 10], CELL = 240, SPAN = 8, mod = (a, n) => ((a % n) + n) % n;

export class Player {
  mode = 'keys'; scale = true; full = true; way = { order: 'up', every: 240, octaves: 2, gate: 0.6, hold: false }; shift = false; held = new Map(); count = new Map(); log = []; rings = []; trail = []; arps = new Set(); version = 0; ringing = new Map(); onChange = null; onHit = null; onMode = null;
  constructor(mind, engine) { Object.assign(this, { M: mind, e: engine }); engine.node.port.addEventListener('message', ({ data }) => { if (!data.on) this.#listen(); }); engine.on('song', () => { this.log.length = this.rings.length = this.trail.length = 0; this.held.clear(); this.count.clear(); this.arps.clear(); this.#tune(); this.version++; }); engine.on('chords', () => { this.version++; }); }
  // ── 음계 ──
  get steps() { const k = this.M.song?.key; return k ? (k.minor ? MINOR : MAJOR).map((x) => (x + k.tonic) % 12) : MAJOR; }
  inKey(p) { return this.steps.includes(mod(p, 12)); }
  /** 음계 밖이면 바로 아래의 음계 음으로. */
  snap(p) { for (let d = 0; d < 3; d++) if (this.inKey(p - d)) return p - d; return p; }
  /** 이 음에서 음계를 따라 한 음씩 건너 쌓은 화음. */
  stack(p, n = 3) { const S = this.steps, out = []; let q = this.snap(p); while (out.length < n) { out.push(q); let k = 0; while (k < 2) { q++; if (S.includes(mod(q, 12))) k++; } } return out; }
  /** 같은 코드에 음계의 7음과 9음을 얹어 빛깔을 바꾼다. */
  color(ch) { const root = ch.bass % 12, have = new Set(ch.notes.map((n) => n % 12)), S = this.steps, i = S.indexOf(root); if (i < 0) return ch.notes; const add = [6, 1, 5].map((d) => S[(i + d) % 7]).filter((x) => !have.has(x)).slice(0, 2), top = ch.notes.at(-1); return [...ch.notes, ...add.map((x) => { let p = top - mod(top - x, 12); if (p <= ch.notes[1]) p += 12; return p; })].sort((a, b) => a - b); }
  // ── 누르고 떼기 ──
  part(group) { return this.M.focus[group] ?? null; }
  /** 건반 하나. id는 손가락이나 자판의 자리, 돌려주는 것은 실제로 울린 음들. */
  key(id, group, p, vel = 0.82) { const q = this.part(group); if (!q) return []; if (this.scale) p = this.snap(p); const notes = this.mode === 'arp' && this.full && !q.p.drum ? this.stack(p) : [p]; this.notes(id, q, notes, vel); return notes; }
  /** 음 여럿을 한 손가락에 묶어 누른다. */
  notes(id, q, notes, vel = 0.82) { this.up(id); if (!q) return; const g = q.group; if (!q.p.drum && this.M.pinned[g] !== q) { this.M.focus[g] = q; this.M.pinned[g] = q; } if (this.mode === 'arp') this.#arpOn(q); this.held.set(id, { q, notes: [...notes] }); for (const p of notes) this.#press(q, p, vel); }
  /** 쥔 화음 안의 한 줄을 다시 튕긴다. */
  pluck(id, q, p, vel = 0.9) { const h = this.held.get(id); if (!h || h.q !== q) { this.notes(id, q, [p], vel); return; } if (h.notes.includes(p)) this.#release(q, p); else h.notes.push(p); this.#press(q, p, vel); }
  up(id) { const h = this.held.get(id); if (!h) return; this.held.delete(id); for (const p of h.notes) this.#release(h.q, p); }
  all() { for (const id of [...this.held.keys()]) this.up(id); }
  #press(q, p, vel) { const k = `${q.i} ${p}`, n = this.count.get(k) ?? 0; this.count.set(k, n + 1); if (n && !q.p.drum) { this.e.release(q.i, p); this.#end(q, p); } this.e.press(q.i, p, vel); this.onHit?.(q, p, vel); if (!this.arps.has(q.i) || q.p.drum) this.log.push({ q, p, vel, ...this.#at(), dur: q.p.drum ? CELL : 0 }); if (this.log.length > 2000) this.log.splice(0, 500); }
  #release(q, p) { const k = `${q.i} ${p}`, n = (this.count.get(k) ?? 1) - 1; if (n > 0) { this.count.set(k, n); return; } this.count.delete(k); if (q.p.drum) return; this.e.release(q.i, p); this.#end(q, p); }
  #end(q, p) { const x = this.log.findLast((o) => o.q === q && o.p === p && !o.dur); if (x) x.dur = Math.max(60, this.#at().t - x.t); }
  down(q, p) { return this.count.has(`${q.i} ${p}`); }
  // ── 아르페지오 ──
  #arpOn(q) { if (this.arps.has(q.i)) return; this.arps.add(q.i); this.e.arp(q.i, this.#way()); }
  #way() { return { ...this.way, hold: this.way.hold || this.shift }; }
  #tune() { for (const i of this.arps) this.e.arp(i, this.#way()); }
  set(o) { Object.assign(this.way, o); this.#tune(); this.version++; }
  /** Shift를 누르는 동안만 이어 두기. */
  lean(on) { if (this.shift === on) return; this.shift = on; this.#tune(); this.version++; }
  get running() { return [...this.arps].some((i) => (this.e.now.parts[i]?.ringing ?? -1) >= 0) || performance.now() - (this.rangAt ?? -9e9) < 400; }
  use(mode) { if (this.mode === mode) return; this.all(); this.mode = mode; if (mode !== 'arp') { for (const i of this.arps) this.e.arp(i, null); this.arps.clear(); } this.version++; this.onMode?.(mode); }
  next() { this.use(MODES[(MODES.findIndex((m) => m[0] === this.mode) + 1) % 3][0]); }
  /** 소리 실이 알릴 때마다 듣는다. 시각은 화면이 아니라 칸의 번호로 적는다. */
  #listen() {
    const n = this.e.now, every = this.way.every; for (const i of this.arps) { const p = n.parts[i]?.ringing ?? -1, was = this.ringing.get(i); if (p < 0) { this.ringing.set(i, null); continue; } const at = n.playing ? n.tick : this.#at().t, cell = Math.floor((at + 20) / every); this.rangAt = performance.now(); if (was && was.p === p && (n.playing ? was.cell === cell : true)) continue;
      const q = this.M.parts[i]; if (!q) continue; this.ringing.set(i, { p, cell }); this.rings.push({ q, p, vel: 0.8, t: n.playing ? cell * every : Math.round(at / every) * every, free: !n.playing, dur: Math.max(60, Math.round(every * this.way.gate)), exact: true, wall: performance.now() }); this.trail.push(p); if (this.trail.length > 32) this.trail.shift(); if (this.rings.length > 2000) this.rings.splice(0, 500); this.onRing?.(q, p); }
  }
  // ── 방금 그거 ──
  /** 지금의 자리. 멈춰 있으면 제 시계로 센다. */
  #at() { const s = this.M.song, n = this.e.now, per = s.tempo * 16, late = (this.e.ctx.outputLatency || 0) * per; return n.playing ? { t: Math.max(0, n.tick - late), free: false, wall: performance.now() } : { t: performance.now() / 1000 * per, free: true, wall: performance.now() }; }
  /** 최근 여덟 마디에 친 음들. 한 마디 반 넘게 쉬었으면 그 뒤만, 칸에 맞춰서. */
  recent() {
    const s = this.M.song; if (!s) return []; const span = SPAN * s.bar / (s.tempo * 16) * 1000, now = performance.now(), all = [...this.log, ...this.rings].filter((o) => now - o.wall < span && this.M.parts[o.q.i] === o.q).sort((a, b) => a.wall - b.wall); if (!all.length) return []; const free = all.at(-1).free, rest = s.bar / (s.tempo * 16) * 1000 * 1.5, list = all.slice(Math.max(all.findLastIndex((o) => o.free !== free), all.findLastIndex((o, i) => i + 1 < all.length && all[i + 1].wall - o.wall > rest)) + 1), end = s.bars * s.bar;
    const base = free ? Math.round(list[0].t / CELL) * CELL : 0, home = free ? Math.floor(this.e.now.tick / s.bar) * s.bar : 0, seen = new Set(), out = [];
    for (const o of list) { const t0 = o.exact ? o.t : Math.round(o.t / CELL) * CELL, t = mod(t0 - base + home, end), dur = o.exact ? o.dur : Math.max(CELL / 2, Math.min(s.bar, Math.round((o.dur || this.#at().t - o.t) / (CELL / 2)) * (CELL / 2))), k = `${o.q.i} ${t} ${o.q.p.drum ? '' : o.p}`; if (seen.has(k)) continue; seen.add(k); out.push({ q: o.q, start: t, dur: Math.min(dur, end - t), pitch: o.p, vel: o.vel }); }
    return out;
  }
  forget() { this.log.length = this.rings.length = 0; }
}
