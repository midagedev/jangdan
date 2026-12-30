// 작업자: 곡을 짓고 음량까지 맞춘 뒤, 엔진의 메모리를 통째로 넘긴다. 넘긴 곡의 거울을 하나 남겨 코드 제안과 미디에 쓴다.
let mod, ver = '', mirror = null;
const ready = fetch(new URL('./jangdan.wasm', import.meta.url)).then((r) => r.arrayBuffer()).then(async (b) => { ver = [...new Uint8Array(await crypto.subtle.digest('SHA-256', b))].slice(0, 4).map((x) => x.toString(16).padStart(2, '0')).join(''); return WebAssembly.compile(b); }).then((m) => (mod = m));
const put = (x, s) => { const b = new TextEncoder().encode(s), at = x.room(b.length); new Uint8Array(x.memory.buffer, at, b.length).set(b); return [at, b.length]; };
const say = (x, n) => new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.text(), n));
const told = (x, n) => { if (n < 0) throw new Error(say(x, -n)); return say(x, n); };
const song = (m) => JSON.parse(say(m.x, m.x.picture(m.deck)));
const small = {
  note: (m, a) => m.x.note(m.deck, ...a),
  swap: (m, [chord, name, all]) => { if (!m.x.swap(m.deck, chord, ...put(m.x, name), all ? 1 : 0)) throw new Error(say(m.x, m.x.said())); return song(m); },
  offers: (m, [chord]) => JSON.parse(say(m.x, m.x.offers(m.deck, chord))),
  // 짧은 주소는 같은 판의 작곡기로만 편다. 옛 판은 old/에 남겨 둔다.
  brief: (m, [src]) => { const x = new WebAssembly.Instance(mod, {}).exports, n = x.brief(...put(x, src)); return [n ? say(x, n) : null, ver]; },
  whole: async (m, [text, of]) => {
    let by = mod;
    if (of !== ver) { if (!/^[0-9a-f]{8}$/.test(of)) throw new Error('not a song link'); const r = await fetch(new URL(`./old/${of}.wasm`, import.meta.url)); if (!r.ok) throw new Error('this song was made with another version'); by = await WebAssembly.compile(await r.arrayBuffer()); }
    const x = new WebAssembly.Instance(by, {}).exports; return told(x, x.whole(...put(x, text)));
  },
  sounds: (m) => { const x = m.x; return JSON.parse(say(x, x.sounds())); },
  midi: (m) => { const at = m.x.midi(m.deck); return new Uint8Array(m.x.memory.buffer, at, m.x.midis()).slice(); },
};
// 표본 사이까지 잰 꼭대기를 -1 dB 아래로 내린다. 영상에 얹혀 다시 압축될 때 거칠어지지 않게. 이미 낮으면 그대로 둔다.
const TAPS = [0.25, 0.5, 0.75].map((f) => Float64Array.from({ length: 16 }, (_, i) => { const x = i - 7 - f, w = 0.5 + 0.5 * Math.cos((Math.PI * x) / 8.5); return (Math.sin(Math.PI * x) / (Math.PI * x)) * w; }));
const calm = (b) => {
  const v = new DataView(b.buffer, b.byteOffset, b.length); let at = 12; while (v.getUint32(at, false) !== 0x64617461) at += 8 + v.getUint32(at + 4, true);
  const a = new Int16Array(b.slice(at + 8, at + 8 + v.getUint32(at + 4, true)).buffer), n = a.length; let top = 1;
  for (let i = 14; i < n - 16; i++) { const x = Math.abs(a[i]); if (x > top) top = x; if (x < 15000 && Math.abs(a[i + 2]) < 15000) continue; for (const t of TAPS) { let y = 0; for (let k = 0; k < 16; k++) y += t[k] * a[i + (k - 7) * 2]; y = Math.abs(y); if (y > top) top = y; } }
  const g = (32767 * 0.88) / top; if (g < 1) { for (let i = 0; i < n; i++) a[i] = Math.round(a[i] * g); b.set(new Uint8Array(a.buffer), at + 8); } return b;
};
const draw = (score, part, volume) => {
  const x = new WebAssembly.Instance(mod, {}).exports, at = x.wav(...put(x, score), part, volume);
  if (!at) throw new Error(say(x, x.said()));
  return calm(new Uint8Array(x.memory.buffer, at, x.midis()).slice());
};
let line = Promise.resolve();
onmessage = ({ data }) => { line = line.then(() => work(data)); };
const work = async ({ id, ask, score, again, voice, volume, small: what, args }) => {
  try {
    await ready;
    if (what === 'wav') { const v = draw(...args); postMessage({ id, step: 'told', value: v }, [v.buffer]); return; }
    if (what) { if (!mirror && what !== 'whole') throw new Error('no song'); const v = await small[what](mirror, args ?? []); if (id) postMessage({ id, step: 'told', value: v }); return; }
    const x = new WebAssembly.Instance(mod, {}).exports;
    let src = score;
    if (ask) src = told(x, x.make(...put(x, ask)));
    if (again) src = told(x, x.again(...put(x, `${again}\n${score}`)));
    if (voice) src = told(x, x.revoice(...put(x, `${voice}\n${score}`)));
    postMessage({ id, step: 'mix' });
    const deck = x.open(...put(x, src), volume ? 0 : 2);
    if (!deck) throw new Error(say(x, x.said()));
    if (volume) x.set_volume(deck, volume);
    mirror = { x, deck };
    const memory = x.memory.buffer.slice(0);
    postMessage({ id, step: 'done', src, song: song(mirror), deck, memory, module: mod, volume: x.volume(deck) }, [memory]);
  } catch (e) {
    postMessage({ id, step: 'fail', why: String(e.message || e) });
  }
};
