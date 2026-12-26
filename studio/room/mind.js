// 곡과 손 사이. 파트를 기계에 앉히고, 무엇이 울리는지 세고, 손잡이의 값을 화면의 눈금(0~1)으로 옮긴다.
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const hz = (v) => v >= 1000 ? `${(v / 1000).toFixed(v >= 9950 ? 0 : 1)} kHz` : `${Math.round(v)} Hz`, pct = (v) => `${Math.round(v * 100)}%`;
const octave = (lo, hi) => ({ to: (t) => lo * (hi / lo) ** t, from: (v) => clamp(Math.log(v / lo) / Math.log(hi / lo)) }), LP = octave(20, 20000), HP = octave(20, 8000), CUT = octave(60, 18000);
const amount = (name, max = 1) => ({ name, to: (t) => t * max, from: (v) => clamp(v / max), text: pct, rest: 0 });
/** 손잡이마다: 이름, 눈금↔값, 읽는 글. */
export const SPEC = {
  lp: { name: 'Filter', to: (t) => t > 0.992 ? 0 : LP.to(t), from: (v) => v <= 0 ? 1 : LP.from(v), text: (v) => v <= 0 ? 'Open' : hz(v), rest: 1 },
  lpq: amount('Resonance'), res: amount('Peak'),
  hp: { name: 'Low Cut', to: (t) => t < 0.008 ? 0 : HP.to(t), from: (v) => v <= 20 ? 0 : HP.from(v), text: (v) => v <= 20 ? 'Off' : hz(v), rest: 0 },
  cut: { name: 'Brightness', short: 'Bright', to: CUT.to, from: CUT.from, text: hz, rest: 1 },
  vol: { name: 'Volume', to: (t) => t < 0.004 ? -60 : t < 0.75 ? -36 + 36 * (t / 0.75) : (t - 0.75) * 36, from: (v) => clamp(v <= 0 ? 0.75 * (1 + v / 36) : 0.75 + v / 36), text: (v) => v <= -59 ? 'Silent' : `${v > 0.05 ? '+' : ''}${v.toFixed(1)} dB`, rest: 0.75 },
  pan: { name: 'Pan', to: (t) => t * 2 - 1, from: (v) => clamp((v + 1) / 2), text: (v) => Math.abs(v) < 0.02 ? 'Center' : `${v < 0 ? 'Left' : 'Right'} ${Math.round(Math.abs(v) * 100)}`, rest: 0.5 },
  drive: amount('Drive'), cho: amount('Chorus'), del: amount('Echo'), plt: amount('Reverb'), duck: amount('Duck', 1), crush: amount('Crush'), pha: amount('Phaser'),
};
SPEC.lpq.short = 'Reso';
/** 만들 때 켜 두지 않으면 엔진에 아예 없는 것들. 돌려도 소리가 없으니 화면에 그렇게 적는다. */
const LAZY = ['cho', 'del', 'pha', 'crush'];

/** 악보의 짧은 이름을 읽기 좋은 영어로. 표에 없으면 첫 글자만 크게 쓴다. */
const NAMES = { hat: 'Hi-Hat', ohat: 'Open Hat', open: 'Open Hat', gtl: 'Guitar L', gtr: 'Guitar R', chipk: 'Chip Kick', metalo: 'Metal', ptri: 'Triangle', square: 'Square', far: 'Far Off', near: 'Close Up', hey: 'Hey!', grr: 'Growl', hand: 'Left Hand', back: 'Backing', top: 'Top Line', under: 'Undertone', tapped: 'Tap', rolls: 'Roll', voice: 'Voice', two: 'Second', one: 'First', high: 'High', low: 'Low End', soft: 'Soft Hit' };
const PLACES = { in: 'Intro', out: 'Outro', brk: 'Break', build: 'Build', more: 'Bigger', again: 'Again', sing: 'Vocal', breakdown: 'Breakdown', sabi: 'Chorus', fly: 'Flight', last: 'Finale', two: 'Part Two', three: 'Part Three', one: 'Part One', gone: 'Gone', bloomed: 'Full Bloom', fan: 'Fanfare', inter: 'Interlude', lofi: 'Lo-Fi', late: 'Late Night', lend: 'Borrowed', run: 'Run', end: 'End' };
/** `drop_deep`처럼 붙는 뒷말. 꾸미는 말은 앞에 온다. */
const KINDS = { song: 'Vocal', more: 'Bigger', last: 'Last', half: 'Half-Time', turn: 'Turned', lift: 'Rising' }, AFTER = ['again', 'a', 'b', 'c', 'd', 'one', 'two', 'three'];
const cap = (w) => w.charAt(0).toUpperCase() + w.slice(1), bare = (n) => n.replace(/\d+$/, '') || n;
export const partName = (n) => NAMES[n] ?? NAMES[bare(n)] ?? cap(bare(n));
export const placeName = (n) => { const s = n.replace(/^\d+-/, ''), one = (w) => PLACES[w] ?? PLACES[bare(w)] ?? cap(bare(w)); const [a, ...b] = s.split('_'); return [...b.filter((w) => !AFTER.includes(w)).map((w) => KINDS[w] ?? cap(bare(w))), one(a), ...b.filter((w) => AFTER.includes(w)).map(cap)].join(' '); };

export const GROUPS = [['kick', 'Kick'], ['drum', 'Drums'], ['bass', 'Bass'], ['chord', 'Keys'], ['arp', 'Arp'], ['lead', 'Lead'], ['pad', 'Pad'], ['fx', 'FX']];
const SEAT = { kick: 'kick', snare: 'drum', hat: 'drum', perc: 'drum', fx: 'fx', bass: 'bass', chord: 'chord', arp: 'arp', pad: 'pad', lead: 'lead' };
/** 타악은 이름이 역할보다 또렷하다. 킥을 끌 때 스네어나 효과까지 꺼지지 않게 한다. */
const DRUMS = { snare: 'drum', tap: 'drum', clap: 'drum', fall: 'fx', swell: 'fx', back: 'fx' };

export class Mind {
  constructor(engine) {
    this.e = engine; this.parts = []; this.groups = Object.fromEntries(GROUPS.map(([k]) => [k, []])); this.focus = {}; this.pinned = {}; this.tick = 0; this.last = -1; this.time = 0;
    this.gone = { mute: new Set(), solo: new Set(), part: new Set() }; this.energy = [0]; this.hits = []; this.onHit = null; this.mix = {}; this.step = 0; this.power = 0; this.drop = 0; this.version = 0;
    engine.on('song', (s) => this.#seat(s));
  }
  #seat(s) {
    const same = this.song && this.song.parts.length === s.parts.length && this.song.parts.every((p, i) => p.name === s.parts[i].name);
    this.song = s; this.version++; this.last = -1; for (const g in this.groups) this.groups[g] = [];
    this.parts = s.parts.map((p, i) => ({ i, p, base: p.layer ?? i, layers: [], name: partName(p.name), t: {}, speed: {}, first: null, moved: new Set(), hit: 0, loud: 0, on: [], at: 0, ref: null, busy: 0 }));
    for (const q of this.parts) {
      let b = q; while (b.p.layer !== null && b.p.layer !== undefined && b.p.layer !== b.i) b = this.parts[b.p.layer]; q.base = b.i;
      // 겹은 제 원래 파트의 기계에 산다. 타악 겹은 따로 치는 패드라 드럼 기계에 남긴다.
      q.group = (q.p.drum && DRUMS[q.p.name]) || (SEAT[(q.p.drum ? q : b).p.role] ?? 'chord'); if (q.base !== q.i) b.layers.push(q); if (q.base === q.i || q.p.drum) this.groups[q.group].push(q);
    }
    const seen = {}; for (const q of this.parts) if (q.base === q.i) { seen[q.name] = (seen[q.name] ?? 0) + 1; if (seen[q.name] > 1) q.name += ` ${seen[q.name]}`; }
    if (!same) { this.gone.mute.clear(); this.gone.solo.clear(); this.gone.part.clear(); this.pinned = {}; this.focus = {}; }
    for (const g in this.groups) if (!this.groups[g].includes(this.focus[g])) this.focus[g] = this.focus[g] ? this.groups[g].find((q) => q.i === this.focus[g].i) ?? this.groups[g][0] : this.groups[g].slice().sort((a, b) => b.p.notes.length - a.p.notes.length)[0];
    if (this.focus.kick) this.focus.drum ??= this.focus.kick;
    this.measure(); this.apply(true);
  }
  /** 마디마다 얼마나 차 있는가. 방의 빛과 비가 이것을 따른다. */
  measure() {
    const s = this.song, w = { kick: 2.2, drum: 0.5, bass: 1.7, chord: 0.8, arp: 0.7, lead: 1.1, pad: 0.4, fx: 0 }, e = new Float32Array(s.bars);
    for (const q of this.parts) { const seen = new Set(); q.bars = new Uint8Array(s.bars); for (const n of q.p.notes) { const a = n[0] / s.bar | 0, b = Math.min(s.bars - 1, (n[0] + n[1] - 1) / s.bar | 0); for (let k = a; k <= b; k++) { seen.add(k); if (k < s.bars) q.bars[k] = Math.min(255, q.bars[k] + 1); } } if (q.base === q.i) for (const k of seen) if (k < s.bars) e[k] += w[q.group]; }
    const m = Math.max(...e, 1); this.energy = e.map((x) => x / m);
  }
  // ── 누가 들리는가 ──
  apply() { const { mute, solo, part } = this.gone; for (const q of this.parts) { const g = q.group, on = part.has(q.base) || part.has(q.i) || mute.has(g) || (solo.size > 0 && !solo.has(g)); if (this.e.muted(q.i) !== on) this.e.mute(q.i, on); } }
  mute(g) { const m = this.gone.mute; m.has(g) ? m.delete(g) : m.add(g); this.apply(); }
  solo(g) { const m = this.gone.solo; m.has(g) ? m.delete(g) : m.add(g); this.apply(); }
  hush(q) { const m = this.gone.part; m.has(q.i) ? m.delete(q.i) : m.add(q.i); this.apply(); }
  heard(g) { const { mute, solo } = this.gone; return !mute.has(g) && (!solo.size || solo.has(g)); }
  // ── 손잡이 ──
  value(q, key) { return q ? q.t[key] ?? SPEC[key].rest : SPEC[key].rest; }
  dead(q, key) { return !q || (LAZY.includes(key) && q.first && !(q.first[key] > 0) && !q.moved.has(key)) || (q.p.drum && (key === 'cut' || key === 'res')); }
  real(q, key) { return this.e.now.parts[q.i]?.[key] ?? 0; }
  held(q, key) { return !!q && this.e.held(q.i, key); }
  turn(q, key, t) {
    if (!q || this.dead(q, key)) return; t = clamp(t); const v = SPEC[key].to(t); const before = this.real(q, key); q.t[key] = t; this.e.turn(q.i, key, v);
    for (const l of q.layers) if (!l.p.drum && !this.dead(l, key)) this.e.turn(l.i, key, key === 'vol' ? Math.max(-60, v) : key === 'pan' ? clamp(this.real(l, key) + v - before, -1, 1) : v);
  }
  free(q, key) { if (!q) return; for (const l of [q, ...q.layers]) if (this.e.held(l.i, key)) this.e.clear(l.i, key); }
  turnMix(key, t) { this.mix[key] = clamp(t); this.e.turn(-1, key, SPEC[key].to(clamp(t))); }
  freeMix(key) { if (key === 'rep' || key === 'stop') this.e.free(-1, key); else this.e.clear(-1, key); }
  // 묶음 음량: 안의 파트를 같은 만큼 함께 민다.
  groupVol(g) { const q = this.loudest(g); return q ? this.value(q, 'vol') : 0.75; }
  loudest(g) { return this.groups[g].reduce((a, b) => (!a || b.busy > a.busy + 0.02 ? b : a), null); }
  pushVol(g, t) { const q = this.loudest(g); if (!q) return; const d = SPEC.vol.to(clamp(t)) - SPEC.vol.to(this.value(q, 'vol')); for (const x of this.parts) if (x.group === g) { const v = Math.min(9, Math.max(-60, SPEC.vol.to(x.t.vol ?? 0.75) + d)); x.t.vol = SPEC.vol.from(v); this.e.turn(x.i, 'vol', v); } }
  freeVol(g) { for (const x of this.parts) if (x.group === g && this.e.held(x.i, 'vol')) this.e.clear(x.i, 'vol'); }
  heldVol(g) { return this.parts.some((x) => x.group === g && this.e.held(x.i, 'vol')); }
  pick(g, q) { if (this.pinned[g] === q) { this.pinned[g] = null; return; } this.focus[g] = q; this.pinned[g] = q; }

  // ── 매 순간 ──
  update(dt, wall) {
    const e = this.e, s = this.song, now = e.now; if (!s || now.parts.length !== this.parts.length) return;
    if (now !== this.ref) { this.ref = now; this.refAt = wall; }
    const perSec = s.tempo / 60 * 960, stop = now.mix.stop ?? 0; const tick = now.tick + (now.playing && !stop ? Math.min(0.05, wall - this.refAt) * perSec : 0) - (now.playing ? (e.ctx.outputLatency || 0) * perSec : 0);
    const jumped = this.last < 0 || tick < this.last - 60 || tick > this.last + s.bar; if (jumped) this.last = tick - 1; const from = this.last; if (tick > this.last || jumped) this.last = tick; this.tick = Math.max(0, tick); this.playing = now.playing;
    this.bar = Math.min(s.bars - 1, this.tick / s.bar | 0); this.step = (this.tick % s.bar) / 240 | 0; this.beat = this.tick / 960 % 1;
    this.place = s.sections.findLastIndex((x) => x.start <= this.bar); const want = now.playing ? this.energy[this.bar] ?? 0 : 0; const prev = this.want ?? 0; if (want - prev > 0.33 && now.playing) this.drop = 1; this.want = want; this.power += (want - this.power) * Math.min(1, dt * 1.6); this.drop *= Math.exp(-dt * 0.9);
    const ease = 1 - Math.exp(-dt * 26);
    for (const k of e.song.mix) if (SPEC[k]) { const v = now.mix[k], t = k === 'lp' ? SPEC.lp.from(v) : SPEC[k].from(v); if (!this.grabbedMix?.has(k)) this.mix[k] = (this.mix[k] ?? t) + (t - (this.mix[k] ?? t)) * ease; } else this.mix[k] = now.mix[k];
    for (const q of this.parts) {
      const x = now.parts[q.i]; q.loud += (x.loud - q.loud) * Math.min(1, dt * (x.loud > q.loud ? 40 : 9)); q.busy += ((now.playing ? x.loud : 0) - q.busy) * Math.min(1, dt * 0.8); q.hit *= Math.exp(-dt * 9);
      q.first ??= { ...x }; let move = 0; const quiet = e.silent(q.i);
      for (const k of s.knobs) { if (!SPEC[k] || (k === 'vol' && quiet)) continue; const t = SPEC[k].from(x[k]), was = q.t[k] ?? t, nw = was + (t - was) * ease; q.t[k] = nw; const sp = Math.abs(nw - was) / Math.max(dt, 0.004); if (sp > 0.002 && q.first[k] !== x[k]) q.moved.add(k); q.speed[k] = (q.speed[k] ?? 0) * 0.86 + sp * 0.14; move = Math.max(move, q.speed[k]); }
      q.stir = (q.stir ?? 0) * Math.exp(-dt * 0.5) + move * dt; this.#ring(q, from, this.tick, jumped);
    }
    // 가만두면 기계는 가장 많이 움직이는 파트를 보여 준다. 두 마디에 한 번만 갈아탄다.
    if (this.bar !== this.seenBar) { this.seenBar = this.bar; if (this.bar % 2 === 0) for (const g in this.groups) if (!this.pinned[g] && this.groups[g].length > 1 && !(g === 'kick')) { const score = (q) => (q.busy > 0.002 ? q.stir * 6 : 0) + q.busy * 1.5 + (q === this.focus[g] ? 0.08 : 0); this.focus[g] = this.groups[g].reduce((a, b) => score(b) > score(a) ? b : a); } }
    this.kick = Math.max(0, ...this.groups.kick.map((q) => q.hit));
  }
  #ring(q, from, to, jumped) {
    const n = q.p.notes; if (q.ref !== n || jumped) { q.ref = n; let a = 0, b = n.length; while (a < b) { const m = (a + b) >> 1; n[m][0] <= from ? a = m + 1 : b = m; } q.at = a; if (jumped) q.on.length = 0; }
    while (q.at < n.length && n[q.at][0] <= to) { const x = n[q.at++]; if (!this.playing) continue; q.hit = Math.max(q.hit, 0.35 + 0.65 * x[3]); q.on.push(x); this.onHit?.(q, x); }
    for (let i = q.on.length - 1; i >= 0; i--) { const x = q.on[i]; if (x[0] + Math.max(120, x[1] * 0.94) < to || x[0] > to) q.on.splice(i, 1); }
  }
  // ── 자리 ──
  goSection(i, soon = true) { const s = this.song.sections[i]; if (!s) return; this.goBar(s.start, soon); }
  goBar(b, soon = true) { this.next = this.playing && soon ? b : null; this.e.go(b * this.song.bar, soon && this.playing); }
  loop(a, b) { this.around = b > a ? [a, b] : null; this.e.cycle(a * this.song.bar, b > a ? b * this.song.bar : 0); }
}
