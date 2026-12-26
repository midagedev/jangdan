// 손. 마우스·터치·키보드가 모두 여기서 손잡이로 간다.
import * as T from '../lib/three.module.js';
const ray = new T.Ray(), loc = new T.Ray(), inv = new T.Matrix4(), v = new T.Vector3(), w = new T.Vector3();
export class Touch {
  constructor(canvas, eye, mac, mind, ui) {
    Object.assign(this, { canvas, eye, mac, mind, ui }); this.fingers = new Map(); this.holds = new Map(); this.over = null; this.props = [];
    for (const m of mac.list) { const z0 = Math.min(m.back[0], -0.4), z1 = m.reach ?? (m.view.keys ? 3.1 : m.front[0] + 0.1); m.box = new T.Box3(new T.Vector3(-m.w / 2 - 0.35, 0, z0), new T.Vector3(m.w / 2 + 0.35, m.h + 0.1, z1)); m.inv = m.place.clone().invert(); m.pinv = m.planes.map((p) => p.clone().invert()); }
    canvas.addEventListener('pointerdown', (e) => this.#down(e)); addEventListener('pointermove', (e) => this.#move(e)); addEventListener('pointerup', (e) => this.#up(e)); addEventListener('pointercancel', (e) => this.#up(e, true)); canvas.addEventListener('wheel', (e) => this.#wheel(e), { passive: false }); canvas.addEventListener('contextmenu', (e) => e.preventDefault()); canvas.addEventListener('pointerleave', () => { if (!this.hold) this.#hover(null); });
  }
  /** 지금 쥔 것 하나. 여럿이면 처음 쥔 것. */
  get hold() { return this.holds.values().next().value ?? null; }
  #ray(e) { const x = e.clientX / innerWidth * 2 - 1, y = 1 - e.clientY / innerHeight * 2, c = this.eye.cam; ray.origin.setFromMatrixPosition(c.matrixWorld); ray.direction.set(x, y, 0.5).unproject(c).sub(ray.origin).normalize(); return ray; }
  /** 이 자리의 기계와 손잡이. slack은 손가락 너비(점). */
  find(e, slack = 0) {
    this.#ray(e); let best = null, near = 1e9;
    for (const m of this.mac.list) { loc.copy(ray).applyMatrix4(m.inv); const p = loc.intersectBox(m.box, v); if (p) { const d = p.distanceTo(loc.origin); if (d < near) { near = d; best = m; } } }
    let prop = null; for (const p of this.props) { const d = ray.intersectSphere(p.ball, v); if (d) { const k = d.distanceTo(ray.origin); if (k < near) { near = k; prop = p; best = null; } } }
    if (!best) return { m: null, c: null, prop }; const per = 2 * near * Math.tan(this.eye.fov * Math.PI / 360) / innerHeight, pad = slack * per; let hit = null, score = 1e9;
    for (const c of best.controls) { if (c.gone?.()) continue; loc.copy(ray).applyMatrix4(best.pinv[c.plane]); if (loc.direction.z >= 0) continue; const t = -(loc.origin.z - (c.kind === 'knob' ? c.r * 0.6 : c.strips ? 0.37 : 0.1)) / loc.direction.z, x = loc.origin.x + loc.direction.x * t, y = loc.origin.y + loc.direction.y * t, dx = Math.abs(x - c.x) - c.hw, dy = Math.abs(y - c.y) - c.hh, d = Math.max(dx, dy); if (d > pad) continue; const s = Math.max(d, 0) * 10 + Math.hypot(x - c.x, y - c.y) * 0.1 + (c.kind === 'screen' || c.kind === 'keys' ? 5 : 0); if (s < score) { score = s; hit = { c, x, y }; } }
    return { m: best, c: hit?.c ?? null, x: hit?.x, y: hit?.y, prop, per };
  }
  /** 손잡이가 화면에서 놓인 자리 */
  where(c) { v.set(c.x, c.kind === 'fader' ? c.y0 + c.t() * c.len : c.y, 0.2).applyMatrix4(c.m.planes[c.plane]); w.set(c.x, c.y + c.hh, 0.2).applyMatrix4(c.m.planes[c.plane]); v.project(this.eye.cam); w.project(this.eye.cam); const x = (v.x + 1) / 2 * innerWidth, y = (1 - v.y) / 2 * innerHeight; return { x, y, r: Math.max(10, Math.hypot((w.x - v.x) * innerWidth, (w.y - v.y) * innerHeight) / 2), ok: v.z < 1 && x > -20 && x < innerWidth + 20 && y > -20 && y < innerHeight + 20 }; }
  #big(f, e) { const r = f.c.hw / f.per; if (this.eye.at !== f.m.key && f.c.kind === 'button' && !f.c.reach) return false; return this.eye.at === f.m.key || r >= (e.pointerType === 'touch' ? (f.c.easy ? 7 : 15) : 6); }
  #down(e) {
    if (this.eye.at === 'door' || !this.mind.song) return; clearTimeout(this.soon); this.canvas.focus({ preventScroll: true }); try { this.canvas.setPointerCapture(e.pointerId); } catch { /* 이미 떠난 손가락 */ } this.fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    // 두 손가락이 모두 빈 곳을 쥐면 벌려서 다가가기. 하나라도 손잡이를 쥐었으면 저마다 따로 논다.
    const free = this.hold; if (this.fingers.size === 2 && free?.pan) { this.holds.clear(); this.ui.tip(null); this.pinch = this.#span(); return; }
    const f = this.find(e, e.pointerType === 'touch' ? 12 : 3), c = f.c && this.#big(f, e) && !f.c.empty?.() ? f.c : null, now = performance.now();
    const h = { id: e.pointerId, c, f, x: e.clientX, y: e.clientY, lx: e.clientX, ly: e.clientY, far: 0, t: c?.t?.() ?? 0, t0: now }; this.holds.set(e.pointerId, h);
    if (f.prop?.grab && !f.m) { h.lever = f.prop.grab; h.lever.press(); this.canvas.style.cursor = 'grabbing'; this.ui.tip(h.lever.c, true); return; }
    if (!c) { h.pan = true; return; } this.ui.tip(c, true);
    if (c.kind === 'knob' || c.kind === 'fader') { if (this.last?.c === c && now - this.last.at < 340) { c.free(); this.last = null; h.done = true; this.ui.tip(c, true); return; } this.last = { c, at: now }; h.start = h.t = c.t(); this.canvas.style.cursor = 'grabbing'; }
    else if (c.kind === 'button') { c.pressed = true; c.press?.(); } else if (c.kind === 'keys') { h.vel = 0.82; this.ui.mouse?.(); this.#key(h, f); }
  }
  #key(h, f) { const k = f.c?.find?.(f.x, f.y) ?? null; if (h.c.strips) { this.ui.strip(h, k); return; } if (k === h.key) return; this.#lift(h); h.key = k; if (k) this.ui.key(`f${h.id}`, h.c, k); }
  #lift(h) { if (h.c?.kind === 'keys') { h.key = null; h.strip = null; this.ui.up(`f${h.id}`); } }
  #span() { const [a, b] = [...this.fingers.values()]; return { d: Math.hypot(a.x - b.x, a.y - b.y), x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }; }
  #move(e) {
    const finger = this.fingers.get(e.pointerId); if (finger) { finger.x = e.clientX; finger.y = e.clientY; } if (e.pointerType === 'mouse') this.eye.swayTo.set(e.clientX / innerWidth * 2 - 1, e.clientY / innerHeight * 2 - 1);
    if (this.fingers.size === 2 && this.pinch) { const s = this.#span(); this.eye.closer(s.d / this.pinch.d); this.eye.nudge(s.x - this.pinch.x, s.y - this.pinch.y, innerHeight); this.pinch = s; return; }
    const h = this.holds.get(e.pointerId); if (!h) { if (!finger && e.target === this.canvas && this.eye.at !== 'door' && this.mind.song) this.#hover(this.find(e, 2), e); return; }
    const dx = e.clientX - h.lx, dy = e.clientY - h.ly; h.lx = e.clientX; h.ly = e.clientY; h.far = Math.max(h.far, Math.hypot(e.clientX - h.x, e.clientY - h.y)); if (h.done) return; if (h.lever) { h.lever.drag(e.clientY - h.y); this.ui.tip(h.lever.c, true); return; }
    if (h.pan) { if (h.far > 6) { this.eye.nudge(dx, dy, innerHeight); this.canvas.style.cursor = 'grabbing'; } return; }
    const c = h.c; if (c.kind === 'knob') { const fine = e.shiftKey ? 0.2 : 1; h.t = Math.min(1, Math.max(0, h.t + (-dy + dx * 0.6) / 190 * fine)); if (h.far > 2) c.turn(h.t); this.ui.tip(c, true); } else if (c.kind === 'fader') { const px = c.len / h.f.per; h.t = Math.min(1, Math.max(0, h.t - dy / px * (e.shiftKey ? 0.2 : 1))); if (h.far > 2) c.turn(h.t); this.ui.tip(c, true); } else if (c.kind === 'keys') { const f = this.find(e); if (f.c === c) this.#key(h, f); } else if (c.kind === 'button' && c.paint) { const f = this.find(e); if (f.c?.paint && f.c !== h.at) { h.at = f.c; f.c.paint(); } }
  }
  #up(e, lost = false) {
    this.fingers.delete(e.pointerId); if (this.fingers.size < 2) this.pinch = null; const h = this.holds.get(e.pointerId); if (!h) return; this.holds.delete(e.pointerId); this.canvas.style.cursor = '';
    if (h.lever) { h.lever.release(); this.ui.tip(null, false, 2600); return; } this.#lift(h); const c = h.c;
    if (c?.kind === 'button') { c.pressed = false; c.lift?.(); if (!lost && h.far < 14) c.tap?.(); this.ui.tip(c, e.pointerType !== 'touch'); } else if ((c?.kind === 'knob' || c?.kind === 'fader') && h.far < 4 && !lost && !h.done && this.eye.at !== c.m.key) { if (c.held?.()) this.soon = setTimeout(() => this.ui.visit(c.m.key), 350); else { this.last = null; this.ui.visit(c.m.key); } } // 쥔 손잡이는 두 번 누르기일 수 있어 잠깐 기다린다
    else if (c?.kind === 'screen' && h.far < 10 && !lost) c.tap?.(); else if (h.pan && h.far < 8 && !lost) { if (h.f.m) this.ui.visit(h.f.m.key === 'monitor' ? 'screen' : h.f.m.key); else if (h.f.prop) h.f.prop.tap(); else if (this.eye.at !== 'room') this.ui.back(); }
    if (e.pointerType === 'touch') this.ui.tip(null, false, 900);
  }
  #hover(f, e) { if (f?.prop?.grab && !f.m) { this.over = f.prop.grab.c; this.canvas.style.cursor = 'grab'; this.ui.tip(this.over); return; } let c = f?.c ?? null; if (c && (!this.#big(f, e) || c.empty?.())) c = null; this.over = c; this.canvas.style.cursor = c ? (c.kind === 'knob' || c.kind === 'fader' ? 'grab' : 'pointer') : f?.m || f?.prop ? 'pointer' : ''; this.ui.tip(c ?? null, false, c ? 0 : 60, !c && f?.m && this.eye.at === 'room' ? f.m : null); }
  #wheel(e) { e.preventDefault(); if (this.eye.at === 'door' || !this.mind.song) return; const f = this.find(e, 2), d = Math.max(-60, Math.min(60, e.deltaY)); if (!e.ctrlKey && this.eye.at !== 'room' && f.c && (f.c.kind === 'knob' || f.c.kind === 'fader')) { f.c.turn(Math.min(1, Math.max(0, f.c.t() - d / 1400))); this.ui.tip(f.c, true); return; } if (e.ctrlKey || Math.abs(e.deltaY) > Math.abs(e.deltaX)) { if (d > 0 && this.eye.zoom <= 1 && this.eye.at !== 'room') return; this.eye.closer(Math.exp(-d * 0.006)); } else this.eye.nudge(-e.deltaX, 0, innerHeight); }
}
