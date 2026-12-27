// 창가: 낮은 책상 끝, 큰 단추, 고양이. 어둡게 걸친다.
import * as T from './lib/three.module.js';
import { NIGHT } from './ink.js';
import { Kit, at, block, rod, ball } from './kit.js';
import { cat as makeCat } from './cat.js';
export function ledge(scene) {
  const all = new T.Group(); scene.add(all); const k = new Kit();
  k.add(block(40, 0.5, 5, 0.08), at(0, -0.25, 1.6), { color: '#3b2a24', size: 2 }); k.add(block(40, 0.16, 0.3, 0.04), at(0, 0.02, -0.95), { color: '#5b3d2d', size: 1.2 });
  // 큰 단추: 사람 쪽으로 기운 통 위에 얹힌다. 누르면 테 속으로 쑥 들어간다.
  const seat = new T.Group(); seat.position.set(0, 0.62, -0.35); seat.rotation.x = 0.92; seat.scale.setScalar(0.62); all.add(seat); const b = new Kit();
  k.add(block(1.5, 0.5, 1.2, 0.10), at(0, 0.22, -0.30), { color: '#2b4a52', size: 1.4 }); k.bake(all, { casts: false });
  b.add(rod(1.02, 1.14, 0.42, 40), at(0, 0.10, 0), { color: '#356069', size: 1.2 }); b.add(rod(0.93, 0.98, 0.14, 40), at(0, 0.36, 0), { color: '#cfc2a0', size: 0.9 }); b.bake(seat, { casts: false });
  const cap = new T.Group(); seat.add(cap); const a = new Kit(); a.add(rod(0.80, 0.82, 0.44, 40), at(0, 0.44, 0), { color: '#d9571f', size: 1.0, glow: 0.35 }); a.add(ball(0.80, 40).scale(1, 0.34, 1), at(0, 0.66, 0), { color: '#ff7a33', size: 1.2, glow: 0.62 }); a.bake(cap, { casts: false });
  const c = makeCat(all); NIGHT.uCold.value.setRGB(0.50, 0.66, 0.74); NIGHT.uOn.value = 0.0; NIGHT.uSkyOn.value = 0.8; let v = 0, x = 0;
  return { all, cap, call: 0, cat: c, update(dt, t, pull, mind, still) { v += ((pull - x) * 900 - v * 34) * dt; x += v * dt; cap.position.y = -0.30 * Math.max(-0.15, Math.min(1.1, x)) - this.call * 0.12 * Math.max(0, Math.sin(t * 2.6)) ** 6; c.update(dt, t, mind, false, still); } };
}
