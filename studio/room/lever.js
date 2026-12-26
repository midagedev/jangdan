// 드롭 레버. 누르는 동안만 걸리고 끈 만큼 깊다. 놓으면 다음 마디 첫 박까지 떨며 버티다가 한꺼번에 터진다.
import * as T from '../lib/three.module.js';
import { Kit, Stamp, at, block, slab, rod, ball, spin, flat } from './kit.js';
import { sheet, picture, text, wash, box as frame, LABEL } from './hand.js';
import { cel } from './ink.js';

const SEAT = [3.5, 0, 8.7], PIVOT = 1.15, LONG = 6.1, REST = -0.2, FULL = 0.72, KEYS = ['lp', 'res', 'hp', 'rep', 'vol'];
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), M4 = T.Matrix4, tmp = new M4(), tilt = new M4(), hop = new M4();
/** 깊이마다 박을 몇 칸으로 쪼개나. 경계에서 떨지 않게 지금 값을 조금 봐준다. */
const CUTS = [[0.2, 0], [0.42, 4], [0.64, 2], [0.86, 1], [9, 0.5]];
const cut = (d, was) => { for (const [to, n] of CUTS) if (d < to + (n === was ? 0.03 : 0)) return n; return 0.5; };

export class Lever {
  /** pull: 지금 걸린 깊이, burst: 터진 직후 1에서 0으로, heat: 터진 뒤 그 구간에 남는 열기. */
  pull = 0; burst = 0; heat = 0; state = 'rest'; depth = 0; angle = REST; spin = 0; deepest = 0; onBurst = null; onCut = null; count = 0;
  constructor(scene, mind) {
    this.M = mind; this.e = mind.e; const base = at(...SEAT), k = new Kit(), put = (g, m, o) => k.add(g, tmp.multiplyMatrices(base, m).clone(), o), iron = { color: '#3b4140', size: 1.1 };
    put(block(2.7, 0.34, 3.4, 0.08), at(0, 0.17, 0), { color: '#30363a', size: 1.4 });
    const arc = [[-1.35, 0.3]]; for (let i = 0; i <= 12; i++) { const a = -0.95 + i / 12 * 1.9; arc.push([Math.sin(a) * 1.62, PIVOT + Math.cos(a) * 1.25]); } arc.push([1.35, 0.3]);
    for (const s of [-1, 1]) put(slab(arc, 0.24, 0.04), at(s * 0.48, 0, 0), { ...iron, color: '#49514e' }); put(rod(0.3, 0.3, 1.5, 16), at(0, PIVOT, 0, 0, 0, Math.PI / 2), { color: '#a9a08a', size: 0.7 });
    put(block(2.3, 0.86, 0.2, 0.06), at(0, 0.74, 1.62, -0.32), { color: '#7a3a22', size: 1 }); k.bake(this.#group(scene));
    const [c, g] = sheet(330, 118); g.fillStyle = '#e4d3a4'; g.fillRect(0, 0, 330, 118); wash(g, 0, 0, 330, 118, ['#ffffff', '#b98a4a'], 14, 90, 0.07, 0.4); frame(g, 6, 6, 318, 106, 4, '#2a1c14'); text(g, 'DROP', 165, 63, 82, '#3a2016', { font: LABEL });
    const pk = new Kit(); pk.add(flat(1.95, 0.7), tmp.multiplyMatrices(base, at(0, 0.755, 1.735, -0.32)).clone(), { color: '#ffffff', uv: 'own', size: 0.5 }); const plate = pk.bake(new T.Group(), { casts: false, material: cel({ map: picture(c) }) }); scene.add(plate);
    // 팔: 받침점을 가운데로 돈다
    const a = new Kit(), arm = (geo, m, o) => a.add(geo, m, o); arm(block(0.34, 3.5, 0.52, 0.07), at(0, 1.5, 0), { color: '#7e8580', size: 0.9 }); arm(block(0.46, 1.9, 0.64, 0.1), at(0, 4.0, 0), { color: '#c4502e', size: 1 }); arm(block(0.5, 0.24, 0.68, 0.04), at(0, 3.0, 0), { color: '#efe0b4', size: 0.5 }); arm(rod(0.2, 0.26, 0.7, 14), at(0, 5.2, 0), { color: '#8a8f88', size: 0.6 });
    this.arm = this.#group(scene); this.arm.matrixAutoUpdate = false; a.bake(this.arm);
    const knob = new Kit(); knob.add(ball(0.78, 24), at(0, 0, 0, 0, 0, 0, 1, 0.92, 1), { color: '#ffffff', size: 1.5 }); knob.add(spin([[0.4, -0.86], [0.46, -0.7], [0.4, -0.56]], 20), null, { color: '#d8cba6', size: 0.6 }); this.knob = new Stamp(scene, knob.shape(), 1); this.knob.add(new M4(), '#cf5630');
    const lampKit = new Kit(); lampKit.add(spin([[0.2, 0], [0.2, 0.06], [0.12, 0.14], [0, 0.16]], 16), at(0, 0, 0, Math.PI / 2), { color: '#ffffff', size: 0.4 }); this.lamps = new Stamp(scene, lampKit.shape(), 4, { casts: false }); for (let i = 0; i < 4; i++) this.lamps.add(tmp.multiplyMatrices(base, at(-0.96 + i * 0.64, 1.36, 1.44, -0.32)).clone(), '#4a2c22');
    // 이름표와 쪽지가 손잡이처럼 다룰 수 있게 같은 꼴을 갖춘다.
    this.world = new M4(); this.c = { kind: 'lever', id: 'lever', x: 0, y: 0, hw: 0.8, hh: 0.8, plane: 0, m: { key: 'lever', planes: [this.world] }, name: () => 'Drop lever', held: () => this.state !== 'rest', text: () => this.word() }; this.balls = [new T.Sphere(new T.Vector3(), 1.3), new T.Sphere(new T.Vector3(), 1.0)]; this.#pose(0);
  }
  #group(s) { const g = new T.Group(); s.add(g); return g; }
  word() { if (this.state === 'fall') return this.count > 0 ? `Drop in ${this.count}` : 'Here it comes'; if (this.state === 'held') return this.depth < 0.2 ? 'Pull down' : this.depth < 0.86 ? 'Deeper…' : 'Let go!'; return 'Hold and pull'; }
  // ── 손 ──
  /** 잡는다. auto면 자판이라, 누르고 있는 동안 저절로 깊어진다. */
  press(auto = false) { if (!this.M.song || this.state === 'held') return; this.state = 'held'; this.auto = auto; this.t0 = performance.now(); this.want = auto ? 0.2 : 0.1; this.deepest = 0; this.keep ??= Object.fromEntries(KEYS.map((k) => [k, this.e.held(-1, k) ? this.e.now.mix[k] : null])); }
  /** 끈 거리(점). */
  drag(px) { if (this.state === 'held' && !this.auto) this.want = clamp(0.1 + px / (innerHeight * 0.27)); }
  release() {
    if (this.state !== 'held') return; const s = this.M.song; if (this.deepest < 0.18) { this.#loose(); this.state = 'rest'; return; }
    this.state = 'fall'; this.from = this.#tick(); this.due = (Math.floor(this.from / s.bar) + 1) * s.bar; this.latest = performance.now() + s.bar / 960 * 60000 / s.tempo * 1.4; this.go = null;
    if (!this.e.playing) { this.due = 0; this.go = this.#peak(0); return; }
    // 이미 꽉 찬 자리면 그대로 터뜨리고, 비어 있는 자리면 다음 드롭으로 뛴다.
    const next = this.due / s.bar, then = this.M.energy[Math.min(s.bars - 1, next)] ?? 0;
    if (!this.M.around && this.deepest > 0.6 && then < 0.72 && !this.#starts(next)) { this.go = this.#peak(next); if (this.go) this.M.goSection(s.sections.indexOf(this.go)); }
  }
  drop() { this.#loose(); this.state = 'rest'; this.want = 0; }
  #starts(bar) { const M = this.M, i = M.song.sections.findIndex((x) => x.start === bar); return i >= 0 && this.#power(M.song.sections[i]) >= 0.72; }
  #power(x) { const e = this.M.energy; let a = 0; for (let b = x.start; b < x.start + x.bars; b++) a += e[b] ?? 0; return a / Math.max(1, x.bars); }
  /** 이 마디 뒤에서 처음 만나는 꽉 찬 구간. 없으면 곡에서 가장 꽉 찬 구간. */
  #peak(bar) { const S = this.M.song.sections, full = S.filter((x) => this.#power(x) >= 0.78), top = S.reduce((a, b) => (this.#power(b) > this.#power(a) ? b : a), S[0]); return full.find((x) => x.start >= bar) ?? full.at(-1) ?? top; }
  /** 소리 실이 지금 막 내고 있는 자리. */
  #tick() { const s = this.M.song, n = this.e.now; return n.tick + (n.playing ? Math.min(0.05, performance.now() / 1000 - (this.M.refAt ?? 0)) * s.tempo * 16 : 0); }
  #loose() { for (const k of KEYS) { const was = this.keep?.[k]; if (was !== null && was !== undefined) this.e.turn(-1, k, was); else if (this.e.held(-1, k)) this.e.free(-1, k); } this.keep = null; this.rep = 0; this.depth = 0; }
  #boom() { const go = this.go; this.#loose(); this.state = 'rest'; this.want = 0; this.spin = -9; this.pull = 0; this.burst = 1; this.heat = 1; this.hotFrom = this.M.bar; if (!this.e.playing && go) { this.e.go(go.start * this.M.song.bar); this.e.play(); } navigator.vibrate?.([40, 30, 90]); this.onBurst?.(go); }
  // ── 매 순간 ──
  update(dt, wall, still) {
    const M = this.M, s = M.song; this.burst *= Math.exp(-dt * 1.9); if (this.burst < 0.004) this.burst = 0;
    if (s && this.state !== 'rest') {
      const bar = s.bar / 960 * 60 / s.tempo; if (this.state === 'held' && this.auto) this.want = clamp(0.2 + (performance.now() - this.t0) / 1000 / (bar * 1.25));
      if (this.state === 'fall') { this.want = Math.min(1, Math.max(this.want, 0.5) + dt / bar * 0.5); const t = this.#tick(), left = this.due - t; this.count = Math.ceil(left / 960); if (left <= s.tempo * 16 * 0.028 || t < this.from - 60 || performance.now() > this.latest) this.#boom(); }
      if (this.state !== 'rest') { this.depth += (this.want - this.depth) * Math.min(1, dt * 14); this.deepest = Math.max(this.deepest, this.depth); this.#twist(this.depth, s); }
    }
    this.pull += ((this.state === 'rest' ? 0 : this.depth) - this.pull) * Math.min(1, dt * 12); if (this.pull < 0.003 && this.state === 'rest') this.pull = 0;
    // 열기는 터진 구간이 끝나 한산해지면 식는다.
    if (this.heat > 0) { const cold = !M.playing || (M.want ?? 0) < 0.55 || Math.abs(M.bar - this.hotFrom) > 32; this.heat = Math.max(0, this.heat - dt * (cold ? 0.5 : 0)); }
    this.#pose(dt, wall, still);
  }
  #twist(d, s) {
    const e = this.e, n = cut(d, this.rep ?? 0); if (n !== this.rep) { this.rep = n; if (n) { e.turn(-1, 'rep', n); this.jolt = 1; navigator.vibrate?.(12); this.onCut?.(n); } else e.free(-1, 'rep'); }
    const beat = e.now.tick / (240 * (n || 8)), wob = Math.sin(beat * Math.PI * 2) * 0.55 * clamp(d * 1.4 - 0.2), lp = 20000 * (430 / 20000) ** clamp(d ** 0.62) * 2 ** wob;
    e.turn(-1, 'lp', clamp(lp, 200, 20000)); e.turn(-1, 'res', 0.12 + 0.55 * d); e.turn(-1, 'hp', d < 0.45 ? 20 : 20 * 11 ** ((d - 0.45) / 0.55));
    // 터지기 바로 앞의 숨: 마지막 한 칸을 비운다.
    if (this.state === 'fall' && e.playing) { const left = this.due - this.#tick(); if (left < 260 && this.deepest > 0.6) e.turn(-1, 'vol', -60); }
  }
  #pose(dt, wall = 0, still = false) {
    const goal = REST + (FULL - REST) * (this.state === 'rest' ? 0 : this.depth); if (this.state === 'rest' && !still) { this.spin += ((goal - this.angle) * 210 - this.spin * 11) * Math.min(dt, 0.03); this.angle += this.spin * Math.min(dt, 0.03); if (this.angle < REST - 0.34) { this.angle = REST - 0.34; this.spin *= -0.4; } } else { this.spin = 0; this.angle += (goal - this.angle) * Math.min(1, dt * 22); }
    this.jolt = (this.jolt ?? 0) * Math.exp(-dt * 14); const shake = still ? 0 : (this.state === 'fall' ? 0.02 : 0.009 * this.pull) * Math.sin(wall * 71) + 0.03 * this.jolt * Math.sin(wall * 90), base = at(SEAT[0], PIVOT, SEAT[2]);
    tilt.multiplyMatrices(base, at(0, 0, 0, this.angle + shake, 0, 0)); this.arm.matrix.copy(tilt); this.arm.matrixWorldNeedsUpdate = true; tmp.multiplyMatrices(tilt, at(0, LONG, 0)); this.knob.put(0, tmp); const g = this.pull, b = this.state === 'fall' && !still ? 0.5 + 0.5 * Math.sin(wall * 26) : 0; this.knob.tone(0, 0.81 + 0.19 * g, 0.34 + 0.2 * g + 0.2 * b, 0.19 + 0.06 * g + 0.14 * b, Math.min(1, 0.1 + g * 0.8 + this.burst));
    const p = this.balls[0].center.setFromMatrixPosition(tmp); this.world.makeTranslation(p.x, p.y, p.z); this.balls[1].center.setFromMatrixPosition(hop.multiplyMatrices(tilt, at(0, LONG - 1.7, 0)));
    for (let i = 0; i < 4; i++) { const on = this.state !== 'rest' && this.rep && this.rep <= [4, 2, 1, 0.5][i] ? 1 : this.burst > 0.3 ? 1 : 0; this.lamps.tone(i, 0.29 + 0.71 * on, 0.17 + 0.5 * on, 0.13 + 0.15 * on, on); }
  }
}
