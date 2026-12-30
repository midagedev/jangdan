// 발밑 동네 = 악기. 마천루마다 제 동네가 있고, 동네는 그 갈래의 악기 수만큼 구역으로 나뉜다. 먼 동네는 곡의 구간이다.
// 상자마다 색을 고치지 않는다. 악기마다의 값(높이, 지난 음, 크기)을 작은 텍스처 한 장으로 넘기면 셰이더가 켠다.
import { Meter } from './vu.js';
import * as T from './lib/three.module.js';
import { U } from './look.js';
export const SLOTS = 10, FAR = 780; const W = 64, clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
/** 땅의 한 자리가 어느 마천루의 동네인가. 마천루 앞마당이 악기의 구역이고, 뒤(side 1)는 조용한 동네, 강 건너(t -1)는 곡의 구간이다. */
export function district(x, z, spots, tall) {
  const n = Math.max(60, -z), az = x / n, reach = tall ? 0.36 : 1.02; if (-z > FAR) return { t: -1, side: 0, a: clamp(az / reach / 2 + 0.5), d: 0 };
  const c = spots.map((s) => s.x / -s.z); let t = 0; for (let i = 1; i < 5; i++) if (az > (c[i - 1] + c[i]) / 2) t = i;
  const lo = t ? (c[t - 1] + c[t]) / 2 : c[0] - (c[1] - c[0]) * 0.5, hi = t < 4 ? (c[t] + c[t + 1]) / 2 : c[4] + (c[4] - c[3]) * 0.5, z0 = tall ? 196 : 222, z1 = -spots[t].z + 6;
  return { t, seen: n >= z0 && az >= lo && az <= hi, side: n > z1 ? 1 : 0, a: clamp((az - lo) / (hi - lo), 0, 0.999), d: clamp((1 / z0 - 1 / n) / (1 / z0 - 1 / z1), 0, 0.999) };
}
/** 구역 나누기: 앞마당을 cols 줄로, 모자란 마지막 줄은 넓게 */
export const cut = (a, d, N, cols) => { const c = Math.min(cols, N), rows = Math.ceil(N / c), r = Math.min(Math.floor(d * rows), rows - 1), last = r === rows - 1 ? N - r * c : c; return r * c + Math.min(last - 1, Math.floor(a * last)); };
const KICK = /kick|tap/, WAVE = /bass|sub|boom|tom|growl|grr/, HAT = /hat|shaker|ride|metal|clave|cow|bell|conga/, HIT = /clap|snare|snap|rim|crash|fill|shout|stab|chop|zap/, HOLD = /pad|strings|bows|cello|wall|choir|bed|bloom|haze|swell|rise|air|crackle|rain|far|radio|climb/;
export class Life {
  constructor(spots, tall, blocks) {
    this.spots = spots; this.tall = tall; this.sides = tall ? 2 : 3; this.blocks = blocks; this.data = new Float32Array(W * 4 * 4); this.tex = new T.DataTexture(this.data, W, 4, T.RGBAFormat, T.FloatType); this.tex.needsUpdate = true;
    U.uLife.value = this.tex; U.uSides.value = this.sides; this.slots = []; this.rise = [1, 1, 1, 1, 1]; this.to = [1, 1, 1, 1, 1]; this.at = [0, 0, 0, 0, 0]; this.solo = null; this.dim = 0; this.song = null; this.full = []; this.peak = []; this.energy = 0;
  }
  slotOf(x, z) { const q = district(x, z, this.spots, this.tall); if (q.t < 0) return { far: q.a }; const N = U.uCount.value[q.t]; if (!N || q.side) return null; const s = cut(q.a, q.d, N, this.sides); return this.slots.find((o) => o.t === q.t && o.s === s) ?? null; }
  /** 곡이 바뀌었다. groups[릴] = 파트 번호들 */
  read(song, groups, full) {
    this.song = song; this.full = full; const bars = song.bars, count = (p) => new Set(song.parts[p].notes.map((n) => n[0])).size / bars; this.slots = [];
    const most = Math.max(1, ...song.parts.map((_, p) => count(p)));
    groups.slice(0, 4).forEach((list, t) => {
      // 같은 음을 겹쳐 치는 층(layer)은 한 악기다
      const sig = (p) => song.parts[p].notes.map((n) => n[0]).join(), same = new Map(); for (const p of list) if (song.parts[p].notes.length) { const k = sig(p); same.has(k) ? same.get(k).push(p) : same.set(k, [p]); }
      const parts = [...same.values()].map((x) => x[0]).sort((a, b) => (KICK.test(song.parts[b].name) - KICK.test(song.parts[a].name)) || count(b) - count(a)).slice(0, SLOTS); U.uCount.value[t] = parts.length;
      parts.forEach((p, s) => { const q = song.parts[p], notes = q.notes, tones = notes.map((n) => n[2]), lo = tones.reduce((a, x) => Math.min(a, x), 200), hi = tones.reduce((a, x) => Math.max(a, x), 0), name = q.name, kind = KICK.test(name) || WAVE.test(name) ? 2 : HOLD.test(name) ? 3 : HIT.test(name) ? 4 : HAT.test(name) || q.drum ? 1 : 0;
        const mine = this.blocks.filter((b) => b.seen && b.t === t && this.#at(b, parts.length) === s), mid = mine.length ? mine.reduce((a, b) => [a[0] + b.x / mine.length, a[1] + b.z / mine.length], [0, 0]) : [this.spots[t].x, this.spots[t].z - 60];
        this.slots.push({ t, s, p, ps: same.get(sig(p)), name, kind, form: KICK.test(name) ? 'kick' : ['tune', 'hat', 'bass', 'pad', 'hit'][kind], on: Float64Array.from(notes, (n) => n[0]), notes, lo, hi, x: mid[0], z: mid[1], h: 0.74 + 0.62 * Math.sqrt(count(p) / most), k: -1, last: [-99, 0.5, 0], prev: [-99, 0.5, 0], seed: 0 }); });
    });
    U.uCount.value[4] = 0; this.solo = null; this.peak = song.parts.map(() => 0.05); this.tick = -1;
    // 먼 도시: 구간의 띠. 드롭은 높은 도심이다.
    this.bins = Array.from({ length: W }, (_, j) => { const b = ((j + 0.5) / W) * bars; return song.sections.findIndex((s) => b >= s.start && b < s.start + s.bars); });
  }
  #at(b, N) { return cut(b.a, b.d, N, this.sides); }
  /** 뽑는 릴의 동네는 가라앉고, 도는 동안 새 높이로 다시 지어진다. */
  raze(t) { this.to[t] = 0; this.at[t] = 1e9; } build(t, at) { if (this.at[t] > 1e8) this.at[t] = at; }
  update(dt, t, tick, { playing = true, dark = [], loud = null } = {}) {
    const D = this.data, s = this.song; for (let i = 0; i < 5; i++) { if (t >= this.at[i]) this.to[i] = 1; U.uGrow.value[i] = this.rise[i]; this.rise[i] += (this.to[i] - this.rise[i]) * Math.min(1, dt * (this.to[i] ? 2.4 : 7)); } this.dim += ((this.solo ? 1 : 0) - this.dim) * Math.min(1, dt * 7); U.uSolo.value.set(!this.solo ? -1 : this.solo.whole ? 100 + this.solo.t : this.solo.t * SLOTS + this.solo.s, this.dim);
    if (!s) { for (let j = 0; j < W; j++) { D[j * 4] = 0.8; D[(W * 3 + j) * 4] = 0.7; } this.tex.needsUpdate = true; return; }
    const jump = tick < this.tick - 1 || tick > this.tick + s.bar; this.tick = tick;
    for (const o of this.slots) {
      const i = o.t * SLOTS + o.s, on = o.on; let k = jump ? -1 : o.k; if (jump) { let a = 0, b = on.length; while (a < b) { const m = (a + b) >> 1; on[m] <= tick ? (a = m + 1) : (b = m); } k = a - 1; o.last = [-99, 0.5, 0]; } else while (k + 1 < on.length && on[k + 1] <= tick) k++;
      if (k !== o.k && !jump && playing && !dark[o.t]) { const n = o.notes[k]; if (n) { o.prev = o.last; o.last = [t, (n[2] - o.lo + 0.5) / (o.hi - o.lo + 1), 0.45 + 0.55 * n[3]]; o.seed++; } } o.k = k;
      let level = 0; if (o.kind === 3 && !dark[o.t] && playing) { if (loud) { const v = loud(o.p); this.peak[o.p] = Math.max(this.peak[o.p] * 0.9995, v); level = v / this.peak[o.p]; } else { const n = o.notes[k]; level = n && tick < n[0] + n[1] ? 0.8 : 0; } } o.level = (o.level ?? 0) + (level - (o.level ?? 0)) * Math.min(1, dt * 9);
      const r0 = i * 4, r1 = (W + i) * 4, r2 = (W * 2 + i) * 4; D[r0] = o.h; D[r0 + 1] = o.kind; D[r0 + 2] = o.level; D[r1] = Math.min(9, t - o.last[0]); D[r1 + 1] = o.last[1]; D[r1 + 2] = Math.min(9, t - o.prev[0]); D[r1 + 3] = o.prev[1]; D[r2] = o.last[2]; D[r2 + 1] = o.seed % 997; D[r2 + 2] = o.prev[2]; D[r0 + 3] = this.vu && loud && playing && !dark[o.t] ? (o.meter ??= new Meter()).step(dt, loud(o.p)) : 0;
    }
    const bar = tick / s.bar, u = bar / s.bars; for (let j = 0; j < W; j++) { const k = this.bins[j], q = s.sections[k], full = this.drop(k) ? 1 : Math.min(0.72, this.full[k] ?? 0.5), here = q && bar >= q.start && bar < q.start + q.bars, o = (W * 3 + j) * 4, want = 0.45 + 2.3 * full * full; D[o] += (want - D[o]) * Math.min(1, dt * 1.6); D[o + 1] = dark.every(Boolean) ? 0 : here ? ((j + 0.5) / W <= u ? 1 : 0.62) : (j + 0.5) / W < u ? 0.42 : 0.07; }
    U.uCalm.value = 0.35 + 0.45 * (this.full[s.sections.findIndex((x) => bar >= x.start && bar < x.start + x.bars)] ?? 0.5); this.tex.needsUpdate = true;
  }
  /** 드롭인가: 이름으로 알고, 이름이 없으면 바쁨으로 안다. */
  drop(k) { const s = this.song.sections[k]; return !!s && (/peak|drop|chorus|burst/i.test(s.name) || (!this.song.sections.some((x) => /peak|drop|chorus|burst/i.test(x.name)) && (this.full[k] ?? 0) > 0.86)); }
  section(tick) { const b = tick / this.song.bar, k = this.song.sections.findIndex((x) => b >= x.start && b < x.start + x.bars); return k < 0 ? 0 : k; }
}
/** 셰이더: 이 집의 악기와 지금의 빛. */
export const GLOW = /* glsl */`
uniform highp sampler2D uLife; uniform float uSides, uCalm; uniform float uCount[5], uGrow[5];
int slotOf(vec4 b, out vec2 v){ int t = int(mod(b.x, 8.0)); float N = uCount[t], c = min(uSides, N), rows = ceil(N / c), r = min(floor(b.z * rows), rows - 1.0), last = r > rows - 1.5 ? N - r * c : c, k = min(last - 1.0, floor(b.y * last)); v = vec2(clamp(b.y * last - k, 0.0, 1.0), clamp(b.z * rows - r, 0.0, 1.0)); return t * ${SLOTS} + int(r * c + k); }
float hz(float x){ return fract(sin(x * 91.7) * 4375.85); }
// 돌려주는 값: x 높이, y 빛, z 지붕까지 켜지는가, w 다른 악기만 들을 때 어두워지는 정도
vec4 glow(vec4 b, float seed){
  if(b.x < -0.5){ vec4 s = texelFetch(uLife, ivec2(int(clamp(b.y, 0.0, 0.999) * ${W}.0), 3), 0); return vec4(s.x, s.y, step(0.9, s.y) * 0.35, 1.0 - uSolo.y * 0.55); }
  int t = int(mod(b.x, 8.0)); if(b.x > 7.5 || uCount[t] < 0.5) return vec4(0.8 * uGrow[t], uCalm * 0.12, 0.0, 1.0 - uSolo.y * 0.72);
  vec2 v; int i = slotOf(b, v); vec4 p = texelFetch(uLife, ivec2(i, 0), 0), q = texelFetch(uLife, ivec2(i, 1), 0), r = texelFetch(uLife, ivec2(i, 2), 0); float e = 0.0, top = 0.0;
  if(p.y < 0.5){ float n = 0.15, at = ceil(uCount[t] / min(uSides, uCount[t])) < 1.5 ? v.y : v.x; e = max(step(abs(at - 0.08 - q.y * 0.84), n) * exp(-q.x * 1.8) * r.x, step(abs(at - 0.08 - q.w * 0.84), n) * exp(-q.z * 2.4) * r.z); top = 1.0; }          // 가락: 음높이가 자리다. 높은 음은 화면 위쪽 지붕
  else if(p.y < 1.5){ e = step(hz(seed * 13.0 + floor(b.w * 97.0) + r.y * 0.37), 0.42) * exp(-q.x * 6.0) * r.x; }                                                                  // 하이햇: 작은 집들이 잘게
  else if(p.y < 2.5){ float d = length(vec2(v.x - 0.5, v.y - 1.0)) , w = q.x * 2.1; e = step(d, w) * smoothstep(w - 0.55, w - 0.1, d) * exp(-q.x * 1.5) * r.x * 1.3; top = 0.7; }     // 킥과 베이스: 땅에서 번지는 물결
  else if(p.y < 3.5){ e = p.z * (0.45 + 0.35 * hz(floor(b.w * 61.0))); }                                                                                                               // 길게 끄는 소리: 구역이 차오른다
  else { e = step(0.42, hz(floor(b.w * 97.0) + r.y * 0.71)) * exp(-q.x * 4.2) * r.x; top = 0.45; }                                                                                     // 치는 소리: 블록이 한꺼번에
  // 치는 순간 구역 전체가 한 번 환해졌다가 곧 가라앉는다. 하이햇은 너무 잦아 빼 둔다
  if(p.y < 0.5) e = max(e, exp(-q.x * 3.6) * (0.4 + 0.6 * r.x) * 0.66); else if(p.y > 1.5 && p.y < 2.5) e = max(e, exp(-q.x * 4.6) * (0.5 + 0.5 * r.x) * 1.15); else if(p.y > 3.5) e = max(e, exp(-q.x * 5.0) * (0.5 + 0.5 * r.x) * 1.0);
  float me = uSolo.x > 99.0 ? 1.0 - step(0.5, abs(float(t) - uSolo.x + 100.0)) : 1.0 - step(0.5, abs(float(i) - uSolo.x)); if(uSolo.x < 99.0) e = max(e, 0.30 * me * uSolo.y); return vec4(p.x * uGrow[t], min(e, 1.0), top, 1.0 - uSolo.y * 0.80 * (1.0 - me));
}`;
