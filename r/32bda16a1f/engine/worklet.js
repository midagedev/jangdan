// 소리 실. 넘겨받은 메모리로 엔진을 세우고 블록마다 울린다. 새 곡은 다음 마디에 들어오고, 앞 곡은 여운을 마저 남긴다.
const BAR = 3840;
class Jangdan extends AudioWorkletProcessor {
  constructor() {
    super();
    this.x = null; this.beat = 0; this.next = null; this.old = null; this.on = false; this.bar = -1; this.due = null; this.was = 0; this.shut = null; this.seen = 0; this.rec = 1; this.eye = -1;
    this.port.onmessage = ({ data }) => {
      const [what, ...a] = data;
      if (what === 'deck') {
        const [module, memory, deck, on, id, at, table] = a;
        const x = new WebAssembly.Instance(module, {}).exports;
        const need = memory.byteLength - x.memory.buffer.byteLength;
        if (need > 0) x.memory.grow(Math.ceil(need / 65536));
        new Uint8Array(x.memory.buffer).set(new Uint8Array(memory));
        this.on = !!on; this.next = { x, deck, id, at, table };
        if (!this.x || !this.on || !table || table === 'here') this.change();
      } else if (what === 'record') { this.rec = a[0]; this.x?.record(this.deck, a[0]); }
      else if (what === 'watch') { this.eye = a[0]; this.x?.watch(this.deck, a[0]); }
      else if (what === 'land') this.due = a[0] === null ? null : { at: a[0], list: a[1], id: a[2] };
      else if (what === 'landed') { if (this.shut?.id === a[0]) this.shut = null; }
      else if (what === 'grip' && this.shut?.keys.has(`${a[0]} ${a[1]}`)) return; // 놓기 전에 보낸 값이 늦게 왔다
      else if (what === 'swap') {
        if (!this.x) return;
        const [chord, bytes, all] = a, at = this.x.room(bytes.length);
        new Uint8Array(this.x.memory.buffer, at, bytes.length).set(bytes); this.x.swap(this.deck, chord, at, bytes.length, all);
      } else if (this.x) { if (what === 'play') this.on = !!a[0]; this.x[what](this.deck, ...a); }
    };
  }
  change() {
    const n = this.next, was = this.x; this.next = null;
    let to = n.at ?? 0;
    if (was && n.table === 'here') to = this.x.tick(this.deck); else if (was && n.table) { const t = this.x.tick(this.deck), b = Math.floor(t / BAR); to = (n.table[Math.min(b, n.table.length - 1)] ?? 0) * BAR + (t % BAR); }
    if (was) { if (this.on) { was.leave(this.deck); this.old = { x: was, deck: this.deck, left: 1100 }; } else this.old = null; }
    this.x = n.x; this.deck = n.deck; this.x.go(this.deck, to, 0); this.x.play(this.deck, this.on ? 1 : 0); this.x.record(this.deck, this.rec); this.x.watch(this.deck, this.eye); this.seen = 0; this.bar = -1;
    this.port.postMessage({ on: n.id });
  }
  /** 정한 틱이 든 블록의 앞머리에서 손잡이를 한꺼번에 놓는다. 자리가 튀면(되풀이, 건너뛰기) 그때 놓는다. */
  land() {
    const d = this.due, t = this.x.tick(this.deck), step = t - this.was; this.was = t; if (!d) return;
    if (d.t !== undefined && this.on && step >= 0 && step < 60 && t + step <= d.at) { d.t = t; return; }
    if (d.t === undefined && t < d.at) { d.t = t; return; }
    this.due = null; for (const [p, k, v] of d.list) this.x.grip(this.deck, p, k, v);
    this.shut = { id: d.id, keys: new Set(d.list.map(([p, k]) => `${p} ${k}`)) }; this.port.postMessage({ landed: d.id });
  }
  process(_, [out]) {
    if (!this.x) return true;
    if (this.next) { const b = Math.floor(this.x.tick(this.deck) / BAR); if (this.bar >= 0 && b !== this.bar) this.change(); else this.bar = b; }
    this.land();
    const at = this.x.block(this.deck), b = new Float32Array(this.x.memory.buffer, at, 256), [l, r] = out;
    for (let i = 0; i < l.length; i++) { l[i] = b[2 * i]; if (r) r[i] = b[2 * i + 1]; }
    if (this.old) {
      const o = this.old, q = new Float32Array(o.x.memory.buffer, o.x.block(o.deck), 256), g = Math.min(1, o.left / 400);
      for (let i = 0; i < l.length; i++) { l[i] += q[2 * i] * g; if (r) r[i] += q[2 * i + 1] * g; }
      if (--o.left <= 0) this.old = null;
    }
    // 적힌 움직임이 바뀌었으면 글로 알린다.
    if (this.beat % 48 === 0) { const m = this.x.moved(this.deck); if (m !== this.seen) { this.seen = m; const n = this.x.moves(this.deck); this.port.postMessage({ moves: new Uint8Array(this.x.memory.buffer, this.x.text(), n).slice() }); } }
    if (this.eye >= 0 && this.beat % 12 === 3) { const s = this.x.scope(this.deck); this.port.postMessage({ scope: new Float32Array(this.x.memory.buffer, s, this.x.states()).slice(), of: this.eye }); }
    // 화면에는 1초에 예순 번쯤이면 된다.
    if (++this.beat % 6 === 0) {
      const s = this.x.state(this.deck);
      this.port.postMessage(new Float32Array(this.x.memory.buffer, s, this.x.states()).slice());
    }
    return true;
  }
}
registerProcessor('jangdan', Jangdan);
