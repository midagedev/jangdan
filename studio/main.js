import * as T from './lib/three.module.js';
import { Engine } from './engine/engine.js';
import { Painter, NIGHT } from './room/ink.js';
import { brushes } from './room/hand.js';
import { room } from './room/room.js';
import { cat } from './room/cat.js';
import { Mind } from './room/mind.js';
import { Machines } from './room/machines.js';
import { Eye } from './room/eye.js';
import { Touch } from './room/touch.js';
import { SongMap } from './room/map.js';
import { Shelf } from './room/shelf.js';
import { Lever } from './room/lever.js';
import { Player } from './room/play.js';
import { Deck, WHITE, BLACK, ROW } from './room/deck.js';
import { Board } from './ui/board.js';
import { Install } from './ui/install.js';
import { Hud, el } from './ui/hud.js';
import { Editor } from './ui/editor.js';

const FIRST = 'synthwave', canvas = document.getElementById('room'), calm = matchMedia('(prefers-reduced-motion: reduce)');
canvas.tabIndex = -1;
const door = el('button', { id: 'door', type: 'button', 'aria-label': 'Enter Jangdan Studio' }, el('span', {}, el('b', {}, 'Jangdan'), el('i', {}, 'Warming up…')));
document.body.append(door);
await Promise.all(['40px "Do Hyeon"', '40px Gaegu'].map((f) => document.fonts.load(f, 'Jangdan')));

NIGHT.uBrush.value = brushes();
const paint = new Painter(canvas), scene = new T.Scene(), place = room(scene), kitty = cat(scene);
const engine = await Engine.start(), mind = new Mind(engine), mac = new Machines(scene, place.maps, mind), player = mac.player = new Player(mind, engine), board = new Board(), deck = mac.deck = new Deck(mac, player, board), eye = new Eye(mac.list), lever = new Lever(scene, mind), hud = new Hud({ mind, mac, engine, lever }), install = new Install();
paint.aimLamp(place.from, place.aim);

// ── 화면(모니터)과 편집기 ──
const map = new SongMap(mind); mac.onMonitor = (g, w, h) => map.draw(g, w, h, 1.5, { edit: editor.edits });
const shelf = new Shelf(engine), editor = new Editor({ mind, mac, engine, hud, make: (ask) => make(ask), load: (n) => load(n), shelf, openText: (text, fresh) => openText(text, fresh), flip: () => flip() });
const visit = (key, quiet = false) => { if (!mind.song) return; if (key === 'screen') { eye.go('monitor'); editor.open(); return; } editor.close(); eye.go(key); if (!quiet) hud.tip(null); };
const back = () => { editor.close(); if (eye.at !== 'door') eye.go('room'); hud.tip(null); canvas.focus({ preventScroll: true }); };
Object.assign(hud, { visit, back }); mac.onScreen = () => visit('screen'); mac.onStep = (i) => editor.step(i); editor.leave = back;

// ── 연주하는 손: 화면의 건반도 노트북 자판도 player를 지난다 ──
const touch = new Touch(canvas, eye, mac, mind, { tip: (...a) => hud.tip(...a), visit, back, mouse: () => board.use(false), up: (id) => player.up(id),
  key: (id, c, k) => { player.key(id, c.group, k.p); },
  strip: (h, k) => { const id = `f${h.id}`; if (!k) return; const was = h.strip; if (was && was.i === k.i && was.seg === k.seg) return; strum(id, k.i, was && was.i === k.i ? k.seg : k.seg === deck.pal[k.i].notes.length ? k.seg : null); h.strip = k; } });
/** 코드 줄: seg가 없으면 화음 한 번에, 있으면 그 음 하나. 맨 아래는 베이스. */
const strum = (id, i, seg = null, vel = 0.8, color = false) => {
  const ch = deck.pal[i], q = mind.focus.chord; if (!ch) return; if (seg === -1) return; const n = ch.notes.length;
  if (seg === n) { const b = mind.focus.bass ?? q; if (b) player.notes(id, b, [ch.bass], 0.9); } else if (!q) return; else if (seg === null) player.notes(id, q, color ? player.color(ch) : ch.notes, vel); else player.pluck(id, q, ch.notes[seg], 0.9);
  const h = player.held.get(id); if (h) h.strip = i; if (seg === null) for (let j = 0; j < n; j++) deck.light(i, j); else deck.light(i, seg);
};
/** 방금 그거: 최근 여덟 마디에 친 것을 곡에 넣고, 바로 들려준다. */
const capture = () => {
  const list = player.recent(); if (!list.length) { hud.say('Play something first, then press Capture'); return; } editor.take(list); const n = list.length, bar = mind.song.bar, first = Math.floor(Math.min(...list.map((x) => x.start)) / bar), last = Math.floor(Math.max(...list.map((x) => x.start)) / bar); player.forget(); player.set({ hold: false }); player.all();
  hud.say(`Captured ${n} note${n > 1 ? 's' : ''} into bar${last > first ? `s ${first + 1}–${last + 1}` : ` ${first + 1}`}. Backspace to undo`, 5200); if (!mind.around && last - first < 9) { mind.goBar(first); if (!engine.playing) engine.play(); }
};
deck.onCapture = capture; const undo = () => { if (!editor.undo.length) return; editor.undoOne(); hud.say('Undone'); };
player.onMode = () => { hud.say(player.mode === 'arp' ? 'Arp. Hold a key' : player.mode === 'chords' ? 'Chords' : 'Keys', 1600); };
player.onRing = (q, p) => { for (const m of mac.list) if (m.keys && (m.group === q.group)) { let k = p; while (k < m.span[0]) k += 12; while (k >= m.span[1]) k -= 12; const x = m.keys.find((y) => y.p === k); if (x) x.ring = 1; } };
const lampHead = { ball: new T.Sphere(place.from.clone(), 1.7), tap: () => { lampWant = lampWant > 0.9 ? 0.62 : 1.0; } }, catBall = { ball: new T.Sphere(kitty.center, 1.9), tap: () => kitty.pet() }; touch.props.push(lampHead, catBall, ...lever.balls.map((ball) => ({ ball, grab: lever, tap() {} })));
for (const [x, y] of [[-5.6, 20], [0, 20], [5.6, 20], [-6, 15.5], [0, 17], [6, 16]]) touch.props.push({ ball: new T.Sphere(new T.Vector3(x, y, -2.6 + (y - 15.5) * 0.577), 2.6), tap: () => visit('window') });

// ── 곡 짓기: 앞 곡은 계속 흐른다 ──
engine.on('song', () => { shelf.arrive(); mac.relabel(); mind.around = null; mind.next = null; editor.fresh(); });
engine.on('step', (s) => { mac.busy = s === 'mix' ? 'Mixing' : s === 'write' ? 'Writing' : 'Reading'; }); engine.on('fail', () => { mac.busy = ''; });
let turn = 0; const job = async (f) => { const my = ++turn; try { return await f(); } finally { if (my === turn) mac.busy = ''; } };
const make = (ask) => job(async () => { Object.assign(mac.ask, ask); hud.say(''); shelf.expect({ ask: { ...ask } }); try { const s = await engine.make(ask.genre, ask.seed, { direct: ask.direct }); if (s) hud.say(s.title); return s; } catch (x) { hud.say(`Couldn't make that one: ${x.message}`, 5000); } });
/** 테이프 글의 첫 줄(`# jd make 장르 씨앗`)에 적힌 재료. 연출을 따로 안 적으면 씨앗을 따른다. */
const label = (text, n) => { const m = /^# jd make (\w+) (\d+)(?:.*\bdirect=(\d+))?/.exec(text); return m ? { genre: m[1], seed: +m[2], direct: +(m[3] ?? m[2]) } : { ...mac.ask, genre: n }; };
const tape = async (n) => (await fetch(`songs/${n}.jd`)).text();
const load = (n) => job(async () => { const text = await tape(n); const ask = label(text, n); shelf.expect({ ask }); const s = await engine.open(text, false); if (s) { Object.assign(mac.ask, ask); hud.say(s.title); } return s; });
/** 악보 글을 연다. fresh면 다른 곡(파일)이라 처음부터, 아니면 같은 곡을 고친 것이라 자리를 지킨다. */
const openText = (text, fresh) => job(async () => { shelf.expect(fresh ? { ask: null } : null); return engine.open(text, !fresh); });
/** 바로 앞 곡과 지금 곡을 맞바꾼다. 다시 누르면 돌아온다. */
const flip = () => job(async () => { const p = shelf.prev; if (!p) return null; shelf.expect({ ask: p.ask }); try { const s = await engine.open(p.src, false); if (s) { if (p.ask) Object.assign(mac.ask, p.ask); hud.say(s.title); } return s; } catch (x) { hud.say(`Couldn't open the last song: ${x.message}`, 5000); return null; } });
mac.onMake = (ask) => { if (!mac.busy) make({ ...ask }); };

// ── 문 ──
// 지난번 곡이 이 브라우저에 남아 있으면 그 곡으로, 없거나 열리지 않으면 처음 곡으로 시작한다.
let lost = false;
const ready = job(async () => {
  const was = shelf.read(); mac.ask.genre = FIRST; mac.ask.seed = 1;
  if (was) try { shelf.expect({ ask: was.now.ask, prev: was.prev, quiet: true }); await engine.open(was.now.src, false); if (was.now.ask) Object.assign(mac.ask, was.now.ask); return; } catch { lost = true; }
  const text = await tape(FIRST); Object.assign(mac.ask, label(text, FIRST)); shelf.expect({ ask: { ...mac.ask }, prev: was?.prev ?? null, quiet: true }); await engine.open(text, false);
});
let lampWant = 0, lamp = 0, came = false, inside = false;
// 누르자마자 불이 켜지고 걸어 들어간다. 테이프가 걸리는 몇 초를 문 앞에서 기다리게 하지 않는다.
const enter = async () => {
  if (came) return; came = true; engine.ctx.resume(); lampWant = 1; door.classList.add('gone'); setTimeout(() => door.remove(), 1000); eye.go('room'); canvas.focus({ preventScroll: true });
  const wait = setTimeout(() => { if (!inside) hud.say('Threading the tape…', 0); }, 900); try { await ready; } catch (x) { clearTimeout(wait); hud.say(`Couldn't load the song: ${x.message}`, 0); return; }
  clearTimeout(wait); await engine.play(); inside = true; hud.root.hidden = install.link.hidden = false; hud.roll(); hud.say(lost ? 'Couldn\'t reopen your last song, so here\'s the first one' : mind.song.title, lost ? 6000 : 2600); setTimeout(welcome, 2600);
};
// ── 처음 온 사람에게 쪽지 석 장. 한 번 돌려 본 사람에게는 다시 붙이지 않는다 ──
const MET = 'jangdan.studio.met', met = () => { try { return !!localStorage.getItem(MET); } catch { return false; } };
const welcome = () => {
  if (met() || lever.deepest > 0.5) return; let step = 0, until = 0; const keys = mac.byKey.chord.controls.find((x) => x.kind === 'keys');
  hud.hint(lever.c, 'Hold this and pull it down'); const tick = setInterval(() => {
    if (step === 0 && lever.burst > 0) { step = 1; until = performance.now() + 4200; try { localStorage.setItem(MET, '1'); } catch { /* 다음에 한 번 더 보일 뿐이다 */ } hud.hint(null); }
    else if (step === 1 && performance.now() > until) { step = 2; until = performance.now() + 8000; const p = touch.where(keys); p.x > 40 && p.x < innerWidth ? hud.hint(keys, 'The keys play too') : hud.hint(mac.filter, 'Everything turns. Try this one'); }
    else if (step === 2 && performance.now() > until) { clearInterval(tick); hud.hint(null); }
  }, 150);
};
door.addEventListener('click', enter); door.querySelector('i').textContent = 'Come in';

// ── 자판 ──
const STOPS = ['drum', 'mixer', 'bass', 'chord', 'lead', 'pad', 'arp', 'fx', 'tape'];
/** 지금 기계의 필터. 방에서는 전체 필터. */
const filter = () => mac.byKey[eye.at]?.controls.find((c) => c.key === 'lp') ?? mac.filter;
board.layers.push((code, e) => {
  if (!inside) return null; const button = /^(BUTTON|A)$/.test(e.target.tagName) || e.target.getAttribute?.('role') === 'slider';
  if (code === 'Escape') { if (/^(INPUT|TEXTAREA)$/.test(e.target.tagName)) e.target.blur(); else back(); return true; }
  if (button) return null;
  if (code === 'Enter') { lever.press(true); return () => lever.release(); }
  if (code === 'Space') { hud.toggle(); return true; } if (code === 'Backspace') { undo(); return true; } if (code === 'Backquote') { capture(); return true; }
  if (code === 'BracketLeft') { mind.goSection(Math.max(0, mind.place - 1)); return true; } if (code === 'BracketRight') { mind.goSection(mind.place + 1); return true; }
  if (editor.on) return null; if (code === 'ArrowUp' || code === 'ArrowDown') { const c = filter(); hud.tip(c, true); return () => hud.tip(null, false, 700); }
  if (code === 'ArrowLeft' || code === 'ArrowRight') { const d = code === 'ArrowLeft' ? -1 : 1; if (eye.at === 'chord' || eye.at === 'lead') { deck.oct = Math.max(-1, Math.min(1, (deck.oct ?? 0) + d)); board.use(true); } else if (eye.at === 'room') { eye.pan = Math.max(-16.5, Math.min(16.5, eye.pan + d * 5)); eye.move(); } else visit(STOPS[(STOPS.indexOf(eye.at) + d + STOPS.length) % STOPS.length]); return true; }
});
/** 지금 서 있는 기계의 소리를 친다. 방에서는 건반. */
const LOW = { bass: 36, pad: 60, lead: 60, chord: 60, arp: 60 }, group = () => { const g = eye.at in LOW ? eye.at : 'chord'; return mind.groups[g].length ? g : ['chord', 'lead', 'arp', 'pad', 'bass'].find((x) => mind.groups[x].length); };
board.layers.push((code, e) => {
  if (!inside || editor.on || /^(BUTTON|A)$/.test(e.target.tagName) || eye.at === 'drum') return null; const id = `k${code}`, up = () => player.up(id);
  if (code === 'Tab' && !e.shiftKey && (board.used || eye.at === 'chord' || eye.at === 'lead')) { player.next(); return true; }
  if (code === 'ShiftLeft' || code === 'ShiftRight') { player.lean(true); return () => player.lean(false); }
  if (player.mode === 'chords') { let i; if ((i = ROW.home.indexOf(code)) >= 0) strum(id, i); else if ((i = ROW.top.indexOf(code)) >= 0) strum(id, i, null, 0.8, true); else if ((i = ROW.low.indexOf(code)) >= 0 && deck.pal[i]) strum(id, i, deck.pal[i].notes.length); else return null; board.use(true); return up; }
  if (code === 'KeyZ' || code === 'KeyX') { deck.oct = Math.max(-1, Math.min(1, (deck.oct ?? 0) + (code === 'KeyZ' ? -1 : 1))); board.use(true); return true; }
  const d = WHITE[code] ?? BLACK[code]; if (d === undefined) return null; const g = group(); if (!g) return null; board.use(true); player.key(id, g, LOW[g] + 12 * (deck.oct ?? 0) + d); return up;
});
// 마우스로 누른 단추는 초점을 돌려준다. 그래야 바로 이어서 자판이 연주가 된다.
addEventListener('click', (e) => { const b = e.target.closest?.('#hud button, #install'); if (b && e.detail > 0) b.blur(); });

const size = () => { paint.resize(innerWidth, innerHeight); eye.size(innerWidth, innerHeight); editor.size(); }; addEventListener('resize', size); size(); eye.snap();
const setCalm = () => { eye.still = mac.still = calm.matches; }; setCalm();

// ── 방의 날씨: 곡의 차오름이 비와 하늘과 불빛에 번진다 ──
const g = place.glass, fft = new Uint8Array(engine.analyser.frequencyBinCount), wave = new Float32Array(1024); let vuL = 0, train = -9, lastPlace = -1, bolt = 0, bulb = -1, hot = 0, shown = 0, rayAt = 0;
const weather = (dt, wall) => {
  const pull = lever.pull, boom = calm.matches ? 0 : lever.burst, full = Math.max(0, (mind.want ?? 0) - 0.82) / 0.18 * 0.45; hot += (Math.max(lever.heat, mind.playing ? full : 0) - hot) * Math.min(1, dt * (lever.burst > 0.5 ? 9 : 0.9)); g.uHot.value = hot * (1 - 0.85 * pull);
  const p = mind.power, k = mind.kick ?? 0, still = calm.matches; g.uTime.value = wall; g.uRain.value += ((0.34 + 0.5 * p + 0.5 * lever.burst) - g.uRain.value) * Math.min(1, dt * (0.7 + 5 * lever.burst)); g.uFall.value += dt * (2.0 + 2.2 * p) * (mind.mix.stop > 0 ? Math.max(0.05, 1 - mind.mix.stop) : 1) * (still ? 0.35 : 1) * (1 - 0.96 * Math.min(1, pull * 1.25)) + dt * boom * 16; g.uBeat.value = still ? 0 : k * 0.8;
  g.uTown.value += ((0.3 + 0.62 * p) * (1 - pull) + 0.7 * lever.burst - g.uTown.value) * Math.min(1, dt * (0.8 + 7 * Math.max(pull, lever.burst))); g.uPhrase.value = mind.song ? Math.floor((mind.tick ?? 0) / 1920) * 0.173 % 7 : 0; const open = mind.mix.lp ?? 1; g.uHue.value += (Math.max(0, 0.85 - open) * 0.9 + (mind.want > 0.05 && mind.want < 0.45 ? 0.35 : 0) - g.uHue.value) * Math.min(1, dt * 1.1);
  if (mind.place !== lastPlace) { if (lastPlace >= 0 && mind.playing && (mind.want ?? 0) >= 0.5 && train < -4) train = -2.6; lastPlace = mind.place; } if (train > -4) { train += dt * 0.42; if (train > 2.8) train = -9; } g.uTrain.value = train; if (mind.drop > 0.97 && !still) bolt = 1; bolt *= Math.exp(-dt * 2.6); g.uBolt.value = bolt > 0.02 ? bolt : 0;
  lamp += (lampWant - lamp) * Math.min(1, dt * (lampWant > lamp ? 3.2 : 2.4)); const warm = lamp * (1 - 0.8 * pull) * (1 + 0.22 * lever.burst) * (0.94 + 0.07 * p + (still ? 0 : 0.035 * k)); NIGHT.uOn.value = warm; NIGHT.uSkyOn.value = (1 + 0.25 * p) * (1 - 0.3 * pull) + bolt * 0.9; const b = lamp * (1 - 0.72 * pull); if (Math.abs(b - bulb) > 0.01) { bulb = b; place.setBulb(Math.min(1, b * 1.02)); }
  const u = paint.u; u.uPull.value = calm.matches ? pull * 0.5 : pull; u.uBurst.value = boom; u.uSnap.value = shown-- > 0 ? 1 : 0; if (wall - rayAt > 0.085) { rayAt = wall; u.uTick.value = (u.uTick.value + 1) % 97; } eye.push = pull; eye.kick = boom; eye.jit = wall * 38;
};
let last = performance.now(), slow = 0, seen = 0, boil = 0; const stat = { fps: 60, ms: 0 };
const frame = (t) => {
  requestAnimationFrame(frame); const raw = (t - last) / 1000, dt = Math.min(0.08, Math.max(0.001, raw)), wall = t / 1000; last = t; stat.fps += (1 / Math.max(raw, 0.001) - stat.fps) * 0.05; const t0 = performance.now();
  engine.analyser.getByteFrequencyData(fft); engine.analyser.getFloatTimeDomainData(wave); let pk = 0; for (let i = 0; i < wave.length; i += 2) pk = Math.max(pk, Math.abs(wave[i])); vuL += (pk - vuL) * Math.min(1, dt * (pk > vuL ? 11 : 3.5)); mac.fft = fft; mac.wave = wave; mac.vu = [vuL * 1.05, Math.min(1.05, vuL * 0.86 + (mind.kick ?? 0) * 0.2)]; mac.low = (fft[4] + fft[6] + fft[8]) / 765; mac.top = fft[340] / 255;
  if (mac.stopping) { stopT = Math.min(1, stopT + dt * 0.85); engine.turn(-1, 'stop', stopT); } else if (stopT > 0) { stopT = 0; engine.free(-1, 'stop'); }
  if (mac.still !== calm.matches) setCalm(); for (const [k, d] of [['ArrowUp', 1], ['ArrowDown', -1]]) if (board.on(k)) { const c = filter(); c.turn(Math.min(1, Math.max(0, c.t() + d * dt * 0.55))); } mind.update(dt, wall); lever.update(dt, wall, calm.matches); mac.hideMonitor = editor.on; mac.update(dt, wall); kitty.update(dt, wall, mind, !!mac.busy, calm.matches); weather(dt, wall); eye.update(dt); place.doors.visible = eye.pos.z > 30.4;
  for (const m of mac.list) for (const k of m.keys ?? []) k.touch = false; for (const h of player.held.values()) for (const m of mac.list) if (m.keys && m.group === h.q.group) for (const p of h.notes) { let k = p; while (k < m.span[0]) k += 12; while (k >= m.span[1]) k -= 12; const x = m.keys.find((y) => y.p === k); if (x) x.touch = true; }
  deck.update(dt);
  if (!calm.matches && wall - boil > 0.24) { boil = wall; paint.u.uBoil.value = (paint.u.uBoil.value + 0.137) % 1; } // 선이 살짝 끓는다: 네 장 그림의 손맛
  paint.u.uDim.value = editor.on && editor.cover ? 0.55 : 1; if (!(editor.on && editor.whole)) paint.draw(scene, eye.cam, wall); hud.update(eye, touch, wall); editor.update(dt, wall); stat.ms += (performance.now() - t0 - stat.ms) * 0.05;
  if (++seen > 90) { slow = raw > 0.021 && raw < 0.2 ? slow + 1 : Math.max(0, slow - 0.5); if (slow > 70 && paint.ratio > 0.9) { slow = 0; paint.ratio = Math.max(0.85, paint.ratio * 0.84); paint.resize(innerWidth, innerHeight); } }
};
let stopT = 0; requestAnimationFrame(frame);
lever.onBurst = () => { shown = calm.matches ? 0 : 4; bolt = calm.matches ? 0 : 1; train = -2.6; mind.drop = 1; kitty.pet(); };
board.onUse = () => { deck.mark = ''; };
window.studio = { T, lever, board, player, deck, capture, install, shelf, engine, mind, mac, eye, touch, hud, editor, paint, scene, place, stat, make, load, enter, visit, back };
document.documentElement.dataset.ready = '1';
