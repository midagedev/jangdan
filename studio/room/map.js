// 편곡 지도: 층(파트)이 마디마다 드나드는 그림. 책상 위 화면과 확대한 편집기가 함께 쓴다.
import { LABEL } from './hand.js';
import { GROUPS, placeName } from './mind.js';
import { chordAt } from './machines.js';
export const HUE = { kick: '#e0693c', drum: '#d79a4c', bass: '#c4574a', chord: '#6fb996', arp: '#d9c46a', lead: '#ef9d6c', pad: '#5f9aa8', fx: '#97927a' };
export const say = (g, s, x, y, size, color = '#d8cfa9', align = 'left', font = LABEL) => { g.font = `${size}px ${font}`; g.textAlign = align; g.textBaseline = 'middle'; g.fillStyle = color; g.fillText(s, x, y); };
export const lanes = (M) => GROUPS.flatMap(([k]) => M.groups[k].filter((q) => q.base === q.i)).slice(0, 30);

/** 자리 계산과 그리기를 한 곳에. k는 글자 배율. */
export class SongMap {
  constructor(mind) { this.M = mind; this.back = document.createElement('canvas'); }
  layout(w, h, k) { const s = this.M.song, L = lanes(this.M), left = Math.round(74 * k), top = Math.round(40 * k), bot = Math.round(26 * k); return { L, left, top, bot, bar: (w - left - 10 * k) / s.bars, row: (h - top - bot) / Math.max(1, L.length) }; }
  draw(g, w, h, k = 1, o = {}) {
    const M = this.M, s = M.song; if (!s) { g.fillStyle = '#0d2420'; g.fillRect(0, 0, w, h); return; }
    const mark = `${M.version} ${w} ${h} ${k} ${o.edit ?? 0} ${[...M.gone.mute].join()}|${[...M.gone.solo].join()}|${[...M.gone.part].join()}`, a = this.layout(w, h, k); this.a = a;
    if (mark !== this.mark) { this.mark = mark; this.back.width = w; this.back.height = h; this.#still(this.back.getContext('2d'), w, h, k, a); }
    g.drawImage(this.back, 0, 0); const X = (b) => a.left + b * a.bar;
    if (M.around) { g.fillStyle = 'rgba(255,176,103,.13)'; g.fillRect(X(M.around[0]), 0, (M.around[1] - M.around[0]) * a.bar, h - a.bot); g.fillStyle = '#ffb067'; g.fillRect(X(M.around[0]), 0, (M.around[1] - M.around[0]) * a.bar, 3 * k); }
    const now = s.sections[M.place ?? 0]; if (now) { g.strokeStyle = '#ffb067'; g.lineWidth = 2 * k; g.strokeRect(X(now.start) + k, 5 * k, now.bars * a.bar - 2 * k, a.top - 14 * k); }
    if (M.next !== null && M.next !== undefined) { if (Math.abs(M.bar - M.next) < 1 || !M.playing) M.next = null; else if (Math.floor(performance.now() / 220) % 2) { g.fillStyle = 'rgba(255,220,160,.45)'; const t = s.sections.find((x) => x.start === M.next); g.fillRect(X(M.next), 5 * k, (t?.bars ?? 1) * a.bar, a.top - 14 * k); } }
    a.L.forEach((q, i) => { if (q.hit > 0.06) { g.fillStyle = `rgba(255,236,196,${q.hit * 0.8})`; g.fillRect(X(M.bar) + 1, a.top + i * a.row + a.row * 0.16, a.bar - 2, a.row * 0.68); } });
    const x = X(M.tick / s.bar); g.fillStyle = '#fff2cf'; g.fillRect(x - k, 4 * k, 2 * k, h - a.bot); g.beginPath(); g.moveTo(x - 6 * k, 2 * k); g.lineTo(x + 6 * k, 2 * k); g.lineTo(x, 11 * k); g.fill();
    say(g, `${(M.bar ?? 0) + 1}/${s.bars}`, a.left - 8 * k, h - a.bot / 2, 14 * k, '#7fb39a', 'right'); say(g, chordAt(s, M.tick), X(0) + 4 * k, h - a.bot / 2, 16 * k, '#ffb067'); say(g, s.title, w - 12 * k, h - a.bot / 2, 15 * k, '#d8cfa9', 'right');
  }
  #still(g, w, h, k, a) {
    const M = this.M, s = M.song; g.fillStyle = '#0e2722'; g.fillRect(0, 0, w, h); const X = (b) => a.left + b * a.bar;
    // 차오르는 정도
    g.fillStyle = 'rgba(120,190,160,.10)'; g.beginPath(); g.moveTo(a.left, h - a.bot); for (let b = 0; b < s.bars; b++) { const y = h - a.bot - M.energy[b] * (h - a.top - a.bot); g.lineTo(X(b), y); g.lineTo(X(b + 1), y); } g.lineTo(X(s.bars), h - a.bot); g.fill();
    s.sections.forEach((x, i) => { g.fillStyle = i % 2 ? '#1c4239' : '#235046'; g.fillRect(X(x.start) + 1, 6 * k, x.bars * a.bar - 2, a.top - 16 * k); const n = placeName(x.name), wide = x.bars * a.bar; g.save(); g.beginPath(); g.rect(X(x.start), 0, wide, a.top); g.clip(); const size = Math.min(15 * k, Math.max(9 * k, wide / Math.max(2, n.length) * 0.92)); if (wide > 15 * k) say(g, n, X(x.start) + wide / 2, a.top / 2 - 1.5 * k, size, '#cfe5cf', 'center'); g.restore(); g.fillStyle = 'rgba(160,210,180,.14)'; g.fillRect(X(x.start), a.top - 6 * k, 1, h - a.top - a.bot + 6 * k); });
    a.L.forEach((q, i) => {
      const y = a.top + i * a.row, off = M.gone.part.has(q.i) || !M.heard(q.group); g.fillStyle = i % 2 ? 'rgba(255,255,255,.018)' : 'rgba(0,0,0,.07)'; g.fillRect(0, y, w, a.row); say(g, q.name, a.left - 8 * k, y + a.row / 2, Math.min(15 * k, a.row * 0.78), off ? '#56736a' : '#c9d9bf', 'right');
      const top = Math.max(1, ...q.bars); g.fillStyle = HUE[q.group]; for (let b = 0; b < s.bars; b++) if (q.bars[b]) { g.globalAlpha = (off ? 0.2 : 0.5) + (off ? 0.1 : 0.5) * Math.sqrt(q.bars[b] / top); g.fillRect(X(b) + 0.5, y + a.row * 0.16, Math.max(1, a.bar - 1), a.row * 0.68); } g.globalAlpha = 1;
    });
  }
}
