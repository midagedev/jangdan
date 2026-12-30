// 악보를 다섯 채의 창으로 읽는다. 층 = 열여섯 박, 줄 = 북의 갈래나 음의 높이.
const DRUM = [/kick|tap|sub/, /snare|clap|snap|rim|tom|conga|fill/, /hat|shaker|ride|metal/], AIR = /crash|rise|riser|fall|swell|climb|radio|far|shout|boom/, TUNE = /violin|second|lead|song|twin|voice|harmony|line|reply|melody|crown|gem/, HARM = /bass|sub|keys|pad|stab|piano|strings|bows|gallop|cello|wall|choir|bed|bloom|gate|gt|chop|harp|grr|talk|bite|zap/;
export const hash = (a, b = 0) => { const x = Math.sin(a * 127.1 + b * 311.7) * 43758.5; return x - Math.floor(x); };
export function read(song) {
  const G = [[], [], [], [], []], bars = song.bars, B = Array.from({ length: 5 }, () => Array.from({ length: bars }, () => new Float32Array(64))), cl = (x) => Math.max(0, Math.min(3, x));
  song.parts.forEach((p, i) => G[AIR.test(p.name) ? 3 : p.drum ? 0 : TUNE.test(p.name) ? 2 : HARM.test(p.name) ? 1 : 3].push(i));
  for (let r = 0; r < 4; r++) { let lo = 1e9, hi = -1e9; for (const p of G[r]) if (!song.parts[p].drum) for (const n of song.parts[p].notes) { lo = Math.min(lo, n[2]); hi = Math.max(hi, n[2]); }
    for (const p of G[r]) { const q = song.parts[p]; for (const [at, dur, pitch, vel] of q.notes) { const bar = Math.floor(at / song.bar), step = Math.floor((at % song.bar) / (song.bar / 16)); if (bar >= bars) continue; const k = q.drum ? DRUM.findIndex((d) => d.test(q.name)) : -1, col = q.drum ? (k < 0 ? 3 : k) : cl(Math.floor(((pitch - lo) / Math.max(1, hi - lo + 1)) * 4)), o = B[r][bar];
      o[step * 4 + col] = Math.max(o[step * 4 + col], 0.55 + vel * 0.45); if (!q.drum) for (let s = 1; s < Math.min(16 - step, dur / (song.bar / 16)); s++) o[(step + s) * 4 + col] ||= 0.42; } } }
  return { G, B };
}
