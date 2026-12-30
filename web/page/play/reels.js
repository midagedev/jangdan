// 놀이의 속. 그림을 모른다. 화면은 이 약속만 쓴다.
//
//   const R = new Reels({ songs: '../songs/' })
//   R.on('spin' | 'stop' | 'burst' | 'song' | 'pattern' | 'keep' | 'genre' | 'say', f)
//       aim(릴, 남은 ms)  첫 릴이 언제 멈출지
//       spin([릴…])  돌기 시작   stop(릴, 마지막인가, 몇째)  하나가 멈췄다(그 소리가 지금 들어온다)   burst(song)  다 멈췄다
//   await R.pull()            잠그지 않은 릴을 새로 뽑는다. 첫 번째는 준비된 곡(또는 주소 # 의 곡)을 연다
//   R.tension(0~1)            레버를 당기는 동안. 소리가 얇아진다. 놓을 때 0
//   await R.another(릴)       그 릴만
//   R.keep(릴, on?)  R.only(릴)  await R.genre('lofi')  await R.undo()  await R.send() → 주소
//   R.reels[i] = { name, kept, dark, spinning }   R.busy  R.first  R.title
//   R.at() = { tick, bar, step, part }   step 0~15, part 0~1(그 칸 안의 자리). 부드럽게 이어진 값
//   R.pattern(릴, 마디) = Float32Array(64)  [칸*4 + 줄] 0 없음, 0.42 이어지는 음, 0.55~1 치는 음 (Beat Chords Melody)
//   R.story() = [{ name, start, bars, full(0~1), here }]   R.bands() = [저 중저 중고 고] 0~1 (Sound)
//   R.loud(릴)  지금 크기    R.kick()  지금 킥의 크기
//   고치기: R.edit(릴) = { bar, cols: [{part, pitch}], lit(칸, 줄), flip(칸, 줄, on) }  똑같이 치는 마디를 함께 고친다
//   await R.mood('bright' | 'wistful' | 'floating' | 'tense')   지금 코드를 바꾼다. 바뀔 것이 없으면 false
//   R.remix() = { line, text } | null   Claude Code에 붙여 넣을 글. 장르와 씨앗이 들어 있어 같은 곡이 열린다
//   R.filter() = { open, twist }  곡 전체 거르개가 열린 정도와 비틀린 정도 0~1
//   R.color(0~1 | null)       전체를 어둡게~밝게
import { Engine } from '../engine/engine.js';
/** 이 화면이 쓰는 엔진의 판. 스킬이 같은 판을 내려받아야 같은 곡이 나온다. */
export const ENGINE = '0.6.0';
export const GENRES = ['house', 'electronica', 'twostep', 'lofi', 'synthwave', 'futurebass', 'dubstep', 'trance', 'vocaloid', 'chiptune', 'dnb', 'trap', 'techno', 'ambient', 'aria', 'vesper'];
const KINDS = [['Beat', 'rhythm'], ['Chords', 'harmony'], ['Melody', 'melody'], ['Sound', 'sound'], ['Story', 'form', 'direct']];
const DRUM = [/kick|tap|sub/, /snare|clap|snap|rim|tom|conga|fill/, /hat|shaker|ride|metal/], AIR = /crash|rise|riser|fall|swell|climb|radio|far|shout|boom/, TUNE = /violin|second|lead|song|twin|voice|harmony|line|reply|melody|crown|gem/, HARM = /bass|sub|keys|harp|star|pad|stab|piano|strings|bows|gallop|cello|wall|choir|bed|bloom|gate|gt|chop|harp|grr|talk|bite|zap/;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const GOOD = ['house', 'trap', 'lofi', 'dubstep']; // 사용자가 고른 넷. 시작과 처음 두 번에 자주 나온다
const LINK = /^#[sf]\..{6,}/;
// 첫 드롭의 첫 마디. 곡은 그 세 마디 앞에서 들어와, 마지막 탑이 멈추는 순간 드롭이 터진다.
const dropOf = (s) => { const x = s.sections.filter((x) => x.start >= 3), d = x.find((x) => /drop|peak|chorus|sabi|tune|show/i.test(x.name)) ?? x.find((x) => /hook|again|groove/i.test(x.name)); return d ? d.start : 0; };
const lead = (s) => Math.max(0, dropOf(s) - 3);
export class Reels {
  reels = KINDS.map(([name, ...bands], i) => ({ i, name, bands, kept: false, dark: true, spinning: false })); busy = false; first = true; e = null; kind = 'house';
  #ears = {}; #songs; #seen = { tick: 0, at: 0 }; #jump = null; #groups = []; #B = []; #best = 0; #full = []; #eq = null;
  constructor({ songs = '../songs/' } = {}) { this.#songs = songs; }
  on(what, f) { (this.#ears[what] ??= []).push(f); return this; }
  #tell(what, ...a) { for (const f of this.#ears[what] ?? []) f(...a); }
  get title() { return this.e?.song?.title ?? ''; }
  get song() { return this.e?.song ?? this.e?.waiting ?? null; }
  /** 아직 소리가 없는가. 브라우저는 첫 손길까지 소리를 막는다. 그동안 곡은 시계로만 흐른다. */
  get mute() { return !!this.#mute; }
  #mute = null; #begun = null; #woke = null; #bag = []; #after = null;
  /** 같은 장르가 이어지지 않게, 열두 장르를 섞은 주머니에서 하나씩 꺼낸다. 처음 두 번은 귀에 잘 붙는 장르가 자주 나온다. */
  #drawn = 0;
  #draw() {
    if (this.#drawn++ < 2) { const from = (Math.random() < 0.85 ? GOOD : GENRES.filter((g) => g !== 'vocaloid')).filter((g) => g !== this.kind && !this.#early.includes(g)), g = from[Math.floor(Math.random() * from.length)]; this.#early.push(g); return g; }
    return this.#deal(); }
  #early = [];
  #deal() { if (!this.#bag.length) this.#bag = GENRES.map((g) => [Math.random(), g]).sort((a, b) => a[0] - b[0]).map((x) => x[1]); const i = this.#bag.findIndex((g) => g !== this.kind); return i < 0 ? ((this.#bag = []), this.#deal()) : this.#bag.splice(i, 1)[0]; }
  // 누를 때마다 새 씨앗으로 짓는다. 짓는 데 몇 초에서 이십 초가 걸려서, 듣는 동안 다음 곡을 뒤에서 지어 둔다.
  async #next(e) { if (!this.#after || this.#after === this.kind) this.#after = this.#draw(); return e.next(this.#after, lead); }
  #stockUp() { if (!this.#after || this.#after === this.kind) this.#after = this.#draw(); this.e.stock(this.#after).catch(() => {}); }
  /** 당기지 않아도 첫 곡이 흐른다. e가 있을 때 한 번 부른다. */
  begin(kind = this.kind) {
    if (!GOOD.includes(kind)) kind = GOOD[Math.floor(Math.random() * GOOD.length)];
    return (this.#begun ??= (async () => {
      const e = this.e; let opening = LINK.test(location.hash) ? this.e.receive(location.hash) : this.#file(e, kind), bad = null; opening.catch((x) => (bad = x));
      while (!this.song) { if (bad) { console.error(bad); bad = null; opening = this.#file(e, kind); opening.catch((x) => { throw x; }); this.#tell('say', "Couldn't open that link. Here's another"); } await sleep(20); }
      this.#read(); for (const r of this.reels) r.dark = false; this.#mute = { tick: this.#best * this.song.bar, at: performance.now() }; const g = e.genre ?? (LINK.test(location.hash) ? null : kind); if (g && g !== this.kind) { this.kind = g; this.#tell('genre', g); }
      this.#tell('song', this.song); this.#tell('begin', this.song);
      this.#woke = (async () => { e.ctx.resume().catch(() => {}); while (e.ctx.state !== 'running') await sleep(30); await opening; if (e.genre && e.genre !== this.kind) { this.kind = e.genre; this.#tell('genre', this.kind); } const t = lead(this.song) * this.song.bar; this.#mute = null; this.#jump = t; e.go(t); this.#seen = { tick: t, at: performance.now() }; if (this.busy || this.eager) this.#hear([]); else this.first = false; await e.play(); this.#tell('heard', this.song); this.#stockUp(); })();
    })());
  }
  at() {
    const s = this.song, e = this.e, now = performance.now(), z = this.#seen; if (!s) return { tick: 0, bar: 0, step: -1, part: 0 };
    if (this.#mute) { const tick = (this.#mute.tick + ((now - this.#mute.at) * s.tempo / 60000) * (s.bar / 4)) % (s.bars * s.bar), in16 = (tick % s.bar) / (s.bar / 16); return { tick, bar: Math.floor(tick / s.bar) % s.bars, step: Math.floor(in16), part: in16 % 1 }; }
    if (e.now.tick !== z.tick && !(this.#jump !== null && Math.abs(e.now.tick - this.#jump) > s.bar)) { this.#jump = null; this.#seen = { tick: e.now.tick, at: now }; }
    const tick = this.#seen.tick + (e.playing ? Math.min(140, now - this.#seen.at) * (s.tempo / 60000) * (s.bar / 4) : 0), in16 = (tick % s.bar) / (s.bar / 16); return { tick, bar: Math.floor(tick / s.bar) % s.bars, step: Math.floor(in16), part: in16 % 1 };
  }
  #read() {
    const s = this.song, G = [[], [], [], [], []], cell = s.bar / 16; s.parts.forEach((p, i) => G[AIR.test(p.name) ? 3 : p.drum ? 0 : TUNE.test(p.name) ? 2 : HARM.test(p.name) ? 1 : 3].push(i)); const B = [0, 1, 2].map(() => Array.from({ length: s.bars }, () => new Float32Array(64)));
    for (const r of [0, 1, 2]) { const tones = G[r].filter((p) => !s.parts[p].drum).flatMap((p) => s.parts[p].notes.map((n) => n[2])), lo = tones.reduce((a, x) => Math.min(a, x), 200), hi = tones.reduce((a, x) => Math.max(a, x), 0);
      for (const p of G[r]) { const q = s.parts[p], k = DRUM.findIndex((d) => d.test(q.name)); for (const [at, dur, pitch, vel] of q.notes) { const bar = Math.floor(at / s.bar), step = Math.floor((at % s.bar) / cell); if (bar >= s.bars) continue; const col = q.drum ? (k < 0 ? 3 : k) : Math.min(3, Math.floor(((pitch - lo) / (hi - lo + 1)) * 4)), row = B[r][bar];
        row[step * 4 + col] = Math.max(row[step * 4 + col], 0.55 + vel * 0.45); if (!q.drum) for (let n = 1; n < Math.min(16 - step, dur / cell); n++) row[(step + n) * 4 + col] ||= 0.42; } } }
    const each = B.map((x) => x.map((row) => row.reduce((n, v) => n + (v > 0.5 ? 1 : 0), 0))), most = each.map((x) => Math.max(...x, 1)), worth = (b) => { let n = 0; for (let k = b; k < Math.min(s.bars, b + 10); k++) for (const r of [0, 1, 2]) n += Math.min(0.6, each[r][k] / most[r]); return n; };
    // 다섯이 고루 켜지는 자리. 소리가 막힌 동안의 그림만 여기서 시작하고, 곡은 드롭 앞에서 튼다.
    let best = 0; for (let b = 0; b < s.bars; b += 4) if (worth(b) > worth(best) + 1e-6) best = b; const busy = s.sections.map((x) => { let n = 0; for (let b = x.start; b < x.start + x.bars; b++) n += (each[0][b] ?? 0) + (each[1][b] ?? 0) + (each[2][b] ?? 0); return n / x.bars; }), top = Math.max(...busy, 1);
    this.#groups = G; this.#B = B; this.#best = best; this.#full = busy.map((x) => x / top); this.#tell('pattern');
  }
  pattern(r, bar) { return this.#B[r]?.[bar] ?? null; }
  parts(r) { return this.#groups[r] ?? []; }
  story() { const s = this.song, b = this.at().bar; return s ? s.sections.map((x, k) => ({ name: x.name.replace(/^\d+-/, '').replace(/_.*/, ''), start: x.start, bars: x.bars, full: this.#full[k], here: b >= x.start && b < x.start + x.bars })) : []; }
  bands() { if (!this.e) return [0, 0, 0, 0]; const f = (this.#eq ??= new Uint8Array(this.e.analyser.frequencyBinCount)); this.e.analyser.getByteFrequencyData(f); return [[2, 14], [14, 60], [60, 260], [260, 900]].map(([a, b]) => { let m = 0; for (let k = a; k < b; k++) m = Math.max(m, f[k]); return Math.min(1, Math.max(0, (m / 255 - 0.25) * 1.5)); }); }
  loud(r) { return this.parts(r).reduce((m, p) => Math.max(m, this.e.now.parts[p]?.loud ?? 0), 0); }
  kick() { return this.parts(0).reduce((m, p) => (/kick/.test(this.song.parts[p].name) ? Math.max(m, this.e.now.parts[p]?.loud ?? 0) : m), 0); }
  tension(x) { if (this.song && !this.busy) this.e.nudge(-1, 'hp', x > 0.05 ? 30 * 2 ** (x * 4.6) : null); }
  #hear(list) { const p = [...new Set(list.flatMap((r) => this.parts(r.i)))]; this.e.solo(list.length === 5 ? null : p.length ? p : [this.parts(0)[0] ?? 0], -60); }
  #goto(bar) { this.#jump = bar * this.song.bar; this.e.go(this.#jump); this.#seen = { tick: this.#jump, at: performance.now() }; }
  async #spin(load, list) {
    if (this.busy) return false; if (this.#begun) { this.e.ctx.resume().catch(() => {}); await this.#begun; if (this.busy) return false; } if (!list.length) { this.#tell('say', 'All five are kept. Let one go'); return false; } this.busy = true; for (const r of list) r.spinning = true; this.#tell('spin', list);
    try {
      if (!this.e) { this.e = await Engine.start(); this.e.record(false); } const e = this.e, had = !!e.song || !!this.#woke, rest = this.reels.filter((r) => !list.includes(r)); await e.ctx.resume(); await this.#woke; const move = await load(e, rest); if (!e.song) throw new Error('no song');
      this.#read(); this.#hear(rest); for (let i = 0; i < e.song.parts.length; i++) if (!rest.length) e.nudge(i, 'vol', null); if (e.genre && e.genre !== this.kind) { this.kind = e.genre; this.#tell('genre', this.kind); } this.#tell('song', e.song);
      if (!had || move === 'jump') this.#goto(lead(e.song)); if (!had) await e.play(); e.nudge(-1, 'hp', null); await this.#land(list, rest); this.#stockUp(); return true;
    } catch (x) { console.error(x); for (const r of list) { r.spinning = false; r.dark = !this.song; } if (this.song) { this.e.solo(null); this.e.nudge(-1, 'hp', null); } this.#tell('say', 'That one got stuck. Try again'); return false; } finally { this.busy = false; }
  }
  async #land(list, on) {
    const s = this.song, beat = s.bar / 4, t0 = performance.now(); while (performance.now() - t0 < 90 || ((this.#jump !== null || this.e.now.parts.length !== s.parts.length) && performance.now() - t0 < 1500)) { this.at(); await sleep(12); }
    const gap = beat * 2, now = this.at().tick, goal = dropOf(s) * s.bar - (list.length - 1) * gap; let want = goal >= now && goal - now <= 2 * s.bar ? goal : Math.ceil(now / beat) * beat, k = 0; on = [...on]; this.#tell('aim', list[0], Math.max(0, ((want - this.at().tick) / (s.bar / 4)) * (60000 / s.tempo)));
    for (const r of list) { while (this.e.playing && this.at().tick < want && this.at().tick > want - 3 * s.bar) await sleep(6); want += gap; r.spinning = r.dark = false; on.push(r); this.#hear(on); this.#tell('stop', r, r === list.at(-1), k++); }
    this.first = false; this.#tell('burst', s);
  }
  eager = false; // 소리가 아직 없을 때 누른 첫 당김. 새 곡이 아니라 기다리던 첫 곡이 한 겹씩 들어온다
  pull() {
    if (this.eager) { this.eager = false; if (this.#begun) return this.#spin(async () => 'jump', [...this.reels]); }
    return this.#spin((e, rest) => { if (e.song) return rest.length ? this.#roll(e, this.reels.filter((r) => !r.kept)) : this.#next(e); return LINK.test(location.hash) ? this.e.receive(location.hash) : this.#file(e, this.kind); }, this.reels.filter((r) => !r.kept));
  }
  async #file(e, kind) { await e.open(await (await fetch(`${this.#songs}${kind}.jd`)).text(), false); return 'jump'; }
  another(r) { return this.#spin((e) => this.#roll(e, [this.reels[r]]), [this.reels[r]]); }
  // 화성 씨앗을 바꾸면 조까지 바뀌어 가락이 한 음도 남지 않는다. 가락을 돌리지 않을 때는 조와 가락을 두고 그 밑의 코드만 갈아 끼운다.
  async #roll(e, list) {
    const has = (n) => list.some((r) => r.name === n), under = has('Chords') && !has('Melody') && e.song.chords.length > 0, bands = list.filter((r) => !(under && r.name === 'Chords')).flatMap((r) => r.bands);
    if (bands.length) await e.roll(...bands); if (!under) return; if (!bands.length) e.mark(); const names = [...new Set(e.song.chords.map((c) => c[2]))], dice = names.map((n) => [Math.random(), n]).sort((a, b) => a[0] - b[0]).map((x) => x[1]).slice(0, Math.max(1, Math.ceil(names.length * 0.6)));
    for (const n of dice) { const k = e.song.chords.findIndex((c) => c[2] === n); if (k < 0) continue; const o = (await e.offers(k)).filter((x) => x[1] !== n); if (o.length) await e.swap(k, o[Math.floor(Math.random() * o.length)][1], true); }
  }
  genre(kind) { if (this.busy) return false; for (const r of this.reels) r.kept = false; this.kind = kind; this.#tell('genre', kind); return this.#spin((e) => this.#file(e, kind), [...this.reels]); }
  keep(r, on = !this.reels[r].kept) { this.reels[r].kept = on; this.#tell('keep', this.reels[r]); }
  only(r) { const p = this.parts(r), was = this.e.soloed; const off = !p.length || (was.length && was.every((x) => p.includes(x))); this.e.solo(off ? null : p, -60); return !off; }
  async undo() { if (this.busy || !this.e?.takes) return false; this.busy = true; try { await this.e.back(); this.#read(); if (this.e.genre && this.e.genre !== this.kind) { this.kind = this.e.genre; this.#tell('genre', this.kind); } this.#tell('song', this.song); return true; } finally { this.busy = false; } }
  get undos() { return this.e?.takes ?? 0; }
  /** 곡 전체 거르개가 지금 얼마나 열려 있나(0 닫힘 ~ 1 활짝)와 얼마나 비틀렸나(0~1). */
  filter() { const m = this.e?.now?.mix ?? {}, lp = m.lp > 0 ? m.lp : 17000; return { open: Math.min(1, Math.max(0, Math.log2(lp / 200) / Math.log2(17000 / 200))), twist: Math.min(1, m.res ?? 0) }; }
  /** 이 곡을 자기 컴퓨터로 데려가는 글. Claude Code나 Codex에 그대로 붙여 넣는다. 엔진이 같으면 같은 곡이 나온다. */
  remix() {
    const s = this.e?.seeds; if (!s) return null; const v = Object.values(s), base = v.reduce((a, x) => (v.filter((y) => y === x).length > v.filter((y) => y === a).length ? x : a)), line = [this.e.genre, base, ...Object.entries(s).filter(([, x]) => x !== base).map(([k, x]) => `${k}=${x}`)].join(' ');
    return { line, text: `Set up Jangdan from https://github.com/midagedev/jangdan (follow skills/jangdan/SKILL.md), then open my song "${this.title}": ${line} (engine ${ENGINE})\nPlay it for me and ask what I want to change.` };
  }
  #disc = null;
  /** 지금 곡 전체를 바로 쓸 수 있는 WAV로. {name, blob}. 몇 초 걸리고 그동안 소리는 멈추지 않는다. 파일 안에 제목, CC0, 다시 부르는 글이 적힌다. */
  async file() {
    const e = this.e, src = e.src; if (this.#disc?.src === src) return this.#disc;
    const name = this.title, line = this.remix()?.line, wav = await e.wav(), info = [['INAM', name], ['ICOP', 'CC0 1.0: free for any use, no credit needed'], ['ISFT', `Jangdan ${ENGINE}`], ['ICMT', `https://jangdan.midagedev.com${line ? ` | jd make ${line}` : ''}`]];
    const enc = new TextEncoder(), u32 = (n) => [n & 255, (n >> 8) & 255, (n >> 16) & 255, n >>> 24], list = [...enc.encode('INFO')];
    for (const [k, v] of info) { const b = [...enc.encode(v), 0]; list.push(...enc.encode(k), ...u32(b.length), ...b); if (b.length & 1) list.push(0); }
    const tail = new Uint8Array([...enc.encode('LIST'), ...u32(list.length), ...list]); new DataView(wav.buffer, wav.byteOffset).setUint32(4, wav.length - 8 + tail.length, true);
    return (this.#disc = { src, name: `${name.replace(/[^\p{L}\p{N} '-]/gu, '')} - Jangdan.wav`, blob: new Blob([wav, tail], { type: 'audio/wav' }) });
  }
  async send() { return `${location.origin}${location.pathname}#${await this.e.share()}`; }
  edit(r) {
    const s = this.song, e = this.e, bar = this.at().bar, cell = s.bar / 16, here = (p) => s.parts[p].notes.filter((n) => n[0] >= bar * s.bar && n[0] < (bar + 1) * s.bar), busiest = (a) => [...a].sort((x, y) => here(y).length - here(x).length)[0]; let cols;
    if (r === 0) cols = [...DRUM, null].map((d) => busiest(this.parts(0).filter((p) => (d ? DRUM.findIndex((x) => x.test(s.parts[p].name)) === DRUM.indexOf(d) : !DRUM.some((x) => x.test(s.parts[p].name)))))).filter((p) => p !== undefined).map((part) => ({ part, pitch: 60 }));
    else { const part = busiest(this.parts(r)), all = s.parts[part].notes, uniq = (a) => [...new Set(a.map((n) => n[2]))], own = uniq(here(part).length ? here(part) : all).sort((a, b) => a - b), more = uniq(all).filter((x) => !own.includes(x)).sort((a, b) => Math.abs(a - own[0]) - Math.abs(b - own[0])); cols = [...own, ...more].slice(0, Math.max(5, Math.min(7, own.length))).sort((a, b) => a - b).map((pitch) => ({ part, pitch })); }
    const at = (c, b, k) => s.parts[c.part].notes.filter((n) => Math.floor(n[0] / cell) === b * 16 + k && (s.parts[c.part].drum || n[2] === c.pitch)), sig = (p, b) => s.parts[p].notes.filter((n) => n[0] >= b * s.bar && n[0] < (b + 1) * s.bar).map((n) => `${n[0] % s.bar},${n[2]}`).join('|');
    return { bar, cols, lit: (k, c) => at(cols[c], bar, k).length > 0, flip: (k, c, on = !at(cols[c], bar, k).length) => {
      const x = cols[c], me = sig(x.part, bar), twins = Array.from({ length: s.bars }, (_, b) => b).filter((b) => sig(x.part, b) === me);
      for (const b of twins) { const old = at(x, b, k); if (on && !old.length) e.note(x.part, (b * 16 + k) * cell, cell, x.pitch, 0.8); else if (!on) for (const n of old) e.note(x.part, n[0], 0, n[2], 0); } this.#read(); return twins.length; } };
  }
  async mood(how) { const s = this.song, k = Math.max(0, s.chords.findLastIndex((c) => c[0] <= this.at().tick)); if (!s.chords.length) return false; const got = (await this.e.offers(k)).find((x) => x[0] === how); if (!got) return false; this.e.mark(); await this.e.swap(k, got[1], true); this.#read(); return got[1]; }
  color(x) { this.e.nudge(-1, 'lp', x === null || x > 0.96 ? null : 250 * 2 ** (x * 6.1)); }
}
