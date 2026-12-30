// 3D 도시 슬롯머신의 그림. 상태는 모두 step(dt)로만 움직인다: 정지 그림, 영상, 놀이가 같은 코드다.
import * as T from './lib/three.module.js';
import { Painter, NIGHT } from './ink.js';
import { brushes } from './hand.js';
import { Meter, LIFT, PEAK } from './vu.js';
import { U, G, paint, raw, LOOK } from './look.js';
import { town } from './town.js';
import { towers, NAMES } from './towers.js';
import { ledge } from './ledge.js';
import { Life } from './life.js';
import { sky } from './sky.js';
import { vary } from './vary.js';
import { flight, bridge, span, smooth } from './drone.js';
import { lots, facing, world } from './lots.js';
const clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x)), D2R = Math.PI / 180;
export { NAMES };
const tones = () => [...U.uSky.value, U.uEarth.value, ...U.uFace.value, ...U.uLight.value, ...U.uWarm.value];
// 장르마다 도시의 높이와 비의 양
const MOOD = { house: [1, 1], lofi: [0.62, 1], synthwave: [1.25, 0], futurebass: [1.1, 0], dubstep: [1.45, 0.7], trance: [1.3, 0], vocaloid: [1.05, 0], chiptune: [0.7, 0], dnb: [1.35, 1], trap: [0.9, 0.35], techno: [1.5, 0.5], ambient: [0.5, 0.25], electronica: [0.75, 0], twostep: [1.1, 0.2], aria: [0.85, 0], vesper: [0.7, 0] };
export class City {
  constructor(canvas, { genre = 'house', still = matchMedia('(prefers-reduced-motion: reduce)').matches } = {}) {
    this.p = new Painter(canvas); this.still = still; this.scene = new T.Scene(); NIGHT.uBrush.value = brushes(); paint(genre);
    this.cam = new T.PerspectiveCamera(56, 1, 0.5, 2600); this.p.eye.near = 0.5;
    this.t = 0; this.pull = 0; this.lean = 0; this.leanV = 0; this.soar = 0; this.soarV = 0; this.hot = 0; this.open = 0; this.wet = 1; this.shake = 0; this.busy = false; this.burstAt = -99; this.waves = Array.from({ length: 6 }, () => null); this.kick = 0; this.playing = true; this.tick = 0; this.focus = this.seen = null; this.near = 0; this.nearV = 0; this.sunk = 0; this.dead = false; this.weather = 1; this.live = null; this.dusk = 4; this.calm = 0; this.air = 0; this.aloft = false; this.still_ = 0; this.yaw = 0;
    const tall = innerWidth / innerHeight < 0.8; this.tall = tall;
    // 다섯 채의 폭과 층 높이. 자리와 방향은 격자가 정한다(lots.js).
    const put = tall ? [[27, 14.7], [28, 16.1], [26, 16.6], [28, 15.5], [27, 16.0]] : [[46, 14.6], [48, 16.2], [43, 16.8], [48, 15.4], [46, 16.1]];
    this.spots = put.map(([w, H], i) => { const b = lots(tall)[i], [x, z] = world(b.x, b.z), look = Math.atan2(-x, -z); return { x, z, w, H, r: w * 0.62, look, turn: facing(look), sign: tall ? w * 1.12 : w * 0.86 }; });
    this.town = town(this.scene, this.spots, tall); this.life = new Life(this.spots, tall, this.town.blocks); this.town.lay('start', genre, [], 0, true); this.sky = sky(this.scene, tall); this.fired = -1; this.lastFire = -9; this.tw = towers(this.scene, this.spots, still); this.sky.roof = (i) => { const a = this.tw.all[i]; return [a.x, (a.y ?? G + a.H * 16) + a.b.top * 0.4, a.z]; }; this.life.vu = !still; this.meters = Array.from({ length: 5 }, () => []); this.ledge = ledge(this.scene); U.uFrom.value.set(0, 0);
    this.resize();
  }
  resize() { const w = innerWidth, h = innerHeight; this.p.resize(w, h); this.cam.aspect = w / h; this.w = w; this.h = h; this.base = this.tall ? { fov: 70, pitch: -24, y: 0 } : { fov: 62, pitch: -22, y: 0 }; const s = this.tall ? 0.62 : 1; this.ledge.all.scale.setScalar(s * 0.36); this.ledge.cat.all.position.set(this.tall ? 2.35 : 6.4, 0.02, 0.1); this.ledge.cat.all.scale.setScalar(this.tall ? 0.50 : 0.66); }
  look(name) { paint(name); const [tall, wet] = MOOD[name] ?? [1, 1]; U.uTall.value = tall; if (!this.var) this.weather = wet; }
  /** 곡의 씨앗으로 도시를 다시 짓는다. 동네가 가라앉아 있는 동안(at) 갈아 끼운다. */
  vary(key, genre, at = this.t, now = false) { if (this.busy && !now) at = Math.max(at, this.darkAt + 0.95); const v = (this.var = vary(key, genre)); this.weather = v.air.rain; v.towers.forEach((q, i) => this.tw.shape(i, q, at + i * 0.04, now)); this.layAt = at; if (this.air > 0) this.stale = true; else this.way = null; this.key = key; this.townAt = now ? null : at; this.town.lay(key, genre, this.life.slots, at, now); if (now) this.#settle(1); return v; }
  #settle(x) { const a = this.var.air, f = (u, to) => (u.value += (to - u.value) * x); f(U.uSnow, a.snow); f(U.uOut, a.milky); f(U.uMist, a.mist); f(U.uMilky, a.milky); f(U.uAurora, a.aurora); f(U.uStar, Math.max(a.star, this.hush && !a.snow && !a.mist ? 0.75 : 0)); }
  /** 장르가 바뀔 때: 불이 다 꺼지면 색이 스르르 바뀐다. 탑은 제자리에서 돌 뿐이고, 낮은 동네만 새로 돋는다. */
  become(name) { this.next = name; this.nextAt = this.t + 1.0; }
  /** 구경: 마천루 { t, whole } 나 동네의 구역 앞으로 날아간다. null이면 창가로 돌아온다. */
  visit(o) { this.focus = o; if (o) { this.seen = o; this.since = this.t; } }
  // ── 연출 ──
  spin(list) { this.busy = true; list.forEach((i, n) => this.tw.spin(i, this.t, 0.52 + Math.abs(i - 2) * 0.05)); this.darkAt = this.t; this.waves.fill(null); }
  land(i, at, B) { this.tw.land(i, at, B); (this.due ??= []).push([at, i]); }
  /** 놀이에서: 하나가 멈춘 바로 그때 물결을 보낸다. */
  hit(i) { const s = this.spots[i]; this.waves[i] = { x: s.x, z: s.z, r: 6, a: 1 }; this.shake = 1; }
  burst(at) { this.burstAt = at; this.burst1 = false; }
  step(dt) {
    const t = (this.t += dt), live = this.playing, spring = (k, to, f, z = 1) => { this[k + 'V'] += ((to - this[k]) * f * f - this[k + 'V'] * 2 * f * z) * dt; this[k] += this[k + 'V'] * dt; };
    const tall0 = this.tall, [side, high, push, nod] = this.var?.rise ?? [1, 34, 10, 8.5], since = t - this.burstAt, up = since >= 0 && since < this.dusk;
    if (this.due) for (const d of this.due) if (!d[2] && t >= d[0]) { d[2] = 1; const s = this.spots[d[1]]; this.waves[d[1]] = { x: s.x, z: s.z, r: 6, a: 1 }; this.shake = 1; this.landed = d[1]; }
    if (up && !this.burst1) { this.burst1 = true; this.tw.flare(t); this.busy = false; this.waves[5] = { x: 0, z: -340, r: 6, a: 1.2 }; this.shake = 2.2; this.due = null; } if (!up && since < 0) this.burst1 = false;
    // 정전: 먼 곳에서 안으로
    if (this.busy) { const x = clamp((t - this.darkAt) / 0.95); if (!this.dead) U.uDark.value = 1500 * (1 - x) ** 1.7 - 20 * x; } else if (this.waves[5]?.r > 2400) { U.uDark.value = 1e5; this.waves.fill(null); this.dead = false; } else if (this.dead) U.uDark.value = -200; if (!this.busy && !this.dead) this.waves.forEach((w, i) => { if (i < 5 && w && w.r > 2400) this.waves[i] = null; });
    this.waves.forEach((w, i) => { const q = U.uWave.value[i]; if (!w) return q.set(0, 0, 0, 0); w.r += dt * (260 + w.r * 1.6); q.set(w.x, w.z, w.r, w.a * clamp(1.25 - w.r / 1500)); });
    const L0 = this.live, beat = (this.tick / 960) % 1; U.uBeat.value = live ? 1 - beat : 0; const b0 = this.spots[0]; U.uKick.value.set(b0.x, b0.z, 10 + beat * 330, 0); if (false) { this.kr = (this.kr ?? 999) + dt * 620; if (L0.kick > 0.12 && L0.kick > (this.kw ?? 0) * 1.35 + 0.02 && this.kr > 90) this.kr = 6; this.kw = L0.kick; U.uKick.value.z = 10 + this.kr; U.uKick.value.w = this.kr < 520 ? 0.85 * (1 - this.kr / 520) : 0; }
    U.uBass.value = live && !this.busy ? 0.35 + 0.65 * Math.max(0, 1 - ((beat + 0.5) % 1) * 1.6) : 0.2; U.uNote.value = Math.floor(this.tick / 240) % 1024; U.uNoteOn.value = live && !this.busy ? 1 : 0; U.uTime.value = t; U.uBass.value = 0.4; if (false) { U.uBass.value += (clamp(L0.bass * 2.6) - U.uBass.value) * 0.3; U.uNote.value = L0.note % 1024; U.uNoteOn.value = L0.noteOn; }
    if (this.var) { this.#settle(Math.min(1, dt * 1.6)); if (this.layAt !== null && t >= this.layAt) { this.layAt = null; U.uLay.value.fromArray(this.var.lay); } if (this.open < 0.01) U.uSun.value.set(this.var.sun[0] * (tall0 ? 0.35 : 1), this.var.sun[1], this.var.sun[2] * (tall0 ? 0.85 : 1)); this.tw.order = this.var.flare; }
    // 카메라: 쏠림, 솟구침, 흔들림
    spring('lean', this.busy ? (this.calm > 0.5 ? 0.16 : 1) : this.pull * 0.10, 3.2, 0.9); spring('soar', since >= 0 && since < 4 ? 1 : 0, since >= 0 && since < 4 ? 3.4 : 1.5, 0.86);
    this.hot += ((up ? 1 : 0) - this.hot) * Math.min(1, dt * (up ? 8 : 0.8)); if (this.busy) this.hot *= Math.exp(-dt * 3); U.uHot.value = this.hot; this.night = (this.night ?? 0) + ((this.busy && !this.due?.every((d) => d[2]) ? 1 : this.drop && !up ? 0.5 : this.var?.air.milky && !up ? 0.85 : 0) - (this.night ?? 0)) * Math.min(1, dt * 4); U.uNight.value = this.night; this.open += ((up ? 1 : 0) - this.open) * Math.min(1, dt * (up ? 3.0 : 1.5)); this.wet += ((up ? 0 : this.weather) - this.wet) * Math.min(1, dt * 2);
    this.shake *= Math.exp(-dt * 9);
    const b = this.base, m = this.still ? 0.25 : 1, L = this.lean * m, S = this.soar * m, sh = this.shake * m, c = this.cam, tall = this.tall;
    const bob = Math.sin(t * 0.31) * 0.25; c.position.set(Math.sin(t * 0.23) * 0.8 + L * 7, b.y + bob - L * 3 + S * high * 0.7 * (tall ? 1.2 : 1) + Math.sin(t * 83) * 0.35 * sh, -L * 12 + S * push * 0.55 * (!tall ? 1 : push > 0 ? 1.6 : 0.4)); const pan = since >= 0 && since < 9 ? Math.sin(Math.min(since, 9) * 0.30) * S * (tall ? 9 : 26) * side : 0; c.position.x += pan; c.fov = b.fov + L * 5 + S * 6;
    c.rotation.set((b.pitch - L * 1.5 + S * nod * 0.75) * D2R + Math.sin(t * 71) * 0.0035 * sh, Math.sin(t * 0.17) * 0.006 + pan * 0.0042, L * 3.0 * D2R + Math.sin(t * 59) * 0.002 * sh, 'YXZ'); c.updateProjectionMatrix(); c.updateMatrixWorld(true);
    // 창가에서도 구간을 따라 아주 천천히: 조용하면 옆으로 흐르고, 쌓이면 다가가 올려다보고, 드롭이면 물러나 하늘을 연다
    if (!this.still) { const s = this.life.song, k = s && live && !this.busy && !up ? this.life.section(this.tick) : -1, d = k >= 0 && this.life.drop(k), n = k >= 0 && this.life.drop((k + 1) % s.sections.length), q = k >= 0 ? (this.life.full[k] ?? 0.5) : 0.5, m1 = side >= 0 ? 1 : -1, w = Math.sin(t * 0.15) * m1, v = Math.sin(t * 0.11 + 1), X = k < 0 ? [0, 0, 0, 0, 0] : d ? [w * 34, 10 + 6 * v, 14, 3.4, 1.5] : n ? [w * 26, -8 + 5 * v, -22, 2.6, 0] : q < 0.55 ? [w * 46, -8 + 7 * v, -8, 0.4, 0] : [w * 40, 7 * v, -5, 0.8, 0], S0 = (this.sway ??= [0, 0, 0, 0, 0]), S1 = (this.swayV ??= [0, 0, 0, 0, 0]);
      if (tall && k >= 0) { X[2] += 38; X[1] *= 1.4; } // 세로는 옆이 좁다: 물러난 자리에서 앞뒤와 위아래로 더 움직인다
      for (let i = 0; i < 5; i++) { S1[i] += ((X[i] - S0[i]) * 0.16 - S1[i] * 0.8) * dt; S0[i] += S1[i] * dt; } const f = (1 - clamp(this.lean)) * (tall ? 0.55 : 1); c.position.x += S0[0] * f; c.position.y += S0[1] * (tall ? 1 : f); c.position.z += S0[2] * (tall ? 1 : f); c.rotation.x += S0[3] * D2R * (1 - this.lean); c.rotation.y += (this.pan = Math.atan(S0[0] * f / (tall ? 318 : 350))); this.slid = S0[0] * f; c.fov += S0[4]; c.updateProjectionMatrix(); c.updateMatrixWorld(true); }
    // 가라앉고 솟기
    if (this.next && t >= this.nextAt) { const was = tones().map((v) => v.clone()); this.look(this.next); this.next = null; this.fade = { was, to: tones().map((v) => v.clone()), x: 0 }; }
    if (this.fade) { const f = this.fade; f.x = Math.min(1, f.x + dt / 0.7); tones().forEach((v, i) => v.lerpVectors(f.was[i], f.to[i], f.x)); if (f.x === 1) this.fade = null; }
    { const q = this.townAt ?? -99, d = t - q; if (d > 1.4) this.townAt = null; this.sunk = d < -0.35 || d > 1.4 ? 0 : d < 0 ? smooth((d + 0.35) / 0.35) : 1 - smooth(d / 1.3); U.uRise.value = 1 - this.sunk; }
    spring('near', this.focus === null ? 0 : 1, this.focus === null ? 3.6 : 3.0, 0.95); const F = clamp(this.near);
    if (F > 0.0005 && this.seen) { const o = this.seen, a = this.tw.all[o.t], w = o.whole, x = w ? a.x : o.x, z = w ? a.z : o.z, yaw = Math.atan2(-x, -z) + (this.still ? 0 : Math.sin((t - this.since) * 0.17) * (w ? 0.16 : 0.24)), D = w ? 16 * a.H * (tall ? 1.16 : 1.10) : tall ? 92 : 104, y = w ? G + 16 * a.H * 0.60 : G + (tall ? 84 : 78), at = w ? G + 16 * a.H * 0.575 : G + 13;
      const e = this.eye ??= new T.PerspectiveCamera(); e.position.set(x + Math.sin(yaw) * D, y, z + Math.cos(yaw) * D); e.lookAt(x, at, z); c.position.lerp(e.position, F); c.quaternion.slerp(e.quaternion, F); c.fov += (52 - c.fov) * F; c.updateProjectionMatrix(); c.updateMatrixWorld(true); }
    this.#fly(dt, t);
    this.tw.all.forEach((a) => { a.now = live && !this.busy ? (this.tick / 240) % 16 : -1; if (this.busy && a.on) a.now = live ? (this.tick / 240) % 16 : -1; });
    const lf = this.life, quiet = lf.solo && lf.dim; this.tw.all.forEach((a, i) => { const h = a.mat.uniforms; h.uHush.value = quiet && lf.solo.t !== i ? lf.dim : 0; });
    lf.update(dt, t, this.tick, { playing: live, dark: this.tw.all.map((a) => !a.on), loud: this.loud ?? null }); this.#heaven(t);
    if (this.note && live && !this.busy && !this.drop && this.open < 0.02 && this.soar < 0.05 && !this.focus) { this.sky.fly(this.note); this.note = null; } this.sky.search(dt, t, this.filter ?? null, this.busy || this.hot > 0.05 || this.near > 0.05 || this.sky.ship.visible, this.still); this.sky.drift(dt, c, !this.busy && !this.focus && this.near < 0.05 && this.soar < 0.3 && this.open < 0.05);
    { const pulse = live && !this.busy && this.drop ? Math.max(0, 1 - ((this.tick / 960 / ((this.spb ?? 0.0005) * 960 < 0.35 ? 2 : 1)) % 1) * 1.5) ** 1.4 : 0; U.uBreath.value = pulse * (this.still ? 0.3 : 1) * (1 - this.hot); }
    // 들썩이기: levels = 릴마다 [크기, …]. 여럿이면 저마다 재어 평균한다
    { const lv = !this.still && live ? this.levels : null, amp = (this.amp = (this.amp ?? LIFT) + ((this.drop ? PEAK : LIFT) - (this.amp ?? LIFT)) * Math.min(1, dt * 6)); this.tw.all.forEach((a, i) => { const v = lv?.[i] ?? [], M = this.meters[i]; let e = 0; for (let k = 0; k < Math.max(v.length, M.length); k++) e += (M[k] ??= new Meter()).step(dt, v[k] ?? 0); a.vu = M.length && !this.still ? (e / M.length) * amp : 0; }); }
    this.tw.update(dt, t, live); this.sky.follow(t); this.town.update(dt, t, { open: this.open, wet: this.wet * (this.drop ? 0.3 : this.hush ? 0.35 : 1), solo: lf.dim, air: smooth(this.air), yaw: this.air > 0 ? this.yaw : 0 });
    this.ledge.update(dt, t, this.pull, { playing: live, tick: this.tick, power: this.busy ? 0.2 : 0.8 }, this.still);
    // 창가는 방에 붙어 있다: 카메라가 몸을 내밀면 아래로 빠진다.
    const e = this.ledge.all; e.position.set(0, 0, -3); e.rotation.x = 0; { const an = (b.pitch + (this.sway?.[3] ?? 0) * 0.75 * (1 - clamp(this.lean)) - (b.fov + (this.sway?.[4] ?? 0)) / 2 * (tall ? 0.93 : 1.0)) * D2R; const gone = Math.max(0, L - 0.06) * 5 + Math.max(0, S) * 9 + F * 9 + smooth(this.air) * 14 + (this.away = (this.away ?? 0) + ((this.busy ? 1 : 0) - (this.away ?? 0)) * Math.min(1, dt * (this.busy ? 1.6 : 1.2))) * 3.6; e.position.set(c.position.x * 0.98, c.position.y + Math.sin(an) * 3.6 - gone, c.position.z - Math.cos(an) * 3.6); { const g = (this.pan ?? 0) * 0.93, x = -(c.position.x - (this.slid ?? 0)) * 0.02, z = e.position.z - c.position.z; e.position.x = c.position.x + x * Math.cos(g) + z * Math.sin(g); e.position.z = c.position.z - x * Math.sin(g) + z * Math.cos(g); e.rotation.y = g; } e.visible = gone < 3.2; } 
    const u = this.p.u; u.uTick.value = Math.floor(t * 12) % 64; u.uBoil.value = (Math.floor(t * 4) % 3) * 0.31; u.uPull.value = 0; const k = since >= 0 ? clamp(1 - since / 0.8) : 0; u.uBurst.value = this.still ? k * 0.4 : k; u.uSnap.value = 0; 
  }
  /** 손길이 닿았다. 날고 있었으면 창가로 돌아오고 true */
  touch() { this.idle = 0; if (!this.aloft) return this.air > 0.02; this.aloft = false; return true; }
  /** 길을 짠다(7~20ms). 멈칫하지 않게 이륙하기 전 조용한 때에 한 번 */
  #plot() { const s = this.life.song, w = this.town.w; if (!s || !this.town.roof) return null; this.posts = this.tw.all.map((a) => ({ x: a.x, z: a.z, H: a.H, top: a.b.top + a.H * 16 * PEAK, rad: a.b.rad })); return flight({ key: this.key ?? 'x', spots: this.spots, tall: this.tall, posts: this.posts, sections: s.sections, bars: s.bars, spb: this.spb0(), full: this.life.full, drop: (k) => this.life.drop(k), roof: this.town.roof, river: [w.river[0], w.river[1], w.river[2], w.tilt] }); }
  /** 한 마디의 초 */
  spb0() { const s = this.life.song; return this.beat ? this.beat * (s.bar / 960) : (60 / s.tempo) * (s.bar / 960); }
  /** 가만 두면 난다: 12초 동안 손길이 없으면 다음 구간의 첫 박에 떠오르고, 손이 닿으면 1.2초에 돌아온다 */
  #fly(dt, t) {
    const s = this.life.song, c = this.cam, calm = s && this.playing && !this.busy && !this.dead && !this.focus && this.near < 0.02 && !this.still && this.mayFly !== false; this.idle = (this.idle ?? 0) + dt; if (t - this.burstAt < 0.1) this.idle = 0; if (this.busy && this.aloft) this.aloft = false;
    if (calm && !this.aloft && this.air === 0 && this.idle > 6 && !this.way && !this.tw.all.some((a) => a.to)) this.way = this.#plot();
    const sect = s ? this.life.section(this.tick) : -1; if (calm && this.way && !this.aloft && this.air === 0 && this.idle > 12 && sect !== this.flySect && this.flySect !== undefined) { this.aloft = true; const t0 = (this.tick / s.bar) * this.spb0(); this.br = bridge(this.posts, this.town.roof, (a) => this.way.at(t0 + a * 4.6), c.position).br; } this.flySect = sect;
    const was = this.air; this.air = clamp(this.air + (this.aloft ? dt / 4.6 : -dt / 1.25)); if (this.air === 0 && this.stale) { this.way = null; this.stale = false; } if (!this.way || (this.air === 0 && !this.aloft)) return; const bar = this.tick / s.bar, at = this.way.at(bar * this.spb0()); if (this.aloft || !this.hung) this.hung = at; const p = this.aloft ? at : this.hung; if (!this.aloft && was === 1) this.br = bridge(this.posts, this.town.roof, () => this.hung, c.position).br;
    const [e, dx, dy] = span(this.air, (this.br ??= [80, 0])), b0 = c.position; if (this.air < 1) b0.set(b0.x + (p.x - b0.x) * e + dx, b0.y + (p.y - b0.y) * e + dy, b0.z + (p.z - b0.z) * e); else b0.set(p.x, p.y, p.z);
    const E = (this.eul ??= new T.Euler(0, 0, 0, 'YXZ')), Q = (this.qua ??= new T.Quaternion()); this.yaw = p.yaw * e; E.set(p.pitch, p.yaw, p.roll, 'YXZ'); c.quaternion.slerp(Q.setFromEuler(E), e); c.fov += ((this.tall ? 72 : 64) - c.fov) * e; c.updateProjectionMatrix(); c.updateMatrixWorld(true);
  }
  /** 하늘: 드롭에서는 가락의 센 음마다 불꽃, 그 밖에서는 다음 구간까지 재는 비행기. 둘이 함께 나오지 않는다. */
  #heaven(t) {
    const L = this.life, s = L.song; this.drop = false; if (!s || this.busy || this.dead || !this.playing) { this.sky.update(t, this.cam, null, this.still); return; }
    const k = L.section(this.tick), q = s.sections[k], full = L.full[k] ?? 0, spb = this.spb ?? 60 / s.tempo / (s.bar / 4); this.drop = L.drop(k); this.hush = !this.drop && full < 0.55; if (k !== this.sect) { this.sect = k; if (U.uStar.value > 0.5 && !this.still) U.uMeteor.value = t + 0.4; } const on = !this.tw.all[2].ch.some((c) => c.mode === 1), o = L.lead ??= null;
    // 드롭이 1초 앞이면 꼬리를 쏘아 올린다
    { const nx = s.sections[k + 1], left = nx ? (nx.start * s.bar - this.tick) * spb : 9; if (nx && L.drop(k + 1) && !this.drop && left < 1.02 && left > 0.2 && this.volleyed !== k + 1 && this.open < 0.04 && !L.solo) { this.volleyed = k + 1; this.volley(t + left); } if (!nx || left > 3) this.volleyed = -1; }
    const lead = L.slots.filter((x) => x.t === 2 && x.kind === 0).sort((a, b) => a.s - b.s)[0];
    if (lead && on && !L.solo && !this.sky.ship.visible) { const ahead = this.tick + 1.02 / spb; if (this.fired > ahead + s.bar || this.fired < this.tick - s.bar) this.fired = this.tick; for (let i = 0; i < lead.on.length; i++) { const at = lead.on[i]; if (at <= this.fired) continue; if (at > ahead) break; this.fired = at; const n = lead.notes[i], when = t + (at - this.tick) * spb, sec = L.section(at), strong = n[3] >= 0.62 || at % (s.bar / 2) < 60; if (L.drop(sec) && strong && this.open < 0.04 && when - this.lastFire > (this.still ? 1.2 : 0.5)) { this.lastFire = when; const p = (n[2] - lead.lo + 0.5) / (lead.hi - lead.lo + 1), side = (Math.round(at / 240) * 0.618) % 1; const kind = p > 0.72 ? 2 : p < 0.25 ? 3 : i % 7 === 3 ? 4 : 0; this.sky.shoot(when, (side * 2 - 1) * 0.86, 0.35 + 0.65 * p, 120 + 70 * n[3], i, this.still ? 0 : kind);
      const bar = Math.round(at / s.bar), top = at % s.bar < 60 && !this.still; if (top && bar % 8 === 0) for (const x of [-0.8, 0, 0.8]) this.sky.shoot(when, x, 0.95, 210, 0, 1); if (top && bar % 4 === 0) for (let f = 0; f < 5; f++) this.sky.shoot(when, -0.9 + f * 0.45, 0, 160, f + bar, 5); } } }
    const far = (this.tick / s.bar - q.start) / q.bars; this.sky.update(t, this.cam, this.sky.ship.visible || this.drop || this.focus !== null || this.soar > 0.3 || q.bars < 2 ? null : clamp(far), this.still);
  }
  /** 다섯이 다 맞은 순간: 도시 뒤에서 크게. 차례와 크기는 도시마다 다르다. */
  finale(at) { // 여섯 초쯤의 불꽃 쇼. 박자에 맞춰 부채, 꽃, 고리가 이어지고 금빛 버들이 하늘을 덮으며 끝난다. 그림 넷 가운데 하나를 도시가 고른다
    const b = 60 / (this.life.song?.tempo ?? 120), q = (n) => at + n * (b > 0.55 ? b / 2 : b), s = this.var?.show ?? 0, W = this.tall ? 200 / 700 : 610 / 760, sun = this.var ? this.var.sun[0] * (this.tall ? 0.35 : 1) : 0.05;
    // 해와 겹쳐 터지면 해에서 빛살이 퍼지는 것처럼 보인다. 지붕의 부채만 빼고 모두 해의 양옆으로 비킨다.
    const clear = (x, z) => { const X = x * W, d = X - sun, m = (this.tall ? 0.13 : 0.17) + (z / 760) * (this.tall ? 0.45 : 0.75); if (Math.abs(d) >= m) return x; const edge = this.tall ? 0.30 : 0.86; let to = sun + (d < 0 ? -m : m); if (Math.abs(to) > edge) to = sun - (d < 0 ? -m : m); return to / W; };
    const go = (n, x, up, z, c, k) => this.sky.shoot(q(n), k === 5 ? x : clear(x, z), up, z, c + s, k);
    if (this.still) { go(0, -0.6, 0.8, 170, 1, 0); go(3, 0.6, 0.9, 170, 2, 1); this.lastFire = q(5); return; }
    go(0, -0.62, 0.72, 210, 1, 0); go(0, 0.62, 0.86, 220, 2, 0); for (let i = 0; i < 5; i++) go(0.25 + Math.abs(i - 2) * 0.12, -0.9 + i * 0.45, 0, 170, i, 5);
    const acts = [
      () => { go(1, -0.15, 1, 170, 3, 2); go(2, 0.92, 0.55, 180, 0, 3); go(2, -0.92, 0.55, 180, 1, 3); go(3, 0.28, 0.95, 200, 4, 4); go(4, -0.45, 0.6, 175, 2, 0); go(4.5, 0.5, 0.75, 175, 3, 0); go(5, 0, 1, 190, 1, 2); },
      () => { for (let i = 0; i < 7; i++) go(1 + i * 0.5, -0.9 + i * 0.3, 0.45 + 0.5 * Math.sin((i / 6) * Math.PI), 150, i, i % 2 ? 2 : 0); go(5, -0.5, 0.9, 190, 0, 4); go(5, 0.5, 0.9, 190, 0, 4); },
      () => { go(1, 0, 1, 260, 2, 0); go(2, -0.75, 0.8, 200, 0, 4); go(3, 0.75, 0.8, 200, 3, 4); go(4, -0.35, 0.7, 200, 1, 3); go(4, 0.35, 0.7, 200, 1, 3); go(5, 0, 1, 210, 4, 2); },
      () => { for (const [n, z] of [[1, 150], [2, 165], [3, 180], [4, 200]]) { go(n, -0.25 * n, 0.55 + 0.1 * n, z, n, n % 2 ? 2 : 0); go(n, 0.25 * n, 0.55 + 0.1 * n, z, n, n % 2 ? 2 : 0); } go(5, 0, 1, 210, 0, 4); },
    ][s % 4]; acts();
    go(6, -0.7, 0.9, 200, 2, 0); go(6, 0.7, 0.9, 200, 3, 0); for (let i = 0; i < 5; i++) go(8, -0.9 + i * 0.45, 0, 200, i + 1, 5); // 해가 지는 여덟째 박부터 밤하늘에 금빛 버들
    for (const [x, up, n] of [[-0.78, 0.8, 9], [0.78, 0.8, 9], [-0.32, 1.05, 9.5], [0.32, 1.05, 9.5]]) go(n, x, up, 240, 0, 1); go(10, 0, 1.15, 290, 0, 1); go(10, -0.55, 0.6, 175, 2, 4); go(10, 0.55, 0.6, 175, 2, 4);
    this.lastFire = q(9.5); }
  /** 드롭의 첫 박: 지붕마다 부채가 솟고 하늘에 큰 꽃 둘, 이어서 고리와 버들 */
  volley(at) { const s = Math.round(at) % 5, go = (d, x, up, z, c, k) => this.sky.shoot(at + d, x, up, z, c + s, k); if (this.still) return go(0, 0.6, 0.8, 170, 1, 0); for (let i = 0; i < 5; i++) go(0, -0.9 + i * 0.45, 0, 180, i, 5); go(0, -0.6, 0.8, 210, 1, 0); go(0, 0.6, 0.9, 210, 2, 0); go(0.4, 0, 1.05, 180, 3, 2); go(0.9, -0.85, 0.7, 190, 0, 4); go(0.9, 0.85, 0.7, 190, 0, 4); go(1.5, -0.35, 1, 220, 0, 1); go(1.5, 0.35, 1, 220, 0, 1); this.lastFire = at + 1.8; }
  /** 화면의 자리 → 구역이나 구간 */
  ground(x, y) { const r = new T.Raycaster(); r.setFromCamera(new T.Vector2((x / this.w) * 2 - 1, 1 - (y / this.h) * 2), this.cam); const p = r.ray.intersectPlane(new T.Plane(new T.Vector3(0, 1, 0), -(G + 8)), new T.Vector3()); return p && p.z > -1900 ? this.life.slotOf(p.x, p.z) : null; }
  spot(x, y, z) { const v = new T.Vector3(x, y, z).project(this.cam); return [(v.x + 1) / 2 * this.w, (1 - v.y) / 2 * this.h]; }
  draw() { this.p.draw(this.scene, this.cam, this.t); }
  /** 덩이의 화면 자리(누르기와 이름에 쓴다) */
  where(i, k = 0) { const a = this.tw.all[i], v = new T.Vector3(a.x, G + (16 - k) * a.H, a.z).project(this.cam); return [(v.x + 1) / 2 * this.w, (1 - v.y) / 2 * this.h]; }
}
City.prototype.wide = function (i) { const a = this.tw.all[i]; return (2.1 * a.R * this.h) / (2 * Math.tan((this.cam.fov / 2) * D2R)) / Math.hypot(a.x - this.cam.position.x, a.z - this.cam.position.z, 60); };
/** 단추의 화면 자리와 반지름 */
City.prototype.buttonAt = function () { const c = this.ledge.cap, e = this.ledge.all; e.updateMatrixWorld(true); const v = new T.Vector3(0, 0.75, 0).applyMatrix4(c.matrixWorld).project(this.cam), w = new T.Vector3(0.95, 0.75, 0).applyMatrix4(c.matrixWorld).project(this.cam); return [(v.x + 1) / 2 * this.w, (1 - v.y) / 2 * this.h, Math.abs(w.x - v.x) / 2 * this.w]; };
/** 고양이의 화면 자리: 가운데 x, 머리 위 y, 너비 */
City.prototype.catAt = function () { const b = (this.catBox ??= new T.Box3().setFromObject(this.ledge.cat.all).applyMatrix4(this.ledge.all.matrixWorld.clone().invert())), P = [b.min, b.max].flatMap((a) => [b.min, b.max].map((c) => new T.Vector3(a.x, c.y, (b.min.z + b.max.z) / 2).applyMatrix4(this.ledge.all.matrixWorld).project(this.cam))), xs = P.map((p) => (p.x + 1) / 2 * this.w), y = Math.min(...P.map((p) => (1 - p.y) / 2 * this.h)), x0 = Math.max(0, Math.min(...xs)), x1 = Math.min(this.w, Math.max(...xs)); return [(x0 + x1) / 2, y, Math.max(48, x1 - x0)]; };
