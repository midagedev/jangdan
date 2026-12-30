// 동네의 짜임. 곡의 씨앗과 장르가 물길, 큰길, 꼴의 섞임을 정하고, 악기가 제 구역의 성격을 정한다.
// 킥은 공장과 창고, 하이햇은 다닥다닥한 작은 집, 베이스는 낮고 긴 판, 길게 끄는 소리는 안뜰 있는 단지, 가락은 뾰족한 탑과 박공지붕.
import { TURN, PX, PZ } from './look.js';
import { district, cut, FAR } from './life.js';
import { dice } from './vary.js';
import { lots as sites, mall, over, world, RING } from './lots.js';
const cs = Math.cos(TURN), sn = Math.sin(TURN), clamp = (x, a, b) => Math.max(a, Math.min(b, x)), mod = (a, n) => ((a % n) + n) % n;
/** 길의 반너비: 아홉 줄마다 큰길, 세 줄마다 넓은 길 */
export const wide = (i) => (mod(i, 9) === 0 ? 6.4 : mod(i, 3) === 0 ? 3.7 : 1.7);
export const SX = 64, SZ = 64;   // 큰 블록(세 칸×세 칸)의 표
// 꼴의 몫: box gable tank ell court terrace slab step church glass dome | 빈 터, 큰 덩어리, 나무, 간판, 굴뚝, 높이, 야자수
const STYLE = {
  house:      { mix: [5, 1, 3, 2, 1, 2, 1, 1, 0, 0, 0], open: 0.14, big: 0.42, tree: 0.5, sign: 0.10, stack: 0.10, h: 1.0 },
  electronica:{ mix: [2, 4, 0, 2, 3, 4, 0, 1, 0, 1, 0], open: 0.30, big: 0.32, tree: 1.1, sign: 0, stack: 0, h: 0.80, lamp: 0.55 },
  twostep:    { mix: [4, 2, 1, 2, 0, 0, 5, 0, 0, 0, 0], open: 0.05, big: 0.46, tree: 0.12, sign: 0.02, stack: 0.03, h: 0.85, rail: 0.6 },
  aria:       { mix: [2, 3, 0, 2, 2, 6, 0, 1, 2, 2, 3], open: 0.32, big: 0.34, tree: 0.9, sign: 0, stack: 0, h: 0.80, lamp: 0.3 },
  vesper:     { mix: [2, 3, 0, 2, 2, 6, 0, 1, 2, 2, 3], open: 0.32, big: 0.34, tree: 0.9, sign: 0, stack: 0, h: 0.90, lamp: 0.3 },
  lofi:       { mix: [1, 9, 1, 2, 1, 2, 0, 0, 1, 1, 0], open: 0.22, big: 0.24, tree: 1.0, sign: 0.03, stack: 0.03, h: 0.72 },
  synthwave:  { mix: [9, 0, 0, 1, 0, 1, 3, 1, 0, 1, 1], open: 0.12, big: 0.40, tree: 0.9, sign: 0.14, stack: 0, h: 1.15, palm: 1 },
  dubstep:    { mix: [4, 0, 3, 2, 1, 0, 5, 1, 0, 0, 0], open: 0.10, big: 0.52, tree: 0.2, sign: 0.05, stack: 0.4, h: 1.15 },
  futurebass: { mix: [2, 3, 1, 2, 2, 5, 0, 1, 1, 2, 2], open: 0.24, big: 0.42, tree: 0.9, sign: 0.10, stack: 0, h: 0.95 },
  trance:     { mix: [3, 0, 0, 1, 3, 3, 2, 3, 0, 2, 3], open: 0.20, big: 0.46, tree: 0.5, sign: 0.06, stack: 0, h: 1.1 },
  dnb:        { mix: [5, 1, 5, 2, 1, 0, 4, 0, 0, 0, 0], open: 0.08, big: 0.36, tree: 0.2, sign: 0.16, stack: 0.15, h: 1.15 },
  techno:     { mix: [4, 1, 2, 1, 0, 0, 4, 0, 0, 1, 0], open: 0.10, big: 0.66, tree: 0.12, sign: 0.03, stack: 1.0, h: 1.0 },
  trap:       { mix: [5, 1, 3, 3, 1, 1, 2, 0, 1, 0, 1], open: 0.16, big: 0.36, tree: 0.6, sign: 0.20, stack: 0.05, h: 0.95, palm: 1 },
  ambient:    { mix: [1, 6, 0, 1, 1, 3, 0, 0, 2, 3, 1], open: 0.50, big: 0.34, tree: 1.5, sign: 0, stack: 0, h: 0.62 },
  chiptune:   { mix: [3, 0, 1, 1, 0, 1, 0, 10, 0, 0, 0], open: 0.16, big: 0.36, tree: 0.6, sign: 0.10, stack: 0, h: 0.95 },
  vocaloid:   { mix: [7, 0, 4, 1, 0, 2, 1, 2, 0, 1, 1], open: 0.08, big: 0.28, tree: 0.3, sign: 0.70, stack: 0, h: 1.1 },
};
const NAME = ['box', 'gable', 'tank', 'ell', 'court', 'terrace', 'slab', 'step', 'church', 'glass', 'dome'];
/** 악기의 성격: 섞는 꼴, 큰 덩어리의 꼴, 한 칸을 나누는 수 */
const KIND = {
  kick: { mix: { gable: 2, box: 2, drum: 2 }, big: ['plant', 'plant', 'depot'], many: 0.92, cut: [1, 1], h: 0.85 }, bass: { mix: { slab: 3, box: 3 }, big: ['estate', 'depot'], many: 0.80, cut: [1, 1], h: 0.70 },
  hat: { mix: { gable: 6, box: 2, tank: 1 }, big: ['park'], many: 0.10, cut: [3, 2], h: 0.62 }, pad: { mix: { court: 4, ell: 2, terrace: 1 }, big: ['court', 'court', 'hall'], many: 0.75, cut: [1, 1], h: 0.95 },
  hit: { mix: { step: 3, terrace: 3, tank: 1 }, big: ['mall', 'field'], many: 0.45, cut: [2, 1], h: 1.0 }, tune: { mix: { church: 3, gable: 4, tank: 1 }, big: ['hall', 'park'], many: 0.28, cut: [2, 1], h: 1.15 },
};
const SLOPE = Math.tan(TURN);   // 물길은 격자의 세로줄과 나란하다
export const shoreAt = (w, X, Z) => { const [z0, amp, ph, hw] = w.river, a = Math.abs(Z - (z0 + amp * Math.sin(X * 0.0068 + ph) + X * w.tilt)) - hw, [c, wob, p2, cw] = w.canal, Zr = z0 + amp * Math.sin(X * 0.0068 + ph) + X * w.tilt, b = cw > 0 && Z > Zr ? Math.abs(X - (c - Z * SLOPE + wob * Math.sin(Z * 0.021 + p2))) - cw : 1e3, [dx, dz, da, dw] = w.dia, d = dw > 0 && Z < Zr ? Math.abs((X - dx) * Math.cos(da) + (Z - dz) * Math.sin(da)) - dw : 1e3; return { water: Math.min(a, b), road: d, river: a, far: Z - Zr }; };
/** 땅의 큰 선: 강, 물길, 빗긴 큰길(강 건너에만), 탑으로 가는 가로수 길. 탑의 블록은 어느 것도 지나가지 않는다. */
export function waters(key, genre, spots, tall) {
  const r = dice(key + '~' + genre), wet = genre === 'ambient' ? 1.5 : 1, L = sites(tall), front = mall(tall, tall ? [0, 2, 4][Math.floor(r() * 3)] : Math.floor(r() * 5));
  const w = { river: [-(tall ? 440 : 468) - 26 * r(), 26 + 22 * r(), r() * 6.28, (tall ? 20 : 25) * wet * (0.85 + 0.3 * r())], tilt: (r() - 0.5) * 0.10, canal: [0, 0, 0, 0], dia: [spots[Math.floor(r() * 5)].x * 1.4, -540, (r() < 0.5 ? 1 : -1) * (0.45 + 0.4 * r()), tall ? 4 : 5.5], mall: front };
  const edge = [...L, front].flatMap((b) => Array.from({ length: 9 }, (_, i) => i / 4 - 1).flatMap((q) => [[q, -1], [q, 1], [-1, q], [1, q], [q, 0]]).map(([a, c]) => world(b.x + a * (b.hx + RING), b.z + c * (b.hz + RING)))), clear = () => Math.min(...edge.map(([X, Z]) => shoreAt(w, X, Z).water));
  for (let n = 0; n < 60 && clear() < 5; n++) w.river[0] -= 4;   // 강이 블록에 닿으면 물러난다
  // 물길: 블록 사이 빈 세로줄 가운데 하나로
  if (r() < 0.8 || wet > 1) { const free = []; for (let i = -34; i < 24; i++) if (![...L, front].some((b) => i + 1 >= b.i && i <= b.i + b.n)) free.push(i); const hw = (tall ? 4.5 : 7.5) * (wet > 1 ? 1.25 : 1); free.sort((a, b) => Math.abs((a + 0.5) * PX + sn * 300 + 0) - Math.abs((b + 0.5) * PX + sn * 300)); for (let n = 0; n < 12 && free.length; n++) { const i = free.splice(Math.floor(r() * Math.min(free.length, 6)), 1)[0]; w.canal = [((i + 0.5) * PX) / cs, tall ? 0.8 : 1.6, r() * 6.28, hw]; if (clear() > 1) break; w.canal[3] = 0; } }
  return w;
}
/** 동네를 짠다. 몇 프레임에 나눠 돌 수 있게 줄마다 쉬어 간다. */
export function* plan(key, genre, spots, tall, slots, w) {
  const S = STYLE[genre] ?? STYLE.house, r = dice(key + '#' + genre), jit = S.mix.map((x) => x * (0.35 + 1.5 * r())), star = Math.floor(r() * NAME.length); if (S.mix[star]) jit[star] *= 2.6;
  const out = {}, land = new Uint8Array(SX * SZ * 4), count = [0, 0, 0, 0, 0]; for (const o of slots) count[o.t]++; const kinds = {}; for (const o of slots) kinds[o.t + '.' + o.s] = o.form;
  const height = 0.85 + 0.35 * r(), spread = 0.25 + 0.6 * r(), hub = [(r() - 0.5) * (tall ? 200 : 620), -(560 + 110 * r())], hub2 = [-hub[0] + (r() - 0.5) * 200, -(640 + 90 * r())];
  let own = [-1, 0, 0, 0]; const LOTS = sites(tall), M = w.mall, KEEP = [...LOTS, M];
  // 길의 반너비. 탑의 블록에 닿은 줄은 둘레 길만큼 넓다
  const roadX = (i, j) => LOTS.some((b) => (i === b.i || i === b.i + b.n) && j >= b.j && j < b.j + b.n) ? Math.max(RING, wide(i)) : wide(i), roadZ = (i, j) => LOTS.some((b) => (j === b.j || j === b.j + b.n) && i >= b.i && i < b.i + b.n) ? Math.max(RING, wide(j)) : wide(j);
  const draw = (mix) => { let sum = 0; for (const k in mix) sum += mix[k]; let x = r() * sum; for (const k in mix) if ((x -= mix[k]) < 0) return k; return 'box'; }, base = Object.fromEntries(NAME.map((n, i) => [n, jit[i]]));
  // 격자 자리(x,z), 폭 깊이 높이. kind: 0 네모 창, 1 작은 창, 2 가로띠, 3 나무, 4 창 없음, 5 탑
  const put = (form, x, z, ww, d, hh, { y0 = 0, kind = Math.floor(r() * 3), turn = 0, seed = r(), free = false } = {}) => { const X = cs * x - sn * z, Z = sn * x + cs * z; if (!free) { const R = Math.max(ww, d) * 0.5, q = shoreAt(w, X, Z); if (q.water < R + 1.5 || q.road < R + 0.5) return false; const q2 = Math.abs(Math.sin(turn)) > 0.7 ? [d / 2, ww / 2] : [ww / 2, d / 2]; for (const b of LOTS) if (over(b, x, z, q2[0], q2[1], RING)) return false; if (over(M, x, z, q2[0], q2[1])) return false; }
    let o = own; if (own[0] >= 0 && own[0] < 8) { const q = district(X, Z, spots, tall); if (q.t === own[0] && !q.side) o = [own[0], q.a, own[2], own[3]]; } (out[form] ??= []).push(X, Z, ww, hh, d, y0, seed, kind, turn, o[0], o[1], o[2], o[3]); return true; };
  const tree = (x, z, s = 1, free = false) => { const a = (S.palm ? 5.5 : 3.2) * (0.7 + 0.7 * r()) * s; return put(S.palm && r() < 0.7 ? 'palm' : 'tree', x, z, S.palm ? a * 0.8 : a * 0.8, S.palm ? a * 0.8 : a * 0.8, a * (S.palm ? 1.5 : 1.1), { kind: 3, turn: r() * 6, free }); };
  // 옥상: 물탱크, 환기구, 간판, 빨랫줄
  const roof = (x, z, ww, d, hh) => { if (own[0] < 0) return; const y0 = hh; if (r() < 0.45) put('box', x + ww * 0.22 * (r() - 0.5), z - d * 0.15, 1.4 + 1.6 * r(), 1.2 + 1.2 * r(), 0.8 + r(), { y0, kind: 4, free: true }); if (r() < S.sign) put('sign', x, z + d * 0.36, Math.min(ww * 0.8, 9), 1, 2.6 + 1.8 * r(), { y0, kind: 4, free: true }); else if (r() < 0.07) for (let i = 0; i < 3; i++) put('box', x + (i - 1) * 1.1, z + d * 0.2, 0.8, 0.1, 0.9, { y0: y0 + 0.7, kind: 6, free: true }); };
  const one = (form, x, z, ww, d, hh) => { if (form === 'church') { const a = Math.min(ww, d * 1.4); hh = Math.min(hh * 1.9, 26); if (put(form, x, z, a, a * 0.62, hh, { kind: 0 })) tree(x + ww * 0.3, z + d * 0.45); return; } if (form === 'gable') hh = clamp(hh * 0.8, 3.2, Math.max(ww, d) * 0.85); if (form === 'glass') hh = Math.min(hh * 0.5, 5.5); if (form === 'dome' || form === 'drum') { const a = Math.min(ww, d); put(form, x, z, a, a, form === 'dome' ? a * 0.8 : Math.min(hh, a * 0.75), { kind: 0 }); return; } if (form === 'court') hh = Math.min(hh, 13); if (put(form, x, z, ww, d, hh) && (form === 'box' || form === 'ell' || form === 'step')) roof(form === 'ell' ? x - ww * 0.28 : x, z, form === 'box' ? ww : ww * 0.4, form === 'box' ? d : d * 0.4, hh); };
  const LOT = { // 세 칸을 묶은 큰 자리. L, D는 자리의 폭과 깊이
    // 빈 승강장 셋과 그 사이에 선 막차 하나
    station: (x, z, L, D) => { const last = Math.floor(r() * 2); for (let i = 0; i < 3; i++) put('platform', x, z + D * (i - 1) * 0.36, L * 0.98, D * 0.19, 4.6, { kind: 8 }); put('train', x + L * (r() - 0.5) * 0.16, z + D * (last - 0.5) * 0.36, L * 0.78, D * 0.10, 4.2, { kind: 8 }); },
    plant: (x, z, L, D, k) => { put('saw', x - L * 0.22, z - D * 0.12, L * 0.50, D * 0.66, 9 + 4 * r(), { kind: 1 }); put('gable', x + L * 0.26, z - D * 0.24, L * 0.38, D * 0.42, 8 + 3 * r(), { kind: 4 }); for (let i = 0; i < 3; i++) put('drum', x + L * (0.13 + 0.14 * i), z + D * 0.18, 5.4, 5.4, 5 + 3 * r()); const n = S.stack > 0.5 ? 2 : r() < 0.6 ? 1 : 0; for (let i = 0; i < n; i++) put('stack', x + L * (0.10 + 0.09 * i), z - D * 0.42, 3, 3, 24 + 10 * r(), { kind: 4 }); put('box', x - L * 0.1, z + D * 0.38, L * 0.6, D * 0.12, 4, { kind: 2 }); },
    depot: (x, z, L, D) => { const n = 3; for (let i = 0; i < n; i++) put('gable', x, z + D * ((i + 0.5) / n - 0.5), L * 0.92, (D / n) * 0.86, 6.5 + 2 * r(), { kind: 4 }); },
    estate: (x, z, L, D, k) => { for (let i = 0; i < 3; i++) { put('slab', x + L * 0.03 * (i - 1), z + D * ((i + 0.4) / 3 - 0.5), L * 0.88, D * 0.15, (9 + 5 * r()) * k * 1.2, { kind: 2 }); for (let q = 0; q < 5; q++) if (r() < S.tree) tree(x + L * ((q + 0.5) / 5 - 0.5), z + D * ((i + 0.78) / 3 - 0.5), 0.9); } },
    court: (x, z, L, D, k) => { put('court', x - L * 0.17, z, L * 0.62, D * 0.90, (9 + 5 * r()) * k, { kind: 0 }); put('ell', x + L * 0.33, z - D * 0.18, L * 0.28, D * 0.5, (8 + 6 * r()) * k); put('dome', x + L * 0.33, z + D * 0.29, D * 0.3, D * 0.3, D * 0.24, { kind: 0 }); for (let i = 0; i < 6; i++) tree(x - L * 0.17 + (r() - 0.5) * L * 0.26, z + (r() - 0.5) * D * 0.4, 0.9); },
    hall: (x, z, L, D) => { put('dome', x - L * 0.05, z - D * 0.08, D * 0.62, D * 0.62, D * 0.46, { kind: 0 }); put('church', x + L * 0.36, z - D * 0.05, 11, 7, 24 + 5 * r(), { kind: 0, turn: Math.PI / 2 }); for (let i = 0; i < 9; i++) tree(x + L * ((i + 0.5) / 9 - 0.5), z + D * 0.42); for (let i = 0; i < 4; i++) tree(x - L * 0.44, z + D * (i / 4 - 0.4)); },
    mall: (x, z, L, D, k) => { put('terrace', x - L * 0.2, z, L * 0.54, D * 0.86, (13 + 6 * r()) * k, { kind: 2 }); put('step', x + L * 0.3, z - D * 0.15, L * 0.32, D * 0.55, (15 + 8 * r()) * k, { kind: 1 }); put('glass', x + L * 0.3, z + D * 0.33, L * 0.3, D * 0.2, 4.5, { kind: 0 }); },
    park: (x, z, L, D) => { for (let i = 0; i < 34; i++) { const a = r() * 6.28, q = 0.24 + 0.26 * Math.sqrt(r()); tree(x + Math.sin(a) * q * L * 0.95, z + Math.cos(a) * q * D * 0.95, 1.15); } if (r() < 0.6) put('glass', x + L * 0.3, z - D * 0.3, 11, 6, 4.5, { kind: 0 }); },
    field: (x, z, L, D) => { put('terrace', x, z - D * 0.45, L * 0.6, 5, 4.5, { kind: 4 }); for (const a of [-1, 1]) for (const b of [-1, 1]) put('box', x + a * L * 0.44, z + b * D * 0.42, 0.5, 0.5, 13, { kind: 4 }); for (let i = 0; i < 10; i++) tree(x + L * (i / 9 - 0.5) * 0.96, z + D * 0.47, 0.8); },
  };
  const TYPE = { station: 1, plant: 1, depot: 1, estate: 5, court: 5, hall: 4, mall: 4, park: 2, field: 3 };
  for (let J = -44; J < 14; J++) { let work = 0;
    for (let I = -29; I < 29; I++) {
      const x0 = I * 3 * PX + wide(I * 3) + 1, x1 = (I + 1) * 3 * PX - wide(I * 3 + 3) - 1, z0 = J * 3 * PZ + wide(J * 3) + 1, z1 = (J + 1) * 3 * PZ - wide(J * 3 + 3) - 1, mx = (x0 + x1) / 2, mz = (z0 + z1) / 2, X = cs * mx - sn * mz, Z = sn * mx + cs * mz;
      if (Z > -70 || Z < -1500 || Math.abs(X) > (tall ? 110 : 150) + (60 - Z) * (tall ? 0.52 : 1.02)) continue; work++;
      const q = district(X, Z, spots, tall), far = q.t < 0, front = !far && !q.side, back = !far && q.side, n = count[q.t] ?? 0, kn = front && n ? KIND[kinds[q.t + '.' + cut(q.a, q.d, n, tall ? 2 : 3)]] : null; own = [far ? -1 : q.t + q.side * 8, q.a, q.d, r()];
      const sh = shoreAt(w, X, Z), roomy = !KEEP.some((b) => over(b, mx, mz, 27, 22.5, 1)) && sh.water > 26 && sh.road > 26, k = S.h * height * (kn?.h ?? 1), li = (mod(J + 48, SZ) * SX + mod(I + 32, SX)) * 4;
      const p = far ? 0.05 : kn ? kn.many * (0.55 + S.big) : back ? S.big * 0.55 : S.big, open = !far && r() < S.open * (kn && kn !== KIND.kick ? 1 : 0.7); let type = null;
      if (roomy && open) type = r() < 0.25 ? 'field' : 'park'; else if (roomy && r() < p) type = kn && r() < 0.8 ? kn.big[Math.floor(r() * kn.big.length)] : genre === 'techno' || genre === 'dubstep' ? ['plant', 'plant', 'estate', 'depot'][Math.floor(r() * 4)] : ['estate', 'court', 'mall', 'hall', S.stack > 0.05 ? 'plant' : 'court'][Math.floor(r() * 5)];
      land[li + 2] = front && n ? q.t * 10 + cut(q.a, q.d, n, tall ? 2 : 3) + 1 : 0; if (type) { land[li] = TYPE[type] * 40; land[li + 1] = r() * 255; if (S.rail && type !== 'park' && r() < S.rail) { type = 'station'; land[li] = TYPE.station * 40; } LOT[type](mx, mz, x1 - x0, z1 - z0, k); continue; }
      const poor = r() < 0.5 ? 1 : 0.8, clump = 0.7 + spread * r() * 1.6;
      for (let a = 0; a < 3; a++) for (let b = 0; b < 3; b++) {
        const i = I * 3 + a, j = J * 3 + b; if (KEEP.some((q) => i >= q.i && i < q.i + q.n && j >= q.j && j < q.j + (q.m ?? q.n))) continue; const cx0 = i * PX + roadX(i, j) + 0.6, cx1 = (i + 1) * PX - roadX(i + 1, j) - 0.6, cz0 = j * PZ + roadZ(i, j) + 0.6, cz1 = (j + 1) * PZ - roadZ(i, j + 1) - 0.6; if (!far && r() < S.open * 0.35) { for (let t = 0; t < 5 * Math.min(1, S.tree); t++) tree(cx0 + r() * (cx1 - cx0), cz0 + r() * (cz1 - cz0)); continue; }
        // 앞은 크게, 뒤는 잘게
        if (S.lamp && !far && r() < S.lamp) put('lantern', (cx0 + cx1) / 2, cz1 + 0.5, (cx1 - cx0) * 0.96, 2.6, 7, { kind: 8 }); // 길가에 줄지어 건 종이등
        const [nx, nz] = far ? [1, 1] : kn ? kn.cut : front ? [r() < 0.35 ? 2 : 1, 1] : [2, r() < 0.55 ? 2 : 1], lw = (cx1 - cx0) / nx, ld = (cz1 - cz0) / nz;
        for (let u = 0; u < nx; u++) for (let v = 0; v < nz; v++) { if (r() < 0.05) continue; const x = cx0 + lw * (u + 0.5), z = cz0 + ld * (v + 0.5), ww = lw * (0.80 + 0.16 * r()), d = ld * (0.80 + 0.16 * r()), tallish = r() < 0.12 ? 1.7 : 1, hh = (far ? 9 + 11 * r() : front ? 7 + 9 * r() * clump : 4.5 + 6 * r() * clump) * k * tallish * poor; one(far ? (r() < 0.12 ? 'step' : 'farbox') : kn && r() < 0.72 ? draw(kn.mix) : draw(base), x, z, ww, d, hh); if (!far && r() < S.tree * 0.16) tree(x + lw * 0.42, z + ld * 0.44, 0.7); }
      }
    } if (work) yield; }
  // 가운데 켜: 강 건너 두 도심에 물러난 왕관의 탑들. 낮은 동네와 마천루 사이를 잇는다
  const lots = genre === 'lofi' || genre === 'ambient' || genre === 'electronica' || genre === 'aria' || genre === 'vesper' ? 9 : genre === 'twostep' ? 12 : genre === 'techno' ? 14 : 26; for (let i = 0, k = 0; i < lots * 4 && k < lots; i++) { const c = i % 3 ? hub : hub2, a = r() * 6.283, q = Math.sqrt(r()), X = c[0] + Math.sin(a) * q * (tall ? 60 : 120), Z = c[1] + Math.cos(a) * q * 70, x = Math.round((cs * X + sn * Z) / PX - 0.5) * PX + PX / 2, z = Math.round((-sn * X + cs * Z) / PZ - 0.5) * PZ + PZ / 2, s = 11 + 4 * r(); own = [15, 0.5, 0.5, r()]; const taken = (out.mid ??= []).some((p) => Math.hypot(p[0] - x, p[1] - z) < 14); if (taken || Z > w.river[0] - w.river[3] - 30) continue; if (put('mid' + Math.floor(r() * 6), x, z, s, s * 0.9, (38 + 46 * (1 - q) + 16 * r()) * (0.75 + 0.25 * S.h), { kind: 5 })) { out.mid.push([x, z]); k++; } }
  delete out.mid; yield;
  // 탑의 발밑: 낮은 받침 건물, 광장의 나무, 길가의 가로수. 그리고 탑으로 가는 가로수 길
  LOTS.forEach((b, t) => { own = [15, 0.5, 0.5, r()]; const R = spots[t].w / 2, W0 = Math.min(2.36 * R + (tall ? 5 : 9), 2 * (b.hx - RING) - 5), D0 = Math.min(2.36 * R + (tall ? 3 : 7), 2 * (b.hz - RING) - 5), h = tall ? 4.5 : 7, f = { free: true, seed: r() }; put('box', b.x, b.z, W0, D0, h, { ...f, kind: 2 }); put('box', b.x, b.z, W0 + 1.2, D0 + 1.2, 0.9, { ...f, y0: h, kind: 4 }); put('glass', b.x, b.z + D0 / 2 + 1.6, W0 * 0.34, 4, 3.4, { ...f, kind: 0 });
    const ex = b.hx - RING - 1.6, ez = b.hz - RING - 1.6, st = tall ? 5.4 : 6.6; for (let x = -ex; x <= ex + 0.1; x += (2 * ex) / Math.round((2 * ex) / st)) for (const z of [-ez, ez]) if (Math.abs(x) > 6 || z < 0) tree(b.x + x, b.z + z, tall ? 0.7 : 0.9, true); for (let z = -ez + st; z < ez - 2; z += st) for (const x of [-ex, ex]) tree(b.x + x, b.z + z, tall ? 0.7 : 0.9, true); });
  for (let z = -M.hz + 3; z < M.hz - 1; z += 6) for (const x of [-5.6, 5.6]) { own = [15, 0.5, 0.5, r()]; tree(M.x + x, M.z + z, 0.95, true); }
  yield;
  // 창가의 뒤와 옆: 드론이 돌아볼 때만 보이는 싼 상자들
  for (let J = -40; J < 16; J++) { for (let I = -26; I < 26; I++) { const mx = (I + 0.5) * 3 * PX, mz = (J + 0.5) * 3 * PZ, X = cs * mx - sn * mz, Z = sn * mx + cs * mz; if (Math.abs(X) > 1050 || Z > 560 || Z < -1420 || !(Z > -70 || Math.abs(X) > (tall ? 110 : 150) + (60 - Z) * (tall ? 0.52 : 1.02))) continue; own = [15, 0.5, 0.5, r()]; if (r() < 0.12) continue; for (let a = 0; a < 3; a++) for (let b = 0; b < 2; b++) if (r() < 0.86) put('fill', mx + (a - 1) * 15.4, mz + (b - 0.5) * 20, 9 + 4 * r(), 10 + 6 * r(), (6 + 11 * r() * r() + (r() < 0.04 ? 16 : 0) + (Z < -720 ? 9 * r() * Math.min(1, (-720 - Z) / 160) : 0)) * S.h); } }
  yield;
  // 다리: 큰길이 강을 건너는 자리의 아치
  for (let i = -72; i < 72; i += 9) { const x = i * PX; let z = null; for (let q = -700; q < 100; q += 3) { const X = cs * x - sn * q, Z = sn * x + cs * q; const s = shoreAt(w, X, Z); if (Math.abs(Z - (Z - s.far)) < 3 && Math.abs(X) < 700) { z = q; break; } } if (z !== null) { own = [15, 0.5, 0.5, 0]; put('arch', x, z, w.river[3] * 2.3, 13, 12, { kind: 4, turn: Math.PI / 2, free: true }); } }
  return { out, land };
}
