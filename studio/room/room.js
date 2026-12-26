// 다락방. 1은 10센티미터.
import * as T from '../lib/three.module.js';
import { NIGHT, cel } from './ink.js';
import { Kit, at, block, slab, rod, ball, spin, tube, flat } from './kit.js';
import { sheet, picture, line, ring, text, wash, rnd, box as frame, patterns, PEN, LABEL } from './hand.js';
import { sky } from './window.js';

export const TOP = 7.2, SHELF = 8.9, SLOPE = 0.524, KNEE = 9.6, BACK = -6.6, WIDE = 21.5, DOOR = 31;
export const C = { wood: '#96613f', woodDark: '#6d452f', woodRed: '#a0603c', wall: '#b5a987', slope: '#a89e83', trim: '#8c8874', floor: '#8f8a7c', iron: '#4b4d4b', cream: '#e4d6b2', ink: '#1a2022', orange: '#df6a2c', brass: '#b98a4c', green: '#46634f', brick: '#a4533a' };

export function room(scene) {
  const maps = patterns(); const k = new Kit(maps);
  // ── 그림이 붙는 물건들 ──
  const art = (key, w, h, f) => { const [c, g] = sheet(w, h); f(g, w, h); maps[key] = picture(c); };
  art('rug', 1024, 512, (g, w, h) => {
    g.fillStyle = '#fff'; g.fillRect(0, 0, w, h); g.fillStyle = '#b56a55'; g.beginPath(); g.ellipse(w / 2, h / 2, w / 2, h / 2, 0, 0, 7); g.fill();
    wash(g, 0, 0, w, h, ['#c98069', '#a05a49', '#bb7360'], 160, 120, 0.2, 1.6);
    for (const [s, c, t] of [[0.955, '#6f3a34', 4], [0.90, '#e0b892', 7], [0.86, '#6f3a34', 3], [0.56, '#e0b892', 4], [0.52, '#6f3a34', 2.4]]) { g.save(); g.translate(w / 2, h / 2); g.scale(1, h / w); ring(g, 0, 0, w / 2 * s, t, c); g.restore(); }
    for (let i = 0; i < 26; i++) { const a = i / 26 * 6.283, x = w / 2 + Math.cos(a) * w * 0.355, y = h / 2 + Math.sin(a) * h * 0.355; g.save(); g.translate(x, y); g.scale(1, 0.6); g.rotate(Math.PI / 4); g.fillStyle = i % 2 ? '#8a4a3f' : '#dcb48e'; g.fillRect(-11, -11, 22, 22); g.restore(); }
  });
  art('art1', 256, 340, (g, w, h) => { g.fillStyle = '#d9cda9'; g.fillRect(0, 0, w, h); g.fillStyle = '#23464a'; g.fillRect(22, 22, w - 44, h - 90); wash(g, 22, 22, w - 44, h - 90, ['#2d5a5c', '#1b383d'], 30, 90, 0.2, 1); g.fillStyle = '#e2a95a'; g.beginPath(); g.arc(150, 110, 36, 0, 7); g.fill(); g.fillStyle = '#12282c'; g.beginPath(); g.moveTo(22, 232); g.lineTo(80, 160); g.lineTo(130, 215); g.lineTo(180, 176); g.lineTo(234, 236); g.lineTo(234, 250); g.lineTo(22, 250); g.fill(); frame(g, 22, 22, w - 44, h - 90, 3); text(g, 'Jangdan', w / 2, h - 36, 34, '#4a3a2c', { font: PEN }); });
  art('art2', 320, 230, (g, w, h) => { g.fillStyle = '#cfc6ac'; g.fillRect(0, 0, w, h); for (let s = 0; s < 3; s++) for (let i = 0; i < 5; i++) line(g, 26, 40 + s * 62 + i * 8, w - 26, 40 + s * 62 + i * 8, 1.4, '#5b5548', 1); for (let i = 0; i < 18; i++) { const s = i % 3, x = 44 + (i * 15), y = 40 + s * 62 + (rnd() * 8 | 0) * 4; g.fillStyle = '#2b2a28'; g.beginPath(); g.ellipse(x, y, 5.5, 4, -0.4, 0, 7); g.fill(); line(g, x + 5, y, x + 5, y - 24, 1.8, '#2b2a28'); } });
  art('art3', 230, 230, (g, w, h) => { g.fillStyle = '#8f4a37'; g.fillRect(0, 0, w, h); wash(g, 0, 0, w, h, ['#a85a42', '#7a3c2d'], 30, 90, 0.2, 1); for (let i = 0; i < 5; i++) ring(g, w / 2, h / 2, 18 + i * 17, 5, i % 2 ? '#e4c08a' : '#3a201b'); });
  art('memo', 200, 200, (g, w, h) => { g.fillStyle = '#e6d28c'; g.fillRect(0, 0, w, h); ['rainy days:', 'go slow', '', '2 a.m.'].forEach((s, i) => text(g, s, 22, 40 + i * 38, 32, '#4c4130', { font: PEN, align: 'left' })); });
  for (const [i, [a, b, c]] of [['#31575a', '#e0c48c', '#17302f'], ['#b5663c', '#ecd9ac', '#5a2c1e'], ['#6c6a4c', '#d9b46c', '#2f2e20'], ['#8b4a4a', '#e2c3a4', '#3a1f22'], ['#37485c', '#c9d0c0', '#18212c']].entries()) art('lp' + i, 200, 200, (g, w, h) => { g.fillStyle = a; g.fillRect(0, 0, w, h); wash(g, 0, 0, w, h, [b, c], 16, 80, 0.12, 1); g.fillStyle = b; if (i % 3 === 0) { g.beginPath(); g.arc(100, 92, 48, 0, 7); g.fill(); g.fillStyle = a; g.fillRect(40, 92, 120, 8); g.fillRect(40, 108, 120, 7); g.fillRect(40, 122, 120, 6); } else if (i % 3 === 1) { for (let q = 0; q < 6; q++) g.fillRect(28 + q * 25, 150 - 20 - q % 3 * 26, 13, 20 + q % 3 * 26); } else { g.beginPath(); g.moveTo(34, 150); g.lineTo(100, 40); g.lineTo(166, 150); g.fill(); } line(g, 24, 172, 120, 172, 5, c); });

  // ── 껍데기 ──
  const W2 = WIDE, F = DOOR;
  k.add(flat(2 * W2 + 2, 110), at(0, 0, 48, -Math.PI / 2), { color: C.floor, map: 'floor', uv: 0.062, size: 9 });
  k.add(block(2 * W2, KNEE, 0.6, 0), at(0, KNEE / 2, BACK - 0.3), { color: C.wall, map: 'plank', uv: 0.13, size: 9 });
  k.add(block(2 * W2, 0.9, 0.35, 0.08), at(0, 0.45, BACK + 0.15), { color: C.trim, map: 'wood' });
  const S = (x, y, z = 0) => new T.Matrix4().multiplyMatrices(at(0, KNEE, BACK, SLOPE), at(x, y, z));
  const X = 8.7, Y0 = 1.35, Y1 = 15.6, L = 19.5;
  const wallBit = (x0, x1, y0, y1) => k.add(flat(x1 - x0, y1 - y0), S((x0 + x1) / 2, (y0 + y1) / 2), { color: C.slope, map: 'wall', uv: 0.075, size: 9, id: 0.21 });
  wallBit(-W2, -X, 0, L); wallBit(X, W2, 0, L); wallBit(-X, X, 0, Y0); wallBit(-X, X, Y1, L);
  const trim = { color: '#8f927e', map: 'wood', uv: 0.16 };
  for (const s of [-1, 1]) { k.add(block(0.75, Y1 - Y0 + 1.5, 0.5, 0.07), S(s * (X + 0.32), (Y0 + Y1) / 2, 0.2), { ...trim, turn: true }); k.add(block(0.16, Y1 - Y0, 1.5, 0), S(s * X, (Y0 + Y1) / 2, -0.7), { ...trim, color: '#6f7468', turn: true }); }
  k.add(block(2 * X + 2.4, 0.78, 0.5, 0.07), S(0, Y1 + 0.35, 0.2), trim); k.add(block(2 * X, 0.16, 1.5, 0), S(0, Y1, -0.7), { ...trim, color: '#6f7468' }); k.add(block(2 * X, 0.16, 1.5, 0), S(0, Y0, -0.7), trim);
  k.add(block(2 * X + 2.8, 0.42, 1.5, 0.09), at(0, KNEE + Y0 * 0.866 - 0.25, BACK + Y0 * 0.5 + 0.35), { ...trim, color: '#9b9a83' });
  for (const s of [-1, 1]) k.add(block(0.36, Y1 - Y0, 0.42, 0.06), S(s * 3.7, (Y0 + Y1) / 2, -0.75), { ...trim, turn: true });
  k.add(block(2 * X, 0.26, 0.36, 0.05), S(0, 10.6, -0.8), trim);
  // 서까래와 들보, 박공벽
  for (const s of [-1, 1]) {
    k.add(block(1.1, L, 1.0, 0.1), S(s * 12.2, L / 2, 0.45), { color: C.woodDark, map: 'wood', turn: true, uv: 0.1 });
    k.add(block(0.6, 30, 44, 0), at(s * (W2 + 0.3), 15, 12), { color: C.wall, map: 'wall', uv: 0.075, size: 9 });
    k.add(block(0.35, 0.9, 44, 0.08), at(s * (W2 - 0.1), 0.45, 12), { color: C.trim, map: 'wood' });
    k.add(block(0.4, 0.5, 40, 0.08), at(s * (W2 - 0.12), 8.6, 13.6), { color: C.trim, map: 'wood' });
  }
  k.add(block(2 * W2, 1.3, 1.2, 0.12), at(0, 24.6, 3.1), { color: C.woodDark, map: 'wood', uv: 0.1 });
  k.add(flat(2 * W2, 34), at(0, 25.3, 16, Math.PI / 2), { color: C.slope, map: 'plank', uv: 0.09, size: 9 });
  const pane = sky(); const glass = new T.Mesh(flat(2 * X, Y1 - Y0), pane.material); glass.applyMatrix4(S(0, (Y0 + Y1) / 2, -1.3)); scene.add(glass);

  // ── 책상 ──
  const D = { color: C.wood, map: 'wood', uv: 0.075 };
  k.add(block(23.6, 0.55, 9.6, 0.09), at(0, TOP - 0.275, 0.35), { ...D, size: 3 });
  k.add(block(22.4, 1.0, 0.4, 0.05), at(0, TOP - 1.05, 4.5), { ...D, color: C.woodDark });
  for (const s of [-1, 1]) for (const z of [-3.7, 4.4]) k.add(block(0.8, TOP - 0.5, 0.8, 0.08), at(s * 11.1, (TOP - 0.5) / 2, z), { ...D, color: C.woodDark, turn: true });
  k.add(block(22.8, 0.36, 3.5, 0.07), at(0, SHELF - 0.18, -3.05), { ...D, color: '#8a5638', size: 2 });
  for (const x of [-11, -4, 4, 11]) k.add(block(0.4, SHELF - TOP - 0.36, 3.2, 0.05), at(x, (SHELF + TOP - 0.36) / 2, -3.05), { ...D, color: C.woodDark });
  // 서랍
  k.add(block(5.2, 5.9, 7.4, 0.08), at(-7.7, 3.15, 0.2), { ...D, color: '#7d4f36', size: 2 });
  for (let i = 0; i < 4; i++) { k.add(block(4.7, 1.22, 0.25, 0.07), at(-7.7, 5.35 - i * 1.4, 3.98), { ...D, color: '#8e5b3d' }); k.add(tube([[-0.6, 0, 0], [-0.5, 0, 0.2], [0.5, 0, 0.2], [0.6, 0, 0]], 0.07, 10, 5), at(-7.7, 5.4 - i * 1.4, 4.1), { color: '#2e2a26', size: 0.3 }); }
  // 라디에이터
  for (let i = 0; i < 9; i++) k.add(block(0.62, 5.2, 1.0, 0.26), at(1.2 + i * 0.82, 3.3, -5.4), { color: '#9aa39b', size: 1 });
  k.add(tube([[8.4, 1.1, -5.4], [9.3, 1.1, -5.4], [9.5, 0.6, -5.4], [9.5, 0, -5.4]], 0.14, 14, 7), null, { color: '#9aa39b', size: 0.6 });
  // 의자: 비어 있다. 네 자리다.
  const st = (g, m, o) => k.add(g, new T.Matrix4().multiplyMatrices(at(-1.1, 0, 10.4, 0, 0.5), m), o);
  st(spin([[0, 0], [1.55, 0], [1.72, 0.12], [1.72, 0.42], [1.5, 0.62], [0, 0.68]], 30), at(0, 4.5, 0), { color: '#7a5038', size: 1.6 }); st(rod(0.22, 0.22, 2.6, 12), at(0, 3.3, 0), { color: C.iron, size: 0.7 }); st(rod(0.36, 0.3, 1.3, 14), at(0, 1.7, 0), { color: '#3a3d3c', size: 0.8 });
  for (let i = 0; i < 5; i++) { const a = i / 5 * 6.283; st(block(1.75, 0.24, 0.34, 0.06), at(Math.cos(a) * 0.95, 0.86, Math.sin(a) * 0.95, 0, -a, -0.16), { color: '#3a3d3c', size: 0.7 }); st(ball(0.24, 10), at(Math.cos(a) * 1.75, 0.26, Math.sin(a) * 1.75), { color: '#26292a', size: 0.5 }); }
  // 깔개
  k.add(new T.CircleGeometry(1, 48), at(1.2, 0.05, 10.6, -Math.PI / 2, 0, 0.03, 8.6, 4.5, 1), { color: '#ffffff', map: 'rug', uv: 'own', size: 3 });
  // 벽의 그림들
  const hang = (key, w, h, x, y, z, ry, tilt = 0, wood = '#5d3d2b') => { const m = at(x, y, z, 0, ry, tilt); k.add(block(w + 0.5, h + 0.5, 0.28, 0.08), m, { color: wood, map: 'wood', size: 1.4 }); k.add(flat(w, h), new T.Matrix4().multiplyMatrices(m, at(0, 0, 0.15)), { color: '#ffffff', map: key, uv: 'own', size: 0.8 }); };
  hang('art1', 3.4, 4.5, -W2 + 0.2, 15.4, 4.5, Math.PI / 2, 0.02); hang('art2', 3.4, 2.4, -W2 + 0.2, 11.6, 9.6, Math.PI / 2, -0.03, '#3f4a47'); hang('art3', 2.6, 2.6, W2 - 0.2, 15.3, 3.6, -Math.PI / 2, -0.02); hang('art2', 2.7, 1.9, W2 - 0.2, 12.4, 8, -Math.PI / 2, 0.03, '#6d452f');
  k.add(flat(1.9, 1.36), S(-10.35, 4.6, 0.06).multiply(at(0, 0, 0, 0, 0, 0.05)), { color: '#ffffff', map: 'art2', uv: 'own', size: 0.8 }); k.add(flat(1.5, 2.0), S(-10.5, 7.3, 0.06).multiply(at(0, 0, 0, 0, 0, -0.04)), { color: '#ffffff', map: 'art1', uv: 'own', size: 0.8 }); k.add(flat(1.3, 1.3), S(10.4, 9.6, 0.06).multiply(at(0, 0, 0, 0, 0, 0.06)), { color: '#ffffff', map: 'art3', uv: 'own', size: 0.8 });
  k.add(flat(1.15, 1.15), S(10.35, 4.9, 0.06).multiply(at(0, 0, 0, 0, 0, 0.07)), { color: '#ffffff', map: 'memo', uv: 'own', size: 0.8 });
  // 벽에 기댄 음반
  for (let i = 0; i < 5; i++) k.add(block(3.1, 3.1, 0.13, 0), at(-12.6 + i * 0.5, 1.62, -4.6 + i * 0.34, -0.2 - i * 0.012, 0.1 * (i % 2), 0), { color: '#ffffff', map: 'lp' + i, uv: 1 / 3.1, size: 1 });
  // 머그 하나
  const mug = (g, m, o) => k.add(g, new T.Matrix4().multiplyMatrices(at(12.05, 6.8, 3.0, 0, 2.6), m), o);
  mug(spin([[0, 0.02], [0.42, 0.02], [0.48, 0.1], [0.5, 1.12], [0.44, 1.12], [0.42, 0.92], [0, 0.9]], 22), at(), { color: '#d8d4c4', size: 0.8 }); mug(rod(0.42, 0.42, 0.02, 20), at(0, 0.95, 0), { color: '#4a2c1c', size: 0 }); mug(new T.TorusGeometry(0.31, 0.075, 7, 16, Math.PI), at(0.47, 0.58, 0, 0, 0, -Math.PI / 2), { color: '#d8d4c4', size: 0.5 });

  // ── 문틀: 첫 화면은 이 바깥이다 ──
  const door = new Kit(maps), O = 7.6, OH = 23.2, dk = { color: '#6b6a60', map: 'wood', uv: 0.08, size: 2.4 };
  door.add(block(30, 40, 0.6, 0), at(-O - 15.6, 20, F), { color: '#75725f', map: 'plank', uv: 0.09, size: 9 }); door.add(block(30, 40, 0.6, 0), at(O + 15.6, 20, F), { color: '#75725f', map: 'plank', uv: 0.09, size: 9 }); door.add(block(2 * O + 2, 20, 0.6, 0), at(0, OH + 10.4, F), { color: '#75725f', map: 'plank', uv: 0.09, size: 9 });
  for (const s of [-1, 1]) {
    door.add(block(1.3, OH + 1, 1.5, 0.12), at(s * (O + 0.4), OH / 2, F), { ...dk, turn: true });
    const leaf = at(s * (O + 0.2), 0, F + 0.9, 0, s * 1.08); const lf = (g, x, y, z, o) => door.add(g, new T.Matrix4().multiplyMatrices(leaf, at(s * x, y, z)), { ...dk, ...o });
    lf(block(6.4, OH - 0.3, 0.45, 0.08), 3.3, OH / 2, 0, { color: '#77705d', turn: true }); for (const [y, h] of [[4.6, 6.6], [12.2, 6.4], [19, 5]]) { lf(block(4.6, h, 0.3, 0.1), 3.3, y, 0.2, { color: '#6d6756', turn: true }); lf(block(4.6, h, 0.3, 0.1), 3.3, y, -0.2, { color: '#6d6756', turn: true }); } lf(ball(0.32, 12), 5.9, 10.6, 0.5, { map: '', color: C.brass, size: 0.6 });
  }
  door.add(block(2 * O + 2.2, 1.2, 1.6, 0.12), at(0, OH + 0.4, F), dk); door.add(block(2 * O, 0.16, 1.6, 0.05), at(0, 0.08, F), dk);
  // 복도 벽의 액자와 전등 스위치
  for (const [key, w, h, x, y, r] of [['art1', 3.6, 4.8, -14.6, 15.2, 0.02], ['art2', 3.4, 2.4, -14.2, 10.2, -0.03], ['art3', 2.8, 2.8, 15.4, 13.6, 0.03]]) { door.add(block(w + 0.5, h + 0.5, 0.3, 0.08), at(x, y, F + 0.45, 0, 0, r), { color: '#5d3d2b', map: 'wood', size: 1.4 }); door.add(flat(w, h), at(x, y, F + 0.62, 0, 0, r), { color: '#ffffff', map: key, uv: 'own', size: 0.8 }); }
  door.add(block(0.8, 1.2, 0.14, 0.05), at(11.3, 10.6, F + 0.37), { color: '#cfc6a8', size: 0.7 }); door.add(block(0.26, 0.44, 0.2, 0.05), at(11.3, 10.75, F + 0.46, 0.2), { color: '#8d866f', size: 0.4 }); door.add(block(29, 0.6, 0.3, 0.08), at(-O - 15.6, 7.4, F + 0.4), { color: '#5f5d52', map: 'wood', size: 1 }); door.add(block(29, 0.6, 0.3, 0.08), at(O + 15.6, 7.4, F + 0.4), { color: '#5f5d52', map: 'wood', size: 1 });
  const doors = door.bake(new T.Group(), { casts: false }); scene.add(doors);
  const shell = k.bake(); scene.add(shell);
  // 벽과 바닥은 그늘을 받기만 해도 되지만, 한 덩어리라 함께 드리운다. 스탠드는 방 안에 있으므로 문제가 없다.

  // ── 스탠드 ──
  const lamp = new T.Group(), b = new Kit(maps), I = { color: '#5b5348', size: 0.8 };
  b.add(spin([[0, 0], [1.05, 0], [1.1, 0.12], [1.02, 0.34], [0.3, 0.46], [0.24, 0.8], [0, 0.82]], 28), at(), { color: '#7d5a3c', size: 1 }); lamp.position.set(10.6, TOP, 0.0);
  const joint = [[0, 0.7, 0], [0.55, 4.6, -0.7], [-1.5, 8.6, -0.3]];
  const link = (p, q, r) => { const a = new T.Vector3(...p), c = new T.Vector3(...q), d = c.clone().sub(a); b.add(rod(r, r, d.length(), 9), new T.Matrix4().compose(a.add(c).multiplyScalar(0.5), new T.Quaternion().setFromUnitVectors(new T.Vector3(0, 1, 0), d.normalize()), new T.Vector3(1, 1, 1)), I); };
  link(joint[0], joint[1], 0.11); link([0.2, 0.9, 0.14], [0.72, 4.4, -0.5], 0.05); link(joint[1], joint[2], 0.1); for (const j of joint.slice(1)) b.add(rod(0.26, 0.26, 0.42, 12), at(...j, Math.PI / 2), I);
  b.bake(lamp);
  const head = new T.Group(); head.position.set(...joint[2]); const hk = new Kit(maps);
  hk.add(spin([[1.52, -2.06], [1.6, -2.04], [1.58, -1.93], [0.9, -0.72], [0.54, -0.35], [0.46, 0.1], [0.36, 0.46], [0, 0.5]], 30), at(), { color: '#9a7350', size: 1.4 });
  hk.add(new T.TorusGeometry(0.3, 0.05, 6, 14, Math.PI), at(0, 0.45, 0), I); hk.bake(head, { casts: false });
  const bulbKit = new Kit(); bulbKit.add(spin([[1.5, -2.0], [0.8, -0.82], [0, -0.74]], 26), at(), { color: '#ffffff', size: 0.6 }); bulbKit.add(ball(0.52, 14), at(0, -1.45, 0), { color: '#ffffff', size: 0 });
  const bulb = cel({ glow: 1, side: T.DoubleSide }); const lit = bulbKit.bake(new T.Group(), { casts: false, material: bulb }); head.add(lit);
  const aim = new T.Vector3(-0.5, -1, 0.3).normalize(); head.quaternion.setFromUnitVectors(new T.Vector3(0, -1, 0), aim); lamp.add(head); scene.add(lamp); lamp.updateMatrixWorld(true);
  const from = head.localToWorld(new T.Vector3(0, -1.5, 0));
  // 등갓 안쪽은 색만 바뀐다: 꺼지면 회갈색, 켜지면 크림색.
  const inside = lit.children[0].geometry.attributes.aColor, setBulb = (v) => { const a = [72, 64, 52], z = [255, 238, 182]; for (let i = 0; i < inside.count; i++) for (let j = 0; j < 3; j++) inside.array[i * 4 + j] = a[j] + (z[j] - a[j]) * v; inside.needsUpdate = true; };
  setBulb(0);
  return { maps, glass: pane.u, doors, lamp, from, aim, setBulb, slope: S };
}
