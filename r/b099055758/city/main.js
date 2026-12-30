// 놀이와 그림을 잇는다. 놀이의 속은 ../play/reels.js, 그림은 city.js.
// 하는 일은 넷뿐이다: 당기기, 보고 듣기, 도시 고르기, 보내기. 고치고 싶으면 Remix로 데려간다.
import { City } from './city.js';
import { U } from './look.js';
const OPEN = true; // false면 Remix를 숨긴다
const $ = (id) => document.getElementById(id), body = document.body.classList, clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
await document.fonts.load('40px "Do Hyeon"');
if (/hold|film/.test(location.search)) { for (const id of ['go', 'undo', 'top', 'title', 'cat', 'get', 'send', 'style', 'load']) $(id).style.display = 'none'; await import('./film.js'); } else {
  const { Reels, GENRES } = await import('../play/reels.js'), { Engine } = await import('../engine/engine.js');
  const NAME = { futurebass: 'Future bass', dnb: 'Drum & bass', lofi: 'Lo-fi', twostep: 'Two-step' }, label = (k) => NAME[k] ?? k[0].toUpperCase() + k.slice(1);
  const R = (window.R = new Reels({ songs: '../songs/' })), city = (window.city = new City($('c'))), tw = city.tw;
  // 소리 장치를 만드는 데 0.1초쯤 멈춘다. 당길 때 멈칫하지 않게 미리 만들어 두고, 손이 닿으면 깨운다.
  const warm = Engine.start().then((e) => { if (!R.e) { e.record(false); R.e = e; } }, () => {}), wake = () => { R.e?.ctx.resume().catch(() => {}); return warm; };
  // 도시는 곡의 씨앗에서 나온다. 지은 곡이 아니면(고친 곡의 주소) 제목에서.
  const key = () => { const s = R.e.seeds; return s ? Object.values(s).join('.') : R.title; };
  city.dead = true; city.playing = false; U.uDark.value = -200; for (let i = 0; i < 5; i++) tw.dark(i);
  let shown = 'house', pull = 0, want = 0, order = [], barNow = -1, pulls = 0, first = true;
  const blank = new Float32Array(64), eq = new Float32Array(64), tale = new Float32Array(64);
  // ── 창 ──
  const bands = () => { const b = R.bands(); for (let k = 0; k < 16; k++) for (let c = 0; c < 4; c++) eq[k * 4 + c] = 16 - k <= b[c] * 16 ? 1 : 0; return eq; };
  const story = () => { const S = R.story(); if (!S.length) return blank; for (let k = 0; k < 16; k++) { const s = S[Math.floor((k * S.length) / 16)], n = Math.max(1, Math.round(s.full * 4)); for (let c = 0; c < 4; c++) tale[k * 4 + c] = c < n ? (s.here ? 1 : 0.42) : 0; } return tale; };
  const face = (i, bar) => (i === 3 ? bands() : i === 4 ? story() : R.pattern(i, bar) ?? blank);
  // ── 놀이의 신호 ──
  const say = (x) => { const t = $('toast'); t.textContent = x; t.classList.add('up'); clearTimeout(say.t); say.t = setTimeout(() => t.classList.remove('up'), 2200); };
  const clack = (deep) => { const c = R.e?.ctx; if (!c) return; const n = c.createBufferSource(), b = c.createBuffer(1, 1700, c.sampleRate), d = b.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * Math.exp(-i / 190) * 0.5 + Math.sin(i * 0.011 * deep) * Math.exp(-i / 520) * 0.6; n.buffer = b; const g = c.createGain(); g.gain.value = 0.16; n.connect(g).connect(c.destination); n.start(); };
  const settle = (r, in_) => { tw.land(r.i, city.t + in_, null, Math.min(0.62, in_ * 0.7)); tw.all[r.i].fill = 1; };
  const undoable = () => { $('undo').disabled = !(R.undos > 0); $('remix').disabled = !OPEN || !R.remix(); };
  const map = () => city.life.read(R.song, R.reels.map((r) => R.parts(r.i)), R.story().map((x) => x.full));
  // 비행선이 가끔 끄는 글. 셋째 당김 뒤에 한 번, 그 뒤로는 열 번에 한 번
  const ASK = ['LIKE IT? GIVE US A STAR ★', 'THE CAT WANTS A STAR ★', 'NO SAMPLES. NO MODEL. ONE STAR? ★', '5 TOWERS. NEED STARS ★'], says = $('says'), sail = $('sail'); $('cat').onclick = () => { says.hidden = false; clearTimeout(says.t); says.t = setTimeout(() => (says.hidden = true), 3600); };
  const spots = () => { const q = city.sky.sail(city.cam, innerWidth, innerHeight); sail.hidden = !q; if (q) { const h = Math.max(44, q[3]); sail.style.cssText = `width:${q[2]}px;height:${h}px;transform:translate(${q[0]}px,${q[1] - (h - q[3]) / 2}px)`; } const [x, y, s] = city.catAt(); $('cat').style.cssText = `width:${s}px;height:${s * 1.1}px;transform:translate(${x - s / 2}px,${y}px)`; says.style.transform = `translate(${clamp(x + s * 0.12, 8, innerWidth - 66)}px,${y - 52}px)`; };
  let turning = false;
  R.on('spin', (list) => { turning = true; order = [...list]; visit(null); city.calm = 0; for (const r of list) city.life.raze(r.i); city.spin(list.map((r) => r.i)); body.add('played'); $('undo').disabled = true; })
    .on('song', () => { map(); if (!turning) for (let i = 0; i < 5; i++) city.life.raze(i); city.vary(key(), R.e.genre ?? R.kind, city.t + 0.45); for (let i = 0; i < 5; i++) city.life.build(i, city.t + 0.55); barNow = -1; undoable(); })
    .on('aim', (r, ms) => settle(r, ms / 1000))
    .on('stop', (r, last) => { if (!tw.all[r.i].fill) settle(r, 0.2); city.playing = true; city.calm = 1; city.hit(r.i); clack(last ? 0.7 : 1); const next = order[order.indexOf(r) + 1]; if (next) settle(next, (60 / R.song.tempo) * (first ? 4 : 2)); })
    .on('burst', () => { turning = false; first = false; undoable(); city.dusk = (8 * 60) / R.song.tempo; city.burst(city.t); city.finale(city.t); if (++pulls === 3) setTimeout(nudge, 5200); if (pulls % 10 === 3) city.note = ASK[((pulls - 3) / 10) % ASK.length]; })
    .on('genre', (k) => { $('style').textContent = label(k); if (k !== shown) { shown = k; city.become(k); } })
    .on('pattern', () => { if (!R.busy && R.song) map(); }).on('say', say);
  // ── 들어오자마자: 누르지 않아도 첫 곡이 흐른다. 브라우저가 소리를 막으면 그림만 흐르다가, 어디든 처음 누르면 단추가 눌린다 ──
  R.on('begin', () => { city.dead = false; city.waves[5] = { x: 0, z: -340, r: 6, a: 1 }; for (let i = 0; i < 5; i++) { const a = tw.all[i]; a.on = 1; for (const c of a.ch) c.on = 1; tw.set(i, face(i, R.at().bar)); } city.playing = true; city.calm = 1; barNow = -1; body.add('ready'); undoable(); setTimeout(() => R.mute && body.add('hushed'), 700); })
    .on('heard', () => { body.remove('hushed'); $('go').textContent = 'NEXT'; if (!turning && !going) first = false; });
  let again = false; try { again = !!localStorage.jangdanCame; localStorage.jangdanCame = 1; } catch {}
  warm.then(() => R.begin(again ? GENRES[Math.floor(Math.random() * GENRES.length)] : 'house'));
  addEventListener('click', (v) => { if (R.song && !R.mute) return; if (!v.target.closest?.('a,#style,#genres,#go,#load')) { v.stopPropagation(); v.preventDefault(); go(); } }, { capture: true });
  // 아래로 문지를 때 휴대폰이 새로고침이나 닫기로 알아듣지 않게 한다. 글 상자 안에서만 밀 수 있다.
  document.addEventListener('touchmove', (v) => { if (!v.target.closest?.('#text')) v.preventDefault(); }, { passive: false });
  // ── 보고 듣기: 누르면 다가가 그 소리만, 아무 데나 다시 누르면 돌아온다 ──
  function visit(o) {
    if (o && (R.busy || !R.song || city.focus)) return; if (!o && !city.focus) return; const ps = !o ? null : o.whole ? R.parts(o.t) : o.ps;
    city.visit(o); city.life.solo = ps?.length ? o : null; if (!R.busy) R.e?.solo(ps?.length ? ps : null, -60); if (o) $('what').textContent = ps?.length ? call(o) : 'THE WHOLE SONG'; body.toggle('near', !!o);
  }
  // 다가갔을 때 무엇을 듣는지. 엔진의 줄임 이름은 사람이 아는 이름으로 바꾼다
  const CALL = { ohat: 'open hat', hat: 'hi-hat', gtl: 'guitar', song: 'melody', twin: 'melody double', second: 'second violins', stac: 'short strings', bows: 'strings melody', gallop: 'running strings', star: 'music box', reply: 'answer', one: 'riff 1', two: 'riff 2', sub: 'sub bass', low: 'low bass', under: 'low melody', keys: 'keys', gem: 'sparkle', crown: 'high melody', high: 'high melody', wall: 'chord wall', bed: 'soft pad', bloom: 'chord swell', grr: 'growl', talk: 'talking bass', bite: 'bass bite', acid: 'acid bass', deep: 'deep bass', skin: 'hand drum', tap: 'soft kick', off: 'off-beat hat', top: 'top hat', dust: 'vinyl dust', hum: 'humming', chop: 'chopped chords', gate: 'gated chords', arp: 'arpeggio', harmony: 'harmony', snaps: 'finger snap', snap: 'finger snap' };
  const call = (o) => (o.whole ? `Only the ${R.reels[o.t].name}` : (() => { const n = [...new Set(o.ps.map((p) => CALL[R.song.parts[p].name] ?? R.song.parts[p].name.replace(/_/g, ' ')))]; return n.length > 2 ? `${n[0]} + ${n.length - 1} more` : n.join(' + '); })()).toUpperCase();
  // click만 듣는다. 손을 뗄 때 돌아오면, 되살아난 마천루의 자리가 같은 손길을 또 받는다.
  const cv = $('c'); let down = [0, 0]; cv.addEventListener('pointerdown', (v) => { down = [v.clientX, v.clientY]; });
  cv.addEventListener('click', (v) => { if (Math.hypot(v.clientX - down[0], v.clientY - down[1]) > 12) return; if (city.focus) return visit(null); const o = R.busy || !R.song ? null : city.ground(v.clientX, v.clientY); if (o && o.far === undefined) visit(o); });
  addEventListener('keydown', (v) => { if (v.key !== 'Escape') return; if (!$('take').hidden) take(false); else if (!$('genres').hidden) pick(false); else visit(null); });
  const over = R.reels.map((r, i) => { const b = document.createElement('button'); b.setAttribute('aria-label', `Listen to ${r.name}`); b.onclick = () => (R.song ? visit({ t: i, whole: true }) : say('Press play first')); $('over').append(b); return b; });
  // ── 단추 ── 누르면 다음 곡. 맨 처음에는 화면 어디를 눌러도 단추가 눌린다.
  const big = $('go'); let held = false, going = false;
  const go = () => { if (R.busy || going) return; going = true; if (!R.song || R.mute) R.eager = true; want = 1; R.tension(1); wake(); setTimeout(() => { want = 0; warm.then(() => R.pull()).finally(() => { going = false; }); }, 170); };
  big.addEventListener('pointerdown', () => { if (!R.busy) { held = true; want = 1; } }); for (const k of ['pointerup', 'pointercancel', 'pointerleave']) big.addEventListener(k, () => { if (held) { held = false; if (!going) want = 0; } }); big.onclick = go;
  addEventListener('keydown', (v) => { if ((v.key === ' ' || v.key === 'Enter') && !v.repeat && document.activeElement === document.body) { v.preventDefault(); go(); } });
  const place = () => { if (city.air > 0.02 || city.focus || city.near > 0.02 || city.busy) return; R.reels.forEach((r, i) => { const [x, y] = city.where(i, -1.1), [x2, y2] = city.where(i, 15), w = Math.max(44, city.wide(i)), y1 = Math.min(y2, innerHeight * 0.8); over[i].style.cssText = `width:${w}px;height:${Math.max(44, y1 - y)}px;transform:translate(${clamp((x + x2) / 2 - w / 2, 0, innerWidth - w)}px,${y}px)`; }); const [bx, by, br] = city.buttonAt(), d = Math.max(84, br * 2); big.style.cssText = `width:${d}px;height:${d}px;transform:translate(${bx - d / 2}px,${by - d / 2}px);font-size:${Math.round(d * 0.24)}px`;
    // Download와 Send는 창턱 위, NEXT의 왼쪽. 도시는 눌러서 듣는 자리라 글자를 얹지 않는다
    const edge = innerWidth > 760 ? 14 : 6, gy = by - (innerWidth > 760 ? 14 : 4); $('get').style.transform = `translate(${edge}px,${gy}px)`; $('send').style.transform = `translate(${edge + $('get').offsetWidth}px,${gy}px)`; };
  // ── 도시 고르기, 되돌리기, 보내기, 데려가기 ──
  const pick = (on) => { $('genres').hidden = !on; body.toggle('pick', on); if (on) $('genres').querySelector('button').focus({ preventScroll: true }); }; for (const k of GENRES) { const b = document.createElement('button'); b.textContent = label(k); b.onclick = () => { pick(false); wake().then(() => R.genre(k)); }; $('genres').append(b); } $('genres').addEventListener('click', (v) => { if (v.target === $('genres')) pick(false); });
  $('style').onclick = () => !R.busy && pick(true); $('undo').onclick = async () => { await R.undo(); undoable(); };
  const copy = async (x) => { try { await navigator.clipboard.writeText(x); return true; } catch { return false; } };
  // 지금 곡을 파일로. 누구나 아무 데나 쓴다(CC0).
  $('get').onclick = async () => {
    const b = $('get'); if (!R.song || R.busy || b.disabled) return; b.disabled = true; b.textContent = 'Making it…';
    try { const f = await R.file(), a = document.createElement('a'), u = URL.createObjectURL(f.blob); a.href = u; a.download = f.name; a.click(); setTimeout(() => URL.revokeObjectURL(u), 60000); say('Free for any use. No credit needed'); }
    catch (x) { console.error(x); say("Couldn't make the file. Try again"); } finally { b.disabled = false; b.textContent = 'Download'; }
  };
  $('send').onclick = async () => { if (!R.song) return say('Press play first'); const url = await R.send(); if (navigator.share && matchMedia('(pointer: coarse)').matches) { try { return await navigator.share({ title: 'Jangdan', url }); } catch (x) { if (x.name === 'AbortError') return; } } if (await copy(url)) say('Link copied'); else { location.hash = url.split('#')[1]; say('Copy the address above'); } };
  function take(on) { const x = on ? R.remix() : null; $('take').hidden = !x; body.toggle('pick', !!x); if (x) { $('text').textContent = x.text; $('copy').textContent = 'Copy'; $('copy').focus({ preventScroll: true }); } else if (on === false) $('remix').focus({ preventScroll: true }); }
  $('remix').onclick = () => !R.busy && take(true); $('take').addEventListener('click', (v) => { if (v.target === $('take')) take(false); });
  $('copy').onclick = async () => { if (await copy($('text').textContent)) $('copy').textContent = 'Copied'; else { const s = getSelection(); s.selectAllChildren($('text')); $('copy').textContent = 'Selected'; } };
  function nudge() { if (!OPEN) return; try { if (localStorage.jangdanRemix) return; localStorage.jangdanRemix = 1; } catch {} $('remix').classList.add('hey'); }
  // ── 드론: 가만 두면 난다. NEXT는 첫 손길에 다음 곡으로, 그 밖의 첫 손길은 창가로 돌아오기만 한다. GitHub, Download, Send는 나는 동안에도 눌린다 ──
  let landed = -1e9; const keeps = (v) => { if (v.target.closest?.('#go')) { city.touch(); return true; } return v.target.closest?.('.star,#get,#send,#sail'); }, stop = (v) => { v.stopImmediatePropagation(); v.preventDefault(); };
  addEventListener('pointerdown', (v) => { if (keeps(v)) return; if (city.touch()) { landed = performance.now(); stop(v); } }, { capture: true });
  addEventListener('click', (v) => { if (!keeps(v) && performance.now() - landed < 900) stop(v); }, { capture: true });
  addEventListener('keydown', (v) => { if (['Tab', 'Shift', 'Control', 'Alt', 'Meta'].includes(v.key)) return void (city.idle = 0); if (city.touch()) stop(v); }, { capture: true }); addEventListener('wheel', () => city.touch(), { passive: true });
  let slow = 0;
  // ── 한 장면 ──
  let last = performance.now();
  const frame = (now) => {
    requestAnimationFrame(frame); const raw = (now - last) / 1000, dt = Math.min(0.05, raw); last = now; const at = R.at(), s = R.song; pull += (want - pull) * Math.min(1, dt * (want > pull ? 22 : 12)); city.pull = pull;
    // 처음부터 조금 닫힌 곡(로파이)도 있다. 그 곡에서 가장 열렸던 때를 1로 본다
    if (s) { const f = R.filter(); if (f && !R.busy) { if (frame.of !== s) { frame.of = s; frame.top = 0.5; } frame.top = Math.max(frame.top, f.open); city.filter = { open: Math.min(1, f.open / frame.top), twist: f.twist }; } else city.filter = null; city.tick = at.bar * s.bar + (at.step + at.part) * 240; city.loud = (p) => R.e.now.parts[p]?.loud ?? 0; { const b = R.bands(), q = [0, 1, 2, 3].map((r) => R.loud(r)), all = Math.hypot(...q); city.levels = [[Math.max(R.kick(), q[0] * 0.25)], [q[1]], [q[2]], [q[3], ((b[0] + b[1] + b[2] + b[3]) / 4) ** 4], [all]]; }
      if (at.bar !== barNow) { barNow = at.bar; for (const r of R.reels) if (!r.spinning && !r.dark && r.i < 3) tw.set(r.i, face(r.i, at.bar)); }
      for (const r of R.reels) { const a = tw.all[r.i]; if (a.fill) { a.next = face(r.i, at.bar); if (!r.spinning && a.ch.every((c) => c.mode !== 1 && c.mode !== 2)) a.fill = 0; } else if (r.i > 2 && !r.spinning && !r.dark) tw.set(r.i, face(r.i, at.bar)); } }
    city.mayFly = !!s && !R.mute && !R.busy && $('genres').hidden && $('take').hidden; city.step(dt); body.toggle('aloft', city.aloft || city.air > 0.3); slow = city.aloft && city.air === 1 ? slow + (raw > 0.033 ? 1 : -1.5) : 0; slow = Math.max(0, slow); if (slow > 45) { slow = 0; city.town.h.thin(); } body.toggle('busy', city.busy || (city.t > city.burstAt && city.t < city.burstAt + 2.5)); place(); spots(); city.ledge.call = body.contains('played') ? 0 : 1; city.draw();
  };
  addEventListener('resize', () => city.resize()); requestAnimationFrame(frame);
}
window.ready = true;
