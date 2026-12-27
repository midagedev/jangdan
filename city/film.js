// 찍기: 놀이와 같은 도시를 대본대로 돌린다. 시계는 밖에서 돌리고, 악보는 film.json(찍을 때만 곁들인다).
import { read } from './score.js';
import { NAMES } from './city.js';
const { City } = await import('./city.js'), q = new URLSearchParams(location.search), song = await (await fetch('film.json')).json();
const city = (window.city = new City(document.getElementById('c'), { genre: q.get('look') || 'house' })), { G, B } = read(song), beat = 60 / song.tempo, BAR = song.bar;
const n = (b) => [0, 1, 2].reduce((a, r) => a + B[r][b].filter((v) => v > 0.5).length, 0), busy = song.sections.map((s) => { let x = 0; for (let b = s.start; b < s.start + s.bars; b++) x += n(b); return x / s.bars; }), top = Math.max(...busy), full = busy.map((x) => x / top);
const eq = (t) => Float32Array.from({ length: 64 }, (_, i) => { const c = i % 4, p = (t / 960) % 1, h = [15 * (1 - p) ** 0.7, 11 - 4 * Math.abs(p - 0.5), 9 + 3 * Math.sin(t / 700), 6 + 5 * (1 - ((t / 480) % 1))][c]; return 16 - (i >> 2) <= h ? 1 : 0; });
const tale = (bar) => Float32Array.from({ length: 64 }, (_, i) => { const k = Math.floor(((i >> 2) * full.length) / 16), s = song.sections[k]; return i % 4 < Math.max(1, Math.round(full[k] * 4)) ? (bar >= s.start && bar < s.start + s.bars ? 1 : 0.42) : 0; });
const face = (i, tick) => { const bar = Math.floor(tick / BAR) % song.bars; return i === 3 ? eq(tick) : i === 4 ? tale(bar) : B[i][bar]; };
city.life.read(song, G, full); const KEY = q.get('key') || 'summer-rhythm', LK = q.get('look') || 'house'; city.vary(KEY + '-before', LK, 0, true); city.want = 0; city.beat = beat; city.song = song; city.full = full; let base = 0, t0 = 0, dark = false;
city.from = (bar) => { base = bar * BAR; t0 = city.t; }; // 이 마디부터 울린다
const stops = [2, 0, 4, 1, 3]; let cues = [];
/** 레버에서 터짐까지: 8박부터 두 박마다 하나, 16박에 터진다. 8~16박 = 곡의 a마디부터, 그 뒤 = b마디부터 */
city.demo = (a = 18, b = 32) => { const z = (city.zero = city.t); cues = [[1.5, () => (city.want = 1)], [2.9, () => { city.calm = 0; city.spin([0, 1, 2, 3, 4]); for (let i = 0; i < 5; i++) { city.life.raze(i); city.life.build(i, city.t + 1.1); } city.vary(KEY, LK, city.t + 0.45); }], [3.4, () => (city.want = 0)], [5.2, () => { base = (a - 2) * BAR + 0; t0 = z + 0 * beat; }], [5.5, () => stops.forEach((i, k) => city.land(i, z + (8 + 2 * k) * beat, null))], [6.2, () => (city.calm = 1)], [16, () => { base = b * BAR; t0 = z + 16 * beat; city.dusk = 8 * beat; city.burst(city.t); city.finale(city.t); }]]; };
city.run = (dt) => { for (const c of cues) if (!c[2] && city.t >= city.zero + c[0] * beat - 1e-6) { c[2] = 1; c[1](); } city.pull += (city.want - city.pull) * Math.min(1, dt * (city.want ? 7 : 16)); city.tick = base + ((city.t - t0) / beat) * 960; for (const a of city.tw.all) { const f = face(a.i, city.tick); a.next = f; if (a.on) city.tw.set(a.i, f); } city.step(dt); };
city.shoot = (to, fps = 60) => { while (city.t < to - 1e-6) city.run(1 / fps); city.draw(); };
