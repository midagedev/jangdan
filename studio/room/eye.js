// 눈(카메라). 문 앞 → 방 안 → 기계 앞.
import * as T from '../lib/three.module.js';
const V = T.Vector3, V1 = new V(), LEAN = new V(2.6, 6.4, 0);
export class Eye {
  constructor(list) { this.cam = new T.PerspectiveCamera(50, 1, 0.6, 180); this.pos = new V(0, 13, 80); this.look = new V(0, 10.5, 0); this.fov = 30; this.list = list; this.at = 'door'; this.pan = 0; this.zoom = 1; this.shift = new T.Vector2(); this.sway = new T.Vector2(); this.swayTo = new T.Vector2(); this.vel = 0; this.push = 0; this.kick = 0; this.jit = 0; this.w = { p: new V(), l: new V(), f: 30 }; this.still = false; this.#aim(); this.snap(); }
  size(w, h) { this.aspect = w / h; this.cam.aspect = w / h; this.#aim(); }
  go(where) { if (this.at === where) return; this.at = where; this.zoom = 1; this.shift.set(0, 0); this.slow = where === 'room' && this.wasDoor; this.wasDoor = where === 'door'; this.#aim(); if (this.still) this.snap(); }
  move() { this.#aim(); }
  snap() { this.pos.copy(this.w.p); this.look.copy(this.w.l); this.fov = this.w.f; }
  #aim() {
    const a = this.aspect ?? 1.6, w = this.w;
    if (this.at === 'door') { const f = 30, t = Math.tan(f * Math.PI / 360), d = Math.max(25.6 / (2 * t), 18.4 / (2 * t * a)); w.p.set(0, 12.6, 31 + d); w.l.set(0, 11.6, 0); w.f = f; return; }
    if (this.at === 'room') {
      // 가로 화면은 양쪽 날개까지, 세로 화면은 가운데와 높은 창. 옆은 밀어서 본다.
      const f = a > 1.25 ? 52 : a > 0.8 ? 56 : 60, x = this.pan; w.f = f / this.zoom ** 0.6; w.p.set(x * 0.62, 15, 29.5 - Math.abs(x) * 0.1); w.l.set(x, a > 0.8 ? 9.3 : 9.6, -1); return;
    }
    if (this.at === 'window') { w.f = 60; w.p.set(0, 15.5, a > 0.8 ? 7.5 : 9); w.l.set(0, 16.1, -10); return; }
    const m = this.list.find((q) => q.key === this.at), v = m.view, f = v.fov ?? 30, t = Math.tan(f * Math.PI / 360); const M = m.planes[0], n = new V().setFromMatrixColumn(M, 2), up = new V().setFromMatrixColumn(M, 1), right = new V().setFromMatrixColumn(M, 0);
    const low = v.keys ?? 0, deep = v.deck ?? low * 0.72, W = m.w + (v.screen ? -0.2 : 0.8), H = (m.H + deep + (v.screen ? -0.35 : 0.5)) * (v.screen ? 1 : 1.13); const c = new V(0, m.H / 2 - deep * 0.58 - (v.screen ? 0 : H * 0.045), 0).applyMatrix4(M); const d = Math.max(W / (2 * t * a), H / (2 * t)) / this.zoom;
    const face = new V(0, 0, 1).transformDirection(m.place), tilt = v.flat ? 0 : low ? 0.3 : 0.24; n.lerp(face, tilt).normalize(); c.addScaledVector(right, this.shift.x).addScaledVector(up, this.shift.y); w.l.copy(c); w.p.copy(c).addScaledVector(n, d); w.f = f;
  }
  nudge(dx, dy, h) { // 화면을 끈 만큼 옮긴다
    if (this.at === 'room') { this.pan = Math.max(-16.5, Math.min(16.5, this.pan - dx * 34 / h)); } else if (this.at !== 'door' && this.at !== 'window') { const m = this.list.find((q) => q.key === this.at), k = 2 * this.pos.distanceTo(this.look) * Math.tan(this.fov * Math.PI / 360) / h, r = Math.max(0, 1 - 0.9 / this.zoom); this.shift.x = Math.max(-m.w * 0.5 * r, Math.min(m.w * 0.5 * r, this.shift.x - dx * k)); this.shift.y = Math.max(-m.H * 0.6 * r, Math.min(m.H * 0.5 * r, this.shift.y + dy * k)); }
    this.#aim();
  }
  closer(k) { const top = this.at === 'window' ? 1 : this.at === 'room' ? 1.7 : 3.2; this.zoom = Math.max(1, Math.min(top, this.zoom * k)); if (this.zoom === 1) this.shift.set(0, 0); this.#aim(); }
  update(dt) {
    const far = this.pos.distanceTo(this.w.p), rate = this.slow ? 1.35 : 4.2; if (this.slow && far < 0.6) this.slow = false; // 문에서 들어올 때는 천천히 걷는다
    this.pace = (this.pace ?? 0) + ((far > 0.02 ? 1 : 0) - (this.pace ?? 0)) * Math.min(1, dt * 5); const k = 1 - Math.exp(-dt * rate * Math.max(0.12, this.pace)); this.pos.lerp(this.w.p, k); this.look.lerp(this.w.l, k); this.fov += (this.w.f - this.fov) * k; this.sway.lerp(this.swayTo, Math.min(1, dt * 2.5));
    const c = this.cam, near = this.still ? 0 : this.push * (this.at === 'room' ? 1 : 0.45), out = this.still ? 0 : this.kick * (this.at === 'room' ? 1 : 0.35); c.position.copy(this.pos); if (near || out) { c.position.lerp(this.look, near * 0.1 - out * 0.05); if (this.at === 'room') { V1.copy(this.look); V1.x += (LEAN.x - V1.x) * near * (this.aspect < 0.8 ? 0.95 : 0.4); V1.y += (LEAN.y - V1.y) * near * 0.75; } const j = this.jit; c.position.x += Math.sin(j * 1.7) * (0.05 * near * near + 0.22 * out); c.position.y += Math.sin(j * 2.3) * (0.04 * near * near + 0.2 * out); } const s = this.still ? 0 : this.at === 'room' || this.at === 'window' ? 1 : this.at === 'door' ? 0.7 : 0.06; c.position.x += this.sway.x * 0.9 * s; c.position.y -= this.sway.y * 0.5 * s; c.lookAt(this.at === 'room' && near ? V1 : this.look); const fov = this.fov * (1 - 0.1 * near + 0.1 * out); if (Math.abs(c.fov - fov) > 1e-3 || c.aspect !== this.seen) { c.fov = fov; this.seen = c.aspect; c.updateProjectionMatrix(); } c.updateMatrixWorld();
  }
  get settled() { return this.pos.distanceTo(this.w.p) < 0.25; }
}
