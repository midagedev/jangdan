//! 브라우저가 부르는 문. 글과 수의 배열만 오간다.
//!
//! 작업자(Worker)가 `make`나 `open`으로 곡을 끝까지 준비하고, 그 메모리를 통째로 소리 실에 넘긴다.

use jangdan_seq::arp::{Order, Way};
use jangdan_seq::{live::Deck, make};

static mut TEXT: String = String::new();
static mut STATE: Vec<f32> = Vec::new();
static mut BYTES: Vec<u8> = Vec::new();
static mut OUT: [f32; 256] = [0.0; 256];

/// 한 실에서만 돈다. 브라우저의 wasm 인스턴스는 실을 나누지 않는다.
fn say(s: String) -> usize {
    unsafe {
        TEXT = s;
        (&*&raw const TEXT).len()
    }
}

fn read(at: *mut u8, len: usize) -> String {
    let bytes = unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, len)) };
    String::from_utf8_lossy(&bytes).into_owned()
}

#[unsafe(no_mangle)]
pub extern "C" fn room(len: usize) -> *mut u8 {
    Box::leak(vec![0u8; len].into_boxed_slice()).as_mut_ptr()
}

/// 마지막으로 한 말의 자리.
#[unsafe(no_mangle)]
pub extern "C" fn text() -> *const u8 {
    unsafe { (&*&raw const TEXT).as_ptr() }
}

/// "장르 씨앗 [손잡이=수]…"로 곡을 짓는다. 악보의 길이를 돌려주고, 못 지으면 음수.
#[unsafe(no_mangle)]
pub extern "C" fn make(at: *mut u8, len: usize) -> i32 {
    let ask = read(at, len);
    let mut words = ask.split_whitespace();
    let genre = words.next().unwrap_or("house");
    let seed = words.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let knobs: Vec<(String, u32)> = words.filter_map(|w| w.split_once('=')).filter_map(|(k, v)| Some((k.to_string(), v.parse().ok()?))).collect();
    match make::song(genre, seed, &knobs) {
        Ok(s) => say(s) as i32,
        Err(e) => -(say(e) as i32),
    }
}

/// 첫 줄이 "갈래=씨앗 …", 나머지가 지은 곡의 글. 그 갈래만 다시 짓는다.
#[unsafe(no_mangle)]
pub extern "C" fn again(at: *mut u8, len: usize) -> i32 {
    let all = read(at, len);
    let (ask, old) = all.split_once('\n').unwrap_or(("", &all));
    let change: Vec<(String, u32)> = ask.split_whitespace().filter_map(|w| w.split_once('=')).filter_map(|(k, v)| Some((k.to_string(), v.parse().ok()?))).collect();
    match make::again(old, &change) {
        Ok(s) => say(s) as i32,
        Err(e) => -(say(e) as i32),
    }
}

/// 곡의 글을 몇 줄로 줄인다. 줄일 수 없으면 0.
#[unsafe(no_mangle)]
pub extern "C" fn brief(at: *mut u8, len: usize) -> i32 {
    make::brief(&read(at, len)).map_or(0, |s| say(s) as i32)
}

#[unsafe(no_mangle)]
pub extern "C" fn whole(at: *mut u8, len: usize) -> i32 {
    match make::whole(&read(at, len)) {
        Ok(s) => say(s) as i32,
        Err(e) => -(say(e) as i32),
    }
}

/// 악보를 연다. 틀렸으면 0이고 까닭은 `text`에 있다. `level`이 1이면 음량을 맞추고(오래 걸린다), 2면 어림한다.
#[unsafe(no_mangle)]
pub extern "C" fn open(at: *mut u8, len: usize, level: i32) -> *mut Deck {
    match Deck::new(&read(at, len)) {
        Ok(mut d) => {
            match level {
                1 => d.level(),
                2 => d.guess(),
                _ => {}
            }
            Box::into_raw(Box::new(d))
        }
        Err(e) => {
            say(e);
            std::ptr::null_mut()
        }
    }
}

fn deck<'a>(d: *mut Deck) -> &'a mut Deck {
    unsafe { &mut *d }
}

#[unsafe(no_mangle)]
pub extern "C" fn said() -> usize {
    unsafe { (&*&raw const TEXT).len() }
}

#[unsafe(no_mangle)]
pub extern "C" fn picture(d: *mut Deck) -> usize {
    say(deck(d).picture())
}

#[unsafe(no_mangle)]
pub extern "C" fn play(d: *mut Deck, on: i32) {
    deck(d).play(on != 0);
}

#[unsafe(no_mangle)]
pub extern "C" fn go(d: *mut Deck, tick: f64, soon: i32) {
    deck(d).go(tick, soon != 0);
}

#[unsafe(no_mangle)]
pub extern "C" fn cycle(d: *mut Deck, from: f64, to: f64) {
    deck(d).cycle(from, to);
}

/// 수가 아니면(NaN) 손을 놓는다. 파트가 음수면 전체 손잡이.
#[unsafe(no_mangle)]
pub extern "C" fn grip(d: *mut Deck, part: i32, knob: u32, v: f32) {
    deck(d).grip(part, knob as usize, (!v.is_nan()).then_some(v));
}

#[unsafe(no_mangle)]
pub extern "C" fn note(d: *mut Deck, part: u32, start: u32, dur: u32, pitch: i32, vel: f32) {
    deck(d).note(part as usize, start, dur, pitch, vel);
}

/// 건반을 누른다. 곡이 멈춰 있어도 울린다.
#[unsafe(no_mangle)]
pub extern "C" fn press(d: *mut Deck, part: u32, pitch: i32, vel: f32) {
    deck(d).press(part as usize, pitch, vel);
}

#[unsafe(no_mangle)]
pub extern "C" fn lift(d: *mut Deck, part: u32, pitch: i32) {
    deck(d).lift(part as usize, pitch);
}

/// 코드 하나(또는 이름이 같은 모두)를 바꾼다. 못 읽으면 0.
#[unsafe(no_mangle)]
pub extern "C" fn swap(d: *mut Deck, chord: u32, at: *mut u8, len: usize, all: i32) -> i32 {
    match deck(d).swap(chord as usize, &read(at, len), all != 0) {
        Ok(()) => 1,
        Err(e) => {
            say(e);
            0
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn offers(d: *mut Deck, chord: u32) -> usize {
    say(deck(d).offers(chord as usize))
}

/// 글을 WAV로 그린다. `part`가 0 이상이면 그 파트만. 못 읽으면 null이고 까닭은 `text`에 있다. 길이는 `midis`.
#[unsafe(no_mangle)]
pub extern "C" fn wav(at: *mut u8, len: usize, part: i32, volume: f32) -> *const u8 {
    match jangdan_seq::score::Score::parse(&read(at, len)) {
        Ok(s) => {
            let on: Vec<bool> = (0..s.parts.len()).map(|p| p as i32 == part).collect();
            unsafe {
                BYTES = jangdan_seq::wav::encode(&jangdan_seq::lint::render_at(&s, (part >= 0).then_some(&on[..]), volume));
                (&*&raw const BYTES).as_ptr()
            }
        }
        Err(e) => {
            say(e);
            std::ptr::null()
        }
    }
}

/// 미디 파일의 자리. 길이는 `midis`.
#[unsafe(no_mangle)]
pub extern "C" fn midi(d: *mut Deck) -> *const u8 {
    unsafe {
        BYTES = deck(d).midi();
        (&*&raw const BYTES).as_ptr()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn midis() -> usize {
    unsafe { (&*&raw const BYTES).len() }
}

#[unsafe(no_mangle)]
pub extern "C" fn tick(d: *mut Deck) -> f64 {
    deck(d).tick()
}

/// 손잡이를 돌리면 악보에 적을까.
#[unsafe(no_mangle)]
pub extern "C" fn record(d: *mut Deck, on: i32) {
    deck(d).record(on != 0);
}

/// 적힌 움직임이 바뀐 횟수. 바뀌었으면 `moves`로 글을 읽는다.
#[unsafe(no_mangle)]
pub extern "C" fn moved(d: *mut Deck) -> u32 {
    deck(d).moved
}

#[unsafe(no_mangle)]
pub extern "C" fn moves(d: *mut Deck) -> usize {
    say(deck(d).moves())
}

#[unsafe(no_mangle)]
pub extern "C" fn forget(d: *mut Deck, part: i32, knob: u32) {
    deck(d).forget(part, knob as usize);
}

/// 첫 줄이 "파트 음색", 나머지가 악보. 그 파트의 음색을 바꾼 글.
#[unsafe(no_mangle)]
pub extern "C" fn revoice(at: *mut u8, len: usize) -> i32 {
    let all = read(at, len);
    let (ask, src) = all.split_once('\n').unwrap_or(("", &all));
    let (part, preset) = ask.split_once(' ').unwrap_or((ask, ""));
    match jangdan_seq::live::revoice(src, part, preset) {
        Ok(s) => say(s) as i32,
        Err(e) => -(say(e) as i32),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn sounds() -> usize {
    say(jangdan_seq::live::sounds())
}

/// 오실로스코프가 볼 파트. 음수면 끈다.
#[unsafe(no_mangle)]
pub extern "C" fn watch(d: *mut Deck, part: i32) {
    deck(d).watch((part >= 0).then_some(part as usize));
}

/// 보고 있는 파트가 방금 낸 표본들. 수는 `states`.
#[unsafe(no_mangle)]
pub extern "C" fn scope(d: *mut Deck) -> *const f32 {
    unsafe {
        let s = &mut *&raw mut STATE;
        deck(d).scope(s);
        s.as_ptr()
    }
}

/// 곡 전체를 이 값으로 둔다.
#[unsafe(no_mangle)]
pub extern "C" fn fix(d: *mut Deck, part: u32, knob: u32, v: f32) {
    deck(d).fix(part as usize, knob as usize, v);
}

/// 적지 않고 돌린다. NaN이면 놓는다.
#[unsafe(no_mangle)]
pub extern "C" fn nudge(d: *mut Deck, part: i32, knob: u32, v: f32) {
    deck(d).turn(part, knob as usize, (!v.is_nan()).then_some(v));
}

/// 파트를 끄거나(-60) 켠다(NaN). 움직임으로 적지 않는다.
#[unsafe(no_mangle)]
pub extern "C" fn hush(d: *mut Deck, part: u32, v: f32) {
    deck(d).hush(part as usize, (!v.is_nan()).then_some(v));
}

#[unsafe(no_mangle)]
pub extern "C" fn leave(d: *mut Deck) {
    deck(d).leave();
}

#[unsafe(no_mangle)]
pub extern "C" fn set_volume(d: *mut Deck, v: f32) {
    deck(d).set_volume(v);
}

/// 누른 음을 아르페지오로 펼친다. 차례가 음수면 끈다.
#[unsafe(no_mangle)]
pub extern "C" fn arp(d: *mut Deck, part: u32, order: i32, every: u32, octaves: i32, gate: f32, hold: i32) {
    deck(d).arp(part as usize, Order::of(order).map(|order| Way { order, every, octaves, gate, hold: hold != 0 }));
}

#[unsafe(no_mangle)]
pub extern "C" fn block(d: *mut Deck) -> *const f32 {
    unsafe {
        let out = &mut *&raw mut OUT;
        deck(d).render(out);
        out.as_ptr()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn state(d: *mut Deck) -> *const f32 {
    unsafe {
        let s = &mut *&raw mut STATE;
        deck(d).state(s);
        s.as_ptr()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn states() -> usize {
    unsafe { (&*&raw const STATE).len() }
}

#[unsafe(no_mangle)]
pub extern "C" fn volume(d: *mut Deck) -> f32 {
    deck(d).volume()
}
