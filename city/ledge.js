// 창가: 낮은 책상 끝, 레버, 고양이. 어둡게 걸친다.
import * as T from './lib/three.module.js';
import { NIGHT } from './ink.js';
import { Kit, at, block, rod, ball } from './kit.js';
import { cat as makeCat } from './cat.js';
export function ledge(scene) {
  const all = new T.Group(); scene.add(all); const k = new Kit();
  k.add(block(40, 0.5, 5, 0.08), at(0, -0.25, 1.6), { color: '#3b2a24', size: 2 }); k.add(block(40, 0.16, 0.3, 0.04), at(0, 0.02, -0.95), { color: '#5b3d2d', size: 1.2 });
  // 레버의 밑판과 볼, 눈금
  const lx = 0; k.add(block(1.5, 0.34, 1.9, 0.09), at(lx, 0.17, 0.35), { color: '#2b4a52', size: 1.4 }); for (const s of [-1, 1]) k.add(block(0.34, 0.62, 1.5, 0.1), at(lx + s * 0.42, 0.62, 0.35), { color: '#356069', size: 1.2 });
  k.bake(all, { casts: false });
  const arm = new T.Group(); arm.position.set(lx, 0.62, 0.35); all.add(arm); const a = new Kit(); a.add(rod(0.1, 0.075, 1.9, 14), at(0, 0.95, 0), { color: '#cfc2a0', size: 0.8 }); a.add(rod(0.16, 0.16, 0.16, 16), at(0, 1.72, 0), { color: '#8d8064', size: 0.6 }); a.add(ball(0.34, 24), at(0, 2.05, 0), { color: '#ff7a33', size: 1.2, glow: 0.62 }); a.add(rod(0.24, 0.24, 0.46, 18), at(0, 0, 0, 0, 0, Math.PI / 2), { color: '#c9b98f', size: 0.8 }); a.bake(arm, { casts: false });
  const c = makeCat(all); NIGHT.uCold.value.setRGB(0.50, 0.66, 0.74); NIGHT.uOn.value = 0.0; NIGHT.uSkyOn.value = 0.8; let v = 0, x = 0;
  return { all, arm, call: 0, cat: c, update(dt, t, pull, mind, still) { v += ((pull - x) * 260 - v * 20) * dt; x += v * dt; arm.rotation.x = -0.42 + x * 1.05 + this.call * 0.30 * Math.max(0, Math.sin(t * 2.6)) ** 6; c.update(dt, t, mind, false, still); } };
}
