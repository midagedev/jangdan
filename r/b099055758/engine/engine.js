// 방(화면)이 쓰는 엔진. 이 파일의 약속만 지키면 화면은 엔진 속을 몰라도 된다.
//
//   const e = await Engine.start()                       첫 클릭 뒤에 부른다
//   await e.make('house', 7, {direct: 2})                곡을 짓고 틀 준비를 한다. 재생 중이었으면 이어서 튼다
//   await e.open(악보글)                                  고친 악보를 연다(자리는 그대로)
//   e.song                                               {title, tempo, bars, bar(틱), sections, chords, parts, knobs, mix}
//   e.play() e.pause() e.go(틱, 마디끝에?) e.cycle(틱, 틱)
//   e.turn(파트 번호, 'lp', 값) e.free(파트, 'lp')         파트가 -1이면 전체('lp','res','hp','vol','rep','stop')
//   await e.land(틱, [[-1, 'lp', null], [-1, 'vol', 0], …])  그 틱이 울리는 바로 그 블록(3ms 안)에서 손잡이들을 한꺼번에 놓는다(값이 null이면 놓고, 아니면 그 값으로).
//                                                        그때까지는 turn을 계속 해도 된다. 놓이면 true로, stay()나 새 land로 물리면 false로 풀린다. 자리가 튀면 튀는 순간에 놓인다
//   e.record(true)                                       켜면(처음부터 켜져 있다) turn이 악보에 적힌다. 재생 중이면 그 자리에, 멈춰 있으면 곡 전체에.
//                                                        0.5초 가만히 두면 손을 뗀 것으로 보고, 그 뒤로는 적힌 대로 돈다. 'moves'가 울린다
//   e.free(파트, 'lp')                                    돌리던 중이면 거기서 놓았다고 적는다(레버, 발판). 적힌 것은 지우지 않는다
//   e.clear(파트, 'lp')                                   그 손잡이에 적힌 움직임을 모두 지운다(두 번 누르기)
//   e.moves                                              적힌 움직임 [{part, key, text}]. e.src와 공유 주소, WAV에도 들어간다
//   await e.share()                                      공유 주소의 # 뒷부분. await e.receive(글) 은 그것으로 곡을 연다
//   e.mute(파트, true)
//   e.solo(파트 | [파트들] | null, 나머지 = -60)           -60이면 나머지를 끄고, -20쯤이면 아주 작게 남긴다. e.soloed = [파트들], e.others = 나머지의 dB
//                                                        듣기만 하는 것이라 악보, 공유, WAV에는 들어가지 않는다. 같은 하나를 다시 부르면 풀린다
//   e.note(파트, 시작틱, 길이틱, 음, 세기)                  세기 0이면 지운다
//   e.press(파트, 음, 세기) e.release(파트, 음)             누르는 동안 울린다. 멈춰 있어도 되고 악보에 남지 않는다. 타악은 한 번 친다
//   e.arp(파트, {order, every, octaves, gate, hold})       누른 음을 박자에 맞춰 펼친다. order는 'up' 'down' 'updown' 'played' 'random',
//                                                        every는 틱(1/8=480, 1/8T=320, 1/16=240, 1/16T=160, 1/32=120). null이면 끈다
//   e.song.key {tonic, minor}  e.song.palette [{name, notes, bass}]   이 곡에 어울리는 코드 여덟
//   e.now.parts[p].ringing                               아르페지오가 지금 내는 음, 없으면 -1
//   e.src                                                지금 곡의 악보 글. note()로 고친 음도 끝의 edit 줄에 들어 있다
//   e.now                                                {tick, playing, mix:{}, parts:[{loud, 손잡이: 값}]}  계속 새로 바뀐다
//   e.analyser                                           스펙트럼·파형용 AnalyserNode
//   await e.roll('melody', 'rhythm')                      적은 갈래만 새 씨앗을 뽑아 다시 짓는다. 적지 않으면 같은 장르의 새 곡
//   e.stock(장르?)                                        다음 곡을 뒤에서 미리 지어 둔다(지금 장르가 기본). e.stocked = 다 됐는가. 'stock'이 울린다
//   await e.next(장르?)                                   다음 곡으로. 재생 중이면 다음 마디에 새 곡의 꼭대기부터 터진다. 지어 둔 것이 없으면 짓고 넘어간다
//   e.fix(파트, key, 값)                                   재생 중이어도 곡 전체를 그 값으로 적는다(믹서). e.clear로 지운다. 끄는 동안은 nudge를 쓰고 손을 떼며 부른다
//   e.mark()                                             지금 판을 되돌리기에 적어 둔다. swap 앞에 부르면 back()으로 돌아온다
//   e.nudge(파트, key, 값 또는 null)                       turn과 같지만 곡에 적지 않는다. 리롤 손잡이를 당기는 동안의 긴장에 쓴다
//   await e.back()                                       바로 앞 판으로(열두 판까지). e.takes = 돌아갈 수 있는 수. 둘 다 자리와 솔로를 지킨다
//   await e.again({melody: 9})                           한 갈래만 다시 짓는다(harmony rhythm melody form sound direct). 재생 중이면 다음 마디에
//                                                        들어오고 'song'이 울린다. 약속은 들어온 뒤 풀린다. 1~3초
//   e.seeds                                              지금 곡의 여섯 씨앗. 지은 곡이 아니면 null
//   await e.offers(코드 번호)                             [[느낌, 이름], …]  느낌은 bright wistful floating tense. 번호는 e.song.chords의 자리
//   await e.swap(코드 번호, 'E7', true)                   코드를 바꾸고 음을 모두 데려간다(셋째가 참이면 이름이 같은 자리 모두). 바로 다음 음부터. 'chords'가 울린다
//   await e.midi()                                       미디 파일(Uint8Array)
//   await e.wav() · await e.wav(파트)                      완성곡이나 그 파트만 WAV로(Uint8Array). 적힌 악보 그대로이고 쥔 손잡이는 빠진다. 곡마다 몇 초
//   e.on('song' | 'chords' | 'moves' | 'solo' | 'takes' | 'stock' | 'step' | 'fail', f)
const ORDERS = ['up', 'down', 'updown', 'played', 'random'];
const BAND = ['harmony', 'rhythm', 'melody', 'form', 'sound', 'direct'];
/** 앞 곡의 마디마다 새 곡의 어느 마디로 이어 갈까. 구성이 같으면 그대로, 아니면 이름이 같은 구간의 같은 자리로. */
const bars = (was, now) => {
  const same = was.sections.length === now.sections.length && was.sections.every((s, i) => s.start === now.sections[i].start && s.name === now.sections[i].name);
  const kind = (s) => s.name.replace(/^\d+-/, ''), far = (s, song) => s.start / song.bars;
  return Array.from({ length: was.bars }, (_, b) => {
    if (same) return b; const s = was.sections.findLast((x) => x.start <= b) ?? was.sections[0], like = now.sections.filter((x) => kind(x) === kind(s));
    const t = (like.length ? like : now.sections).reduce((a, x) => (Math.abs(far(x, now) - far(s, was)) < Math.abs(far(a, now) - far(s, was)) ? x : a)); return t.start + Math.min(b - s.start, t.bars - 1);
  });
};
const die = () => 1 + Math.floor(Math.random() * 9999);
const pipe = async (bytes, by, most = Infinity) => {
  const out = [], r = new Blob([bytes]).stream().pipeThrough(by).getReader(); let n = 0;
  for (;;) { const { done, value } = await r.read(); if (done) break; if ((n += value.length) > most) { r.cancel(); throw new Error('the song link is too large'); } out.push(value); }
  return new Uint8Array(await new Blob(out).arrayBuffer());
};
const pack = async (text) => { const b = await pipe(new TextEncoder().encode(text), new CompressionStream('deflate-raw')); let s = ''; for (const c of b) s += String.fromCharCode(c); return btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, ''); };
const unpack = (z) => unzip(z).catch((e) => { throw /too large/.test(e.message) ? e : new Error('the song link is damaged'); });
const unzip = async (z) => { const s = atob(z.replace(/-/g, '+').replace(/_/g, '/')); return new TextDecoder().decode(await pipe(Uint8Array.from(s, (c) => c.charCodeAt(0)), new DecompressionStream('deflate-raw'), 400000)); };
export class Engine {
  static async start() {
    const e = new Engine();
    // 아이폰은 이것이 없으면 무음 스위치에 웹 소리를 끈다.
    try { if (navigator.audioSession) navigator.audioSession.type = 'playback'; } catch {}
    e.ctx = new AudioContext({ sampleRate: 48000, latencyHint: 'interactive' });
    // 전화나 앱 전환이 소리를 끊었으면, 돌아왔을 때나 다음 손짓에 다시 깨운다.
    const wake = () => { if (e.playing && e.ctx.state !== 'running' && e.ctx.state !== 'closed' && !document.hidden) e.ctx.resume().catch(() => {}); };
    e.ctx.addEventListener('statechange', wake); document.addEventListener('visibilitychange', wake);
    for (const k of ['pointerup', 'touchend', 'keydown']) addEventListener(k, wake, { capture: true, passive: true });
    await e.ctx.audioWorklet.addModule(new URL('./worklet.js', import.meta.url));
    e.node = new AudioWorkletNode(e.ctx, 'jangdan', { outputChannelCount: [2] });
    e.analyser = e.ctx.createAnalyser();
    e.analyser.fftSize = 4096; e.analyser.smoothingTimeConstant = 0.72;
    e.node.connect(e.analyser).connect(e.ctx.destination);
    e.node.port.onmessage = ({ data }) => (data.on ? e.#entered(data.on) : data.landed ? e.#landed(data.landed) : data.moves ? e.#wrote(data.moves) : data.scope ? (e.scope = data) : e.#hear(data));
    e.maker = new Worker(new URL('./maker.js', import.meta.url), { type: 'module' });
    const hear = (w) => { w.onmessage = ({ data }) => e.#made(data); return w; }; hear(e.maker);
    e.#hire = () => hear(new Worker(new URL('./maker.js', import.meta.url), { type: 'module' }));
    return e;
  }
  song = null; playing = false; now = { tick: 0, playing: false, mix: {}, parts: [] };
  #arps = new Map(); #jobs = new Map(); #id = 0; #ears = {}; #grips = new Map(); #muted = new Set(); #solo = new Set(); #others = -60; #past = []; #hire = null; #spare = null; #stock = null; #keep = null; #base = ''; #edits = new Map(); #volume = 0; #coming = null; #swaps = 0; #due = null; #moves = []; #rec = true; #when = new Map();
  /** 음과 코드만 적은 글. */
  get #score() {
    const by = new Map();
    for (const { part, text } of this.#edits.values()) by.set(part, [...(by.get(part) ?? []), text]);
    return by.size ? `${this.#base.trimEnd()}\n${[...by].map(([p, t]) => `edit ${this.song.parts[p].name}: ${t.join(' ')}`).join('\n')}\n` : this.#base;
  }
  get src() {
    const off = [...this.#muted].sort((a, b) => a - b).map((p) => this.song.parts[p].name), more = [...(off.length ? [`mute ${off.join(' ')}`] : []), ...this.#moves];
    return more.length ? `${this.#score.trimEnd()}\n${more.join('\n')}\n` : this.#score;
  }
  get moves() { return this.#moves.map((l) => { const [, who, key, text] = l.match(/^move ([^.]+)\.(\w+): (.*)$/); return { part: who === 'mix' ? -1 : this.song.parts.findIndex((p) => p.name === who), key, text }; }); }
  /** 곡을 글로 받아 음과 움직임으로 나눈다. */
  #split(src) {
    const L = src.split('\n'), own = (l) => /^(move|mute) /.test(l); this.#base = L.some(own) ? L.filter((l) => !own(l)).join('\n') : src;
    this.#moves = L.filter((l) => l.startsWith('move ')); this.#muted = new Set(L.filter((l) => l.startsWith('mute ')).flatMap((l) => l.split(/\s+/).slice(1)).map((n) => this.song.parts.findIndex((p) => p.name === n)).filter((p) => p >= 0));
  }
  #wrote(bytes) {
    this.#moves = new TextDecoder().decode(bytes).split('\n').filter(Boolean); const now = performance.now();
    for (const [k, t] of this.#when) if (now - t > 500) { this.#when.delete(k); this.#grips.delete(k); }
    this.#tell('moves', this.moves);
  }
  record(on) { this.#rec = !!on; this.node.port.postMessage(['record', on ? 1 : 0]); }
  get recording() { return this.#rec; }
  clear(part, key) { const k = this.#knob(part, key); this.#grips.delete(`${part} ${key}`); this.#when.delete(`${part} ${key}`); if (k >= 0) this.node.port.postMessage(['forget', part, k]); }
  async share() {
    const src = this.src, [brief, ver] = await this.#small('brief', [src]), z = await pack(brief ?? src);
    return `${brief ? 's' : 'f'}.${ver}.${Math.round(this.#volume * 1000).toString(36)}.${z}`;
  }
  async receive(text) {
    const [kind, ver, vol, z] = String(text).replace(/^#/, '').split('.'); if (!z || !/^[sf]$/.test(kind)) throw new Error('not a song link');
    const body = await unpack(z), src = kind === 's' ? await this.#small('whole', [body, ver]) : body, v = parseInt(vol, 36) / 1000;
    this.#keep = null; return this.#job({ score: src, volume: v > 0 && v < 100 ? v : 0 });
  }
  on(what, f) { (this.#ears[what] ??= []).push(f); return this; }
  #tell(what, x) { for (const f of this.#ears[what] ?? []) f(x); }
  #job(m, smooth = false, here = false) { const id = ++this.#id; return new Promise((ok, no) => { this.#jobs.set(id, { ok, no, smooth, here }); this.maker.postMessage({ id, ...m }); }); }
  #small(what, args, wait = true) { if (!wait) { this.maker.postMessage({ small: what, args }); return null; } const id = `s${++this.#swaps}`; return new Promise((ok, no) => { this.#jobs.set(id, { ok, no }); this.maker.postMessage({ id, small: what, args }); }); }
  #made(m) {
    if (m.id === this.#stock?.id) return this.#ready(m);
    if (typeof m.id === 'string' && m.id[0] === 'n') return; // 버린 곡
    if (m.step === 'mix') return this.#tell('step', 'mix');
    const job = this.#jobs.get(m.id); this.#jobs.delete(m.id);
    if (m.step === 'told') return job.ok(m.value);
    if (m.step === 'fail') { if (typeof m.id === 'number') this.#tell('fail', m.why); return job.no(new Error(m.why)); }
    if (m.id !== this.#id) return job.ok(null); // 그사이 다른 곡을 청했다
    if (this.#coming) this.#coming.job.ok(null);
    this.#coming = { m, job }; const table = !this.song ? null : job.here ? 'here' : job.at !== undefined ? Array(this.song.bars).fill(job.at) : job.smooth ? bars(this.song, m.song) : null;
    this.node.port.postMessage(['deck', m.module, m.memory, m.deck, this.playing, m.id, this.#keep ?? 0, table], [m.memory]);
  }
  // 새 곡이 소리 실에서 막 울리기 시작했다.
  #entered(id) {
    const c = this.#coming; if (!c || c.m.id !== id) return; this.#coming = null; const { m, job } = c, was = this.song;
    this.song = m.song; this.#split(m.src); this.#volume = m.volume; this.#edits.clear();
    if (job.smooth && was) this.#carry(was); else if (this.#keep === null) { this.#grips.clear(); this.#arps.clear(); this.#solo.clear(); this.#past = []; }
    for (const p of this.#arps.keys()) this.#fold(p);
    this.#keep = null; this.#again();
    this.#tell('song', this.song); job.ok(this.song);
  }
  // 쥔 손잡이는 이름이 같은 파트로 옮겨 간다.
  #carry(was) {
    const to = (p) => (p < 0 ? p : this.song.parts.findIndex((q) => q.name === was.parts[p]?.name));
    this.#grips = new Map([...this.#grips].map(([k, v]) => { const [p, key] = k.split(' '), q = to(+p); return [`${q} ${key}`, v, +p < 0 || q >= 0]; }).filter((g) => g[2]).map(([k, v]) => [k, v]));
    this.#arps = new Map([...this.#arps].map(([p, w]) => [to(p), w]).filter(([p]) => p >= 0));
    this.#solo = new Set([...this.#solo].map(to).filter((p) => p >= 0));
  }
  #hear(a) {
    const s = this.song; if (!s) return;
    const n = s.mix.length, k = s.knobs.length + 2;
    if (a.length !== 2 + n + s.parts.length * k) return;
    this.now = {
      tick: a[0], playing: a[1] > 0,
      mix: Object.fromEntries(s.mix.map((key, i) => [key, a[2 + i]])),
      parts: s.parts.map((_, p) => { const at = 2 + n + p * k, o = { loud: a[at], ringing: a[at + 1] }; s.knobs.forEach((key, i) => (o[key] = a[at + 2 + i])); return o; }),
    };
  }
  make(genre, seed, knobs = {}) { this.#keep = null; this.#tell('step', 'write'); return this.#job({ ask: [genre, seed, ...Object.entries(knobs).map(([k, v]) => `${k}=${v}`)].join(' ') }); }
  open(score, keep = true) { this.#keep = keep ? this.now.tick : null; this.#tell('step', 'read'); return this.#job({ score }); }
  get seeds() {
    const w = this.#base.split('\n', 1)[0].match(/^# jd make (\S+) (\d+)(.*)$/); if (!w) return null;
    const own = Object.fromEntries(w[3].trim().split(/\s+/).filter(Boolean).map((k) => k.split('='))); return Object.fromEntries(BAND.map((k) => [k, +(own[k] ?? w[2])]));
  }
  /** 한 갈래만 새 씨앗으로. 음색이 바뀌면 음량을 다시 어림하고, 아니면 앞 곡의 음량을 쓴다. */
  async again(change) {
    if (!this.seeds) throw new Error('not a generated song'); this.#keep = this.now.tick; this.#tell('step', 'write');
    const was = { score: this.src, volume: this.#volume };
    const song = await this.#job({ again: Object.entries(change).map(([k, v]) => `${k}=${v}`).join(' '), score: was.score, volume: 'sound' in change ? 0 : was.volume }, true);
    if (song) { this.#past.push(was); if (this.#past.length > 12) this.#past.shift(); this.#tell('takes', this.#past.length); } return song;
  }
  roll(...what) {
    if (!what.length) return this.next();
    return this.again(Object.fromEntries(what.map((k) => [k, die()])));
  }
  /** 다 지었지만 아직 울리지 않은 곡. 소리가 막혀 있어도 그림은 이것으로 흐른다. */
  get waiting() { return this.#coming?.m.song ?? null; }
  get genre() { return this.#base.match(/^# jd make (\S+)/)?.[1] ?? null; }
  get stocked() { return !!this.#stock?.m; }
  stock(genre = this.genre ?? 'house', seed = die()) {
    if (this.#stock?.genre === genre) return this.#stock.done;
    this.#spare ??= this.#hire(); const s = (this.#stock = { id: `n${++this.#swaps}`, genre }); s.done = new Promise((ok, no) => Object.assign(s, { ok, no })); s.done.catch(() => {});
    this.#spare.postMessage({ id: s.id, ask: `${genre} ${seed}` }); return s.done;
  }
  #ready(m) {
    const s = this.#stock; if (m.step === 'mix') return;
    if (m.step === 'fail') { this.#stock = null; s.no(new Error(m.why)); return; }
    s.m = m; s.ok(m.song); this.#tell('stock', m.song);
  }
  /** at은 새 곡을 받아 몇째 마디부터 틀지 돌려주는 함수. */
  async next(genre, at = () => 0) {
    this.stock(genre); const s = this.#stock;
    if (!s.m) { this.#tell('step', 'write'); await s.done; } if (this.#stock !== s) return null;
    const was = this.song && { score: this.src, volume: this.#volume }, past = this.#past;
    // 지은 일꾼이 새 곡의 거울을 쥐고 있으니 일꾼끼리 자리를 바꾼다.
    this.#stock = null; [this.maker, this.#spare] = [this.#spare, this.maker]; this.#keep = null; const id = ++this.#id;
    const song = await new Promise((ok, no) => { this.#jobs.set(id, { ok, no, ...(this.playing ? { at: at(s.m.song) } : {}) }); this.#made({ ...s.m, id }); });
    if (song && was) { this.#past = [...past, was].slice(-12); this.#tell('takes', this.#past.length); } return song;
  }
  nudge(part, key, v = null) { const k = this.#knob(part, key); if (k >= 0) this.node.port.postMessage(['nudge', part, k, v ?? NaN]); }
  /** 오실로스코프가 볼 파트(-1이면 끈다). 표본은 e.scope = {scope, of}에 계속 새로 담긴다. */
  scope = null; watch(part) { this.scope = null; this.node.port.postMessage(['watch', part]); }
  sounds() { return this.#small('sounds', []); }
  /** 파트의 음색을 견본으로 바꾼다. 크기는 같게 맞춘다. 연주는 그 자리에서 이어진다. */
  voice(part, preset) { return this.#here({ voice: `${this.song.parts[part].name} ${preset}` }, (s) => s); }
  tempo(bpm) { return this.#here({}, (s) => { const i = s.indexOf('\n['); return `${s.slice(0, i)}${s.slice(i).replace(/\ntempo .*/g, '').trimEnd()}\ntempo ${bpm}\n`; }); }
  async #here(more, f) {
    this.#keep = this.now.tick; const was = { score: this.src, volume: this.#volume }, song = await this.#job({ ...more, score: f(was.score), volume: was.volume }, true, true);
    if (song) { this.#past = [...this.#past, was].slice(-12); this.#tell('takes', this.#past.length); } return song;
  }
  fix(part, key, v) { const k = this.#knob(part, key); if (part < 0 || k < 0) return; this.#grips.delete(`${part} ${key}`); this.node.port.postMessage(['fix', part, k, v]); if (key === 'vol') this.#hush(); }
  get takes() { return this.#past.length; }
  /** 지금 판을 되돌리기에 적어 둔다. swap처럼 스스로 적지 않는 것을 하기 앞에 부른다. */
  mark() { if (!this.song) return; this.#past = [...this.#past, { score: this.src, volume: this.#volume }].slice(-12); this.#tell('takes', this.#past.length); }
  async back() {
    const was = this.#past.at(-1); if (!was) return null; this.#keep = this.now.tick;
    const song = await this.#job({ ...was }, true); if (song) { this.#past = this.#past.filter((x) => x !== was); this.#tell('takes', this.#past.length); } return song;
  }
  offers(chord) { return this.#small('offers', [chord]); }
  wav(part = -1) {
    const w = new Worker(new URL('./maker.js', import.meta.url), { type: 'module' });
    return new Promise((ok, no) => { w.onmessage = ({ data }) => (data.step === 'told' ? ok(data.value) : no(new Error(data.why))); w.onerror = (e) => no(new Error(e.message)); w.postMessage({ id: 'w', small: 'wav', args: [this.src, part, this.#volume] }); }).finally(() => w.terminate());
  }
  midi() { return this.#small('midi', []); }
  async swap(chord, name, all = true) {
    const song = this.song, c = song.chords[chord], cell = song.bar / 16; if (!c) throw new Error('no chord');
    const next = await this.#small('swap', [chord, name, all]); if (this.song !== song) return null;
    this.node.port.postMessage(['swap', chord, new TextEncoder().encode(name), all ? 1 : 0]);
    // 여기까지 고친 음을 글에 굳히고 그 뒤에 적는다. 글은 적힌 차례대로 읽힌다.
    this.#base = `${this.#score.trimEnd()}\nswap ${all ? c[2] : `${Math.floor(c[0] / song.bar) + 1}.${Math.floor((c[0] % song.bar) / cell) + 1}`}: ${name}\n`; this.#edits.clear();
    Object.assign(song, { chords: next.chords, key: next.key, palette: next.palette }); song.parts.forEach((p, i) => { p.notes = next.parts[i].notes; });
    this.#tell('chords', song); return song;
  }
  async play() { await this.ctx.resume(); this.playing = true; this.node.port.postMessage(['play', 1]); }
  pause() { this.playing = false; this.node.port.postMessage(['play', 0]); }
  go(tick, soon = false) { this.node.port.postMessage(['go', tick, soon ? 1 : 0]); }
  cycle(from = 0, to = 0) { this.node.port.postMessage(['cycle', from, to]); }
  #knob(part, key) { return (part < 0 ? this.song.mix : this.song.knobs).indexOf(key); }
  #send(part, key, v) { const k = this.#knob(part, key); if (k >= 0) this.node.port.postMessage(['grip', part, k, v]); }
  turn(part, key, v) { this.#grips.set(`${part} ${key}`, v); if (this.#rec) this.#when.set(`${part} ${key}`, performance.now()); if (!(key === 'vol' && part >= 0 && this.#quiet(part) !== null)) this.#send(part, key, v); }
  free(part, key) { this.#grips.delete(`${part} ${key}`); if (!(key === 'vol' && part >= 0 && this.#quiet(part) !== null)) this.#send(part, key, NaN); }
  land(tick, list) {
    const due = { id: `l${++this.#swaps}`, list }; if (this.#due) this.#due.ok(false); this.#due = due;
    this.node.port.postMessage(['land', tick, list.map(([p, key, v]) => [p, this.#knob(p, key), v ?? NaN]).filter((g) => g[1] >= 0), due.id]);
    return new Promise((ok) => (due.ok = ok));
  }
  stay() { if (this.#due) { this.#due.ok(false); this.#due = null; this.node.port.postMessage(['land', null]); } }
  #landed(id) {
    this.node.port.postMessage(['landed', id]); const d = this.#due; if (d?.id !== id) return; this.#due = null;
    for (const [p, key, v] of d.list) { const k = `${p} ${key}`; if (v === null || v === undefined) this.#grips.delete(k); else this.#grips.set(k, v); } d.ok(true);
  }
  held(part, key) { return this.#grips.has(`${part} ${key}`) || this.#moves.some((l) => l.startsWith(`move ${part < 0 ? 'mix' : this.song.parts[part].name}.${key}:`)); }
  silent(part) { const v = this.#quiet(part); return v !== null && v <= -60; }
  #quiet(part) { return this.#muted.has(part) ? -60 : this.#solo.size && !this.#solo.has(part) ? this.#others : null; }
  muted(part) { return this.#muted.has(part); }
  get soloed() { return [...this.#solo]; }
  get others() { return this.#others; }
  mute(part, on = !this.#muted.has(part)) { on ? this.#muted.add(part) : this.#muted.delete(part); this.#hush(); }
  solo(parts, others = this.#others) {
    const one = typeof parts === 'number', want = parts === null || parts === undefined ? [] : one ? [parts] : [...parts];
    this.#solo = new Set(one && others === this.#others && this.#solo.size === 1 && this.#solo.has(parts) ? [] : want); this.#others = Math.min(0, Math.max(-60, others)); this.#hush(); this.#tell('solo', this.soloed);
  }
  #hush() {
    this.song.parts.forEach((_, p) => { const own = this.#grips.get(`${p} vol`); const low = this.#quiet(p); if (low !== null || own === undefined) this.node.port.postMessage(['hush', p, low ?? NaN]); else this.#send(p, 'vol', own); });
  }
  #again() { for (const [k, v] of this.#grips) { const [p, key] = k.split(' '); this.#send(+p, key, v); } this.#hush(); }
  // 고친 음을 악보 글로도 남긴다. 처음에 없던 음을 넣었다 뺀 것은 적지 않는다.
  #log(p, part, start, dur, pitch, vel) {
    const key = `${part} ${start} ${p.drum ? '' : pitch}`, was = this.#edits.get(key);
    const born = was ? was.born : !p.notes.some((n) => n[0] === start && (p.drum || n[2] === pitch));
    this.#edits.delete(key);
    if (vel <= 0 && born) return;
    const cell = this.song.bar / 16, at = start % this.song.bar, rest = at % cell;
    const spot = `${Math.floor(start / this.song.bar) + 1}.${Math.floor(at / cell) + 1}${rest ? `+${rest}` : ''}`;
    const name = p.drum ? '' : ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'][((pitch % 12) + 12) % 12] + (Math.floor(pitch / 12) - 1);
    const long = Math.max(1, Math.min(dur, this.song.bar));
    const text = vel <= 0 ? `${spot}=-${name}` : `${spot}=${name || 'x'}:${long % cell ? `${long}/${cell}` : long / cell}@${+vel.toFixed(3)}`;
    this.#edits.set(key, { part, text, born });
  }
  press(part, pitch, vel = 0.8) { if (this.ctx.state !== 'running') this.ctx.resume(); this.node.port.postMessage(['press', part, pitch, vel]); }
  release(part, pitch) { this.node.port.postMessage(['lift', part, pitch]); }
  arp(part, way) {
    if (!way) this.#arps.delete(part); else this.#arps.set(part, { order: 'up', every: 240, octaves: 1, gate: 0.6, hold: false, ...way });
    this.#fold(part);
  }
  #fold(part) { const w = this.#arps.get(part); this.node.port.postMessage(['arp', part, w ? ORDERS.indexOf(w.order) : -1, w?.every ?? 240, w?.octaves ?? 1, w?.gate ?? 0.6, w?.hold ? 1 : 0]); }
  note(part, start, dur, pitch, vel) {
    const p = this.song.parts[part];
    this.#log(p, part, start, dur, pitch, vel);
    p.notes = p.notes.filter((n) => !(n[0] === start && (p.drum || n[2] === pitch)));
    if (vel > 0) { p.notes.push([start, dur, pitch, vel]); p.notes.sort((a, b) => a[0] - b[0]); }
    this.node.port.postMessage(['note', part, start, dur, pitch, vel]); this.#small('note', [part, start, dur, pitch, vel], false);
  }
}
