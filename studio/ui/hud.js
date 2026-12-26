// 화면 위의 글: 이름표, 곡 이름, 아래 단추 몇 개, 그리고 눈으로 보지 않는 사람을 위한 손잡이 목록.
import { placeName } from '../room/mind.js';
export const el = (tag, props = {}, ...kids) => { const n = document.createElement(tag); for (const [k, x] of Object.entries(props)) k.startsWith('on') ? n.addEventListener(k.slice(2), x) : k === 'class' ? (n.className = x) : k in n && typeof x !== 'string' ? (n[k] = x) : n.setAttribute(k, x); n.append(...kids.filter((x) => x !== null && x !== undefined)); return n; };
/** 붓으로 그린 그림 글자들 */
export const icon = (d) => { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'); s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('aria-hidden', 'true'); const p = document.createElementNS('http://www.w3.org/2000/svg', 'path'); p.setAttribute('d', d); s.append(p); return s; };
export const ICON = { play: 'M7.2 4.6 19 11.8 7.4 19.6Z', pause: 'M7 5h3.2v14H7ZM14 5h3.3v14H14Z', back: 'M14.6 4.8 7.2 12l7.6 7.4', map: 'M4 5.2h16v11.6H4ZM8.4 20h7.4M7 8.8h5M9.6 12.8H17', tape: 'M3.4 6h17.2v12.2H3.4ZM8.4 10.2a2 2 0 1 0 .1 0M15.6 10.2a2 2 0 1 0 .1 0M7 18l1.6-2.8h7L17 18', close: 'M6 6l12 12M18 6 6 18', lever: 'M6 20h12M12 20 15.4 9M16.2 3.6a2.9 2.9 0 1 0 .1 0M5 9v6M2.8 12.8 5 15l2.2-2.2' };
const btn = (label, d, on, cls = '') => el('button', { class: `ink ${cls}`, 'aria-label': label, title: label, onclick: on, type: 'button' }, icon(d));

export class Hud {
  constructor({ mind, mac, engine, lever }) {
    Object.assign(this, { M: mind, mac, e: engine, lever }); this.root = el('div', { id: 'hud', hidden: true });
    this.title = el('strong'); this.place = el('span'); this.playBtn = btn('Play', ICON.play, () => this.toggle(), 'big'); this.backBtn = btn('Back to the room', ICON.back, () => this.back?.(), 'back'); this.mapBtn = btn('Arrangement', ICON.map, () => this.visit?.('screen')); this.tapeBtn = btn('Make a song', ICON.tape, () => this.visit?.('tape'));
    this.line = el('canvas', { class: 'line', 'aria-hidden': 'true' }); this.line.addEventListener('click', (ev) => { const s = mind.song, r = this.line.getBoundingClientRect(); if (!s) return; const b = (ev.clientX - r.left) / r.width * s.bars, i = s.sections.findLastIndex((x) => x.start <= b); mind.goSection(i); });
    this.root.append(el('div', { class: 'top' }, this.backBtn, el('div', { class: 'name' }, this.title, this.place)), el('div', { class: 'low' }, this.playBtn, this.line, this.#leverBtn(), this.mapBtn, this.tapeBtn));
    this.tag = el('div', { id: 'tag', hidden: true }, el('b'), el('i')); this.ringEl = el('div', { id: 'focus', hidden: true }); this.note = el('div', { id: 'note', role: 'status', 'aria-live': 'polite' });
    this.list = el('div', { class: 'sr', id: 'list' }); this.slip = el('div', { id: 'slip', hidden: true, 'aria-hidden': 'true' }, el('span'), el('i')); document.body.append(this.root, this.slip, this.tag, this.ringEl, this.note, this.list);
  }
  /** 기계 앞에 가 있을 때의 레버. 눌러서 아래로 끈다. */
  #leverBtn() {
    const L = this.lever, b = this.leverBtn = btn('Drop lever: hold and pull down', ICON.lever, () => {}, 'pull'); let y = 0;
    b.addEventListener('pointerdown', (e) => { y = e.clientY; b.setPointerCapture(e.pointerId); L.press(); this.tip(L.c, true); }); b.addEventListener('pointermove', (e) => { if (b.hasPointerCapture(e.pointerId)) L.drag((e.clientY - y) * 1.6 + Math.abs(Math.min(0, e.clientY - y)) * 3.2); });
    const up = () => L.release(); b.addEventListener('lostpointercapture', up); b.addEventListener('keydown', (e) => { if (e.code !== 'Enter' && e.code !== 'Space') return; e.preventDefault(); e.stopPropagation(); if (!e.repeat) L.press(true); }); b.addEventListener('keyup', (e) => { if (e.code === 'Enter' || e.code === 'Space') { e.preventDefault(); up(); } }); b.addEventListener('blur', up); return b;
  }
  toggle() { this.e.playing ? this.e.pause() : this.e.play(); }
  say(s, ms = 2600) { this.note.textContent = s; this.note.classList.toggle('on', !!s); clearTimeout(this.noteOff); if (s && ms) this.noteOff = setTimeout(() => this.note.classList.remove('on'), ms); }
  /** 손잡이에 붙이는 쪽지. 그 손잡이의 이름표가 떠 있는 동안에는 비켜 준다. */
  hint(c, words = '') { this.slipAt = c; this.slip.hidden = true; this.slip.firstChild.textContent = words; }
  /** 손잡이마다 이름과 값. 터치에서는 손가락 위에 뜬다. */
  tip(c, strong = false, linger = 0, m = null) { clearTimeout(this.tipOff); const go = () => { this.tipped = c; this.tipStrong = strong; this.tipM = m; if (!c && !m) this.tag.hidden = true; }; !c && !m && linger ? (this.tipOff = setTimeout(go, linger)) : go(); }
  /** 읽어 주는 목록: 기계마다 한 자리, 그 안은 화살표로 움직인다. */
  roll() {
    this.list.replaceChildren(...this.mac.list.map((m) => { const items = m.controls.filter((c) => c.kind !== 'keys').map((c) => { const slider = c.kind === 'knob' || c.kind === 'fader', n = el(slider ? 'div' : 'button', { tabindex: '-1', ...(slider ? { role: 'slider', 'aria-valuemin': '0', 'aria-valuemax': '100', 'aria-orientation': 'vertical' } : { type: 'button' }) }); n.c = c; c.node = n; n.addEventListener('focus', () => { this.focus = c; this.mac.controls.forEach((x) => x.node && (x.node.tabIndex = x.m === m ? (x === c ? 0 : -1) : x.node.tabIndex)); this.word(c); this.visit?.(m.key === 'monitor' ? 'room' : m.key, true); }); n.addEventListener('blur', () => { if (this.focus === c) this.focus = null; }); if (!slider) n.addEventListener('click', () => { c.press?.(); c.tap?.(); if (c.lift) setTimeout(() => c.lift(), 420); this.word(c); }); return n; }); if (items[0]) items[0].tabIndex = 0; return el('div', { role: 'group', 'aria-label': m.name, onkeydown: (ev) => this.#keys(ev, items) }, ...items); }));
  }
  word(c) {
    const n = c.node; if (!n) return; const set = (k, v) => { v = String(v); if (n.getAttribute(k) !== v) n.setAttribute(k, v); };
    if (c.gone) n.hidden = c.gone(); set('aria-label', c.name()); if (c.t) { set('aria-valuenow', Math.round(c.t() * 100)); set('aria-valuetext', c.text() + (c.held?.() ? ', held by you' : '')); } else if (c.text?.()) set('aria-description', c.text());
  }
  /** 초점이 없어도 이름과 값이 늘 맞게, 몇 개씩 돌아가며 다시 적는다. */
  #words(wall) { if (wall - (this.wordAt ?? 0) < 0.1) return; this.wordAt = wall; const a = this.mac.controls; for (let i = 0; i < 12; i++) { this.wordI = ((this.wordI ?? -1) + 1) % a.length; this.word(a[this.wordI]); } }
  #keys(ev, items) {
    const n = ev.target, i = items.indexOf(n), c = n.c; if (!c) return; const go = (j, d = j < i ? -1 : 1) => { let k = (j + items.length) % items.length; for (let n = 0; n < items.length && items[k].hidden; n++) k = (k + d + items.length) % items.length; items[k].focus(); }; const big = ev.shiftKey ? 0.1 : c.notch ? 1 / c.notch : 0.02, slide = !!c.turn;
    const act = { ArrowLeft: () => go(i - 1), ArrowRight: () => go(i + 1), Home: () => go(0), End: () => go(items.length - 1), ...(slide ? { ArrowUp: () => c.turn(Math.min(1, c.t() + big)), ArrowDown: () => c.turn(Math.max(0, c.t() - big)), PageUp: () => c.turn(Math.min(1, c.t() + 0.1)), PageDown: () => c.turn(Math.max(0, c.t() - 0.1)), Delete: () => c.free(), Backspace: () => c.free() } : { ArrowUp: () => go(i - 1), ArrowDown: () => go(i + 1) }) }[ev.key]; if (!act) return; ev.preventDefault(); ev.stopPropagation(); act(); this.word(c);
  }
  update(eye, touch, wall) {
    const M = this.M, s = M.song, playing = this.e.playing; if (this.wasPlaying !== playing) { this.wasPlaying = playing; this.playBtn.replaceChildren(icon(playing ? ICON.pause : ICON.play)); this.playBtn.setAttribute('aria-label', playing ? 'Pause' : 'Play'); this.playBtn.title = playing ? 'Pause' : 'Play'; }
    if (s && this.shownSong !== M.version) { this.shownSong = M.version; this.title.textContent = s.title; document.title = `${s.title} · Jangdan`; this.lineMark = ''; } if (s && this.shownPlace !== M.place) { this.shownPlace = M.place; this.place.textContent = s.sections[M.place] ? placeName(s.sections[M.place].name) : ''; }
    const busy = this.mac.busy || ''; if (busy !== this.wasBusy) { this.wasBusy = busy; this.note.classList.toggle('busy', !!busy); if (busy) this.say(`${busy}…`, 0); else if (this.note.textContent.endsWith('…')) this.say(''); }
    if (s) this.#words(wall);
    const far = eye.at === 'room'; if (this.wasFar !== far) { this.wasFar = far; this.backBtn.hidden = far; this.leverBtn.classList.toggle('sr', far); }
    if (s && wall - (this.lineAt ?? 0) > 0.08) { this.lineAt = wall; this.#line(s); }
    const c = this.lever.state !== 'rest' ? this.lever.c : this.focus ?? this.tipped, m = this.tipM; if (c && eye.at !== 'door') { const p = touch.where(c); if (c.kind === 'lever' && eye.at !== 'room') { const r = this.leverBtn.getBoundingClientRect(); p.x = r.left + r.width / 2; p.y = r.top + r.height / 2; p.r = r.height / 2; p.ok = r.width > 4; } if (p.ok) { const t = this.tag; if (t.hidden) t.hidden = false; const a = c.name(), b = c.text?.() ?? '', own = !!c.held?.(); if (t.firstChild.textContent !== a) t.firstChild.textContent = a; if (t.lastChild.textContent !== b) t.lastChild.textContent = b; t.classList.toggle('mine', own); const half = Math.min(innerWidth / 2 - 8, t.offsetWidth / 2 + 6); t.style.transform = `translate(${Math.max(half, Math.min(innerWidth - half, p.x))}px,${Math.max(46, p.y - p.r - 14)}px) translate(-50%,-100%)`; } else this.tag.hidden = true; }
    else if (m) { const t = this.tag; t.hidden = false; t.classList.remove('mine'); if (t.firstChild.textContent !== m.name) t.firstChild.textContent = m.name; t.lastChild.textContent = ''; const q = touch.where({ x: 0, y: m.H, hh: 0, kind: '', plane: 0, m }); t.style.transform = `translate(${Math.max(50, Math.min(innerWidth - 50, q.x))}px,${Math.max(46, q.y - 8)}px) translate(-50%,-100%)`; }
    else if (!this.tag.hidden) this.tag.hidden = true;
    const h = this.slipAt; if (h) { const p = touch.where(h), on = p.ok && p.x > 0 && p.x < innerWidth && !this.root.classList.contains('off') && !(this.focus ?? this.tipped) && (eye.at === 'room' || eye.at === h.m.key) && this.lever.state === 'rest' && this.lever.burst < 0.02 && (eye.at !== 'room' || eye.settled); if (this.slip.hidden === on) this.slip.hidden = !on; if (on) { const half = this.slip.offsetWidth / 2 + 8, x = Math.max(half, Math.min(innerWidth - half, p.x)); this.slip.style.transform = `translate(${x}px,${Math.max(60, p.y - p.r - 16)}px) translate(-50%,-100%)`; this.slip.lastChild.style.left = `calc(50% + ${p.x - x}px)`; } }
    const pulled = Math.round(this.lever.pull * 20) / 20; if (pulled !== this.wasPulled) { this.wasPulled = pulled; document.documentElement.style.setProperty('--pull', pulled); }
    const f = this.focus; if (f) { const p = touch.where(f); this.ringEl.hidden = !p.ok; const r = p.r * 1.25 + 6; this.ringEl.style.cssText = `width:${2 * r}px;height:${2 * r}px;transform:translate(${p.x - r}px,${p.y - r}px)`; } else if (!this.ringEl.hidden) this.ringEl.hidden = true;
  }
  #line(s) { const c = this.line, k = Math.min(2, devicePixelRatio || 1), w = Math.round(c.clientWidth * k), h = Math.round(c.clientHeight * k); if (!w) return; if (c.width !== w || c.height !== h) { c.width = w; c.height = h; } const g = c.getContext('2d'), M = this.M; g.clearRect(0, 0, w, h); s.sections.forEach((x, i) => { const a = x.start / s.bars * w, b = x.bars / s.bars * w, e = M.energy[x.start + (x.bars >> 1)] ?? 0.3, H = h * (0.22 + 0.5 * e); g.fillStyle = i === M.place ? '#f0a45c' : i < M.place ? 'rgba(236,222,184,.55)' : 'rgba(236,222,184,.28)'; g.fillRect(a + k, h - H - 2 * k, Math.max(1, b - 2 * k), H); }); g.fillStyle = '#fff4d8'; g.fillRect(M.tick / s.bar / s.bars * w - k, 0, 2 * k, h); }
}
