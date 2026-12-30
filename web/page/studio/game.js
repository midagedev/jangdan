// 곡에서 채보를 뽑고 손을 잰다. 그림을 모른다.
export const LANES = ['beat', 'bass', 'chords', 'melody'], KEYS = ['d', 'f', 'j', 'k'];
/** 마디마다 몇 번 치게 할까(2초짜리 마디 기준), 한 레인과 전체의 가장 짧은 간격(16분음표), 한꺼번에 몇 개. */
export const LEVELS = { Easy: { per: 4.5, lane: 4, any: 3, both: 1 }, Normal: { per: 7.5, lane: 2, any: 2, both: 2 }, Hard: { per: 13, lane: 2, any: 1, both: 2 } };
/** 센 박, 센 음, 가락부터 고른다. 같은 곡이면 늘 같은 채보다. */
export function chart(song, G, level, from) {
  const L = LEVELS[level], cell = song.bar / 16, secs = (240 / song.tempo), out = [], quota = Math.max(3, Math.round(L.per * secs / 2)), lead = {};
  // 가락은 마디마다 가장 바쁜 한 파트만 따라간다.
  for (let b = from; b < song.bars; b++) {
    const all = [];
    LANES.forEach((l, k) => {
      const notes = G[l].bars[b] ?? [], by = new Map(); let main = null;
      if (l === 'melody') { const n = new Map(); for (const x of notes) n.set(x.i, (n.get(x.i) ?? 0) + 1 + (x.i === lead[l] ? 0.5 : 0)); main = [...n].sort((x, y) => y[1] - x[1])[0]?.[0]; lead[l] = main; }
      for (const x of notes) { if (l === 'melody' && x.i !== main) continue; const role = song.parts[x.i].role; if (l === 'beat' && (role === 'hat' || role === 'perc' || role === 'fx') && level !== 'Hard') continue; const c = Math.round((x.s - b * song.bar) / cell); if (c > 15) continue; const v = x.v + (l === 'beat' && role === 'hat' ? -0.7 : 0); by.set(c, Math.max(by.get(c) ?? -9, v)); }
      for (const [c, v] of by) all.push({ at: b * song.bar + c * cell, c, k, w: v + (c % 4 === 0 ? 0.55 : c % 2 === 0 ? 0.2 : -0.15) + (l === 'melody' ? 0.75 : l === 'chords' ? 0.25 : l === 'bass' ? 0.1 : 0.15) });
    });
    // 한 레인에 몰리지 않게, 고를 때마다 그 레인의 무게를 조금 던다.
    const got = [0, 0, 0, 0], here = [];
    while (here.length < quota && all.length) {
      let best = 0; for (let i = 1; i < all.length; i++) if (all[i].w - got[all[i].k] * 0.16 > all[best].w - got[all[best].k] * 0.16 + 1e-6) best = i; const x = all.splice(best, 1)[0], near = out.slice(-8).concat(here), gap = (y) => Math.abs(y.at - x.at) / cell;
      if (near.some((y) => (y.k === x.k ? gap(y) < L.lane - 0.01 : gap(y) > 0.01 && gap(y) < L.any - 0.01)) || near.filter((y) => gap(y) < 0.01).length >= L.both) continue; here.push({ at: x.at, k: x.k, done: null }); got[x.k]++;
    }
    out.push(...here.sort((x, y) => x.at - y.at));
  }
  return out;
}
export class Run {
  score = 0; combo = 0; best = 0; hits = 0; perfect = 0; misses = 0; notes = []; bias = 0; #i = 0;
  constructor(level) { this.level = level; }
  /** 새 채보. 이미 지난 것과 코앞의 것은 두고 간다. */
  load(notes, tick, near) { this.notes = notes.filter((n) => n.at > tick + near); this.#i = 0; }
  /** 어긋남은 밀리초. 늘 같은 쪽으로 어긋나면 기기의 늦음으로 보고 조금씩 맞춘다. */
  tap(k, tick, ms) {
    let best = null, off = 0; for (let i = this.#i; i < this.notes.length; i++) { const n = this.notes[i], d = (tick - n.at) * ms - this.bias; if (d < -150) break; if (n.k === k && !n.done && Math.abs(d) <= 135 && (!best || Math.abs(d) < Math.abs(off))) { best = n; off = d; } }
    if (!best) return null; this.bias = Math.max(-90, Math.min(140, this.bias + off * 0.09)); return this.#good(best, Math.abs(off) <= 60);
  }
  #good(n, perfect) { n.done = 'hit'; this.combo++; this.hits++; this.perfect += perfect ? 1 : 0; this.best = Math.max(this.best, this.combo); this.score += Math.round((perfect ? 100 : 60) * (1 + Math.min(this.combo, 50) / 50)); return { n, perfect }; }
  /** 지나간 것을 거둔다. free(k)가 참인 레인은 저절로 맞는다(고리가 도는 동안). */
  pass(tick, ms, free) {
    const out = []; while (this.#i < this.notes.length) { const n = this.notes[this.#i], d = (tick - n.at) * ms - this.bias; if (d < 0) break; if (!n.done && free(n.k)) { out.push({ ...this.#good(n, true), auto: true }); } else if (!n.done && d > 140) { n.done = 'miss'; this.misses++; out.push({ n, miss: true, broke: this.combo }); this.combo = 0; } else if (!n.done) break; this.#i++; } return out;
  }
  get rate() { const n = this.hits + this.misses; return n ? (this.perfect + (this.hits - this.perfect) * 0.6) / n : 0; }
  get left() { return this.notes.length - this.#i; }
}
