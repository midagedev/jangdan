//! 작곡기. 장르와 씨앗에서 악보를 만든다: 화성 → 리듬 → 멜로디 → 편곡 → 음색 → 믹싱.
//!
//! 씨앗은 갈래마다 따로 흐른다. 그래서 `melody=7`처럼 한 갈래만 바꾸면 나머지는 그대로다.
//! 결과는 사람과 에이전트가 고칠 수 있는 보통 악보다. 나가기 전에 `lint`로 고칠 것이 없는지 보고,
//! 있으면 멜로디를 다시 만든다. 악보 읽기와 점검이 쓰는 `rhythm::starts`, `harmony::voicing`, `harmony::clashes`는 증명되어 있다.

use crate::desk::Spectrum;
use crate::harmony::stack;
use crate::math::Rng;
use crate::player::Player;
use crate::score::Score;
use crate::theory::{Chord, parse_chord, pitch_name};
use crate::{BLOCK, lint};

mod aria;
mod chip;
mod club;
mod color;
mod direct;
mod film;
mod hook;
mod idol;
mod more;
mod motif;
mod night;
mod rave;
mod still;
mod street;
mod taste;
mod wub;

pub const GENRES: &[(&str, &str)] = &[
    ("lofi", "로파이: 재즈 화성, 느린 스윙, 플루트나 비브라폰"),
    ("dubstep", "덥스텝: 단조, 화음 드롭과 베이스 드롭"),
    ("trap", "트랩: 길게 미끄러지는 808, 쪼개지는 하이햇, 종소리 가락"),
    ("futurebass", "퓨처 베이스: 출렁이는 넓은 화음, 밝은 진행"),
    ("dnb", "드럼 앤 베이스: 뛰는 드럼, 걷는 베이스"),
    ("techno", "애시드 테크노: 우는 303과 킥의 울림. 가락과 화음 없이 필터가 움직인다"),
    ("trance", "트랜스: 긴 브레이크다운의 노래, 쪼갠 슈퍼소, 굴러가는 베이스"),
    ("house", "하우스: 네 박 킥 사이의 베이스와 화음 찌르기, 짧은 반복구"),
    ("electronica", "따뜻한 일렉트로니카: 뜯는 소리 하나로 열고 둥근 저음과 부드러운 네 박 킥이 함께 내려앉는다. 영상에 깔기 좋다"),
    ("aria", "아리아: 달리는 하우스와 피아노 위에서 바이올린이 길게 노래하다 한 옥타브 위로 뛰어오른다"),
    ("twostep", "투스텝: 비껴 치는 킥, 깊은 저음, 안개 낀 단조 화음. 느리고 말수가 적은 밤"),
    ("synthwave", "신스웨이브: 옥타브로 튀는 베이스, 문 닫는 잔향의 스네어, 길게 노래하는 리드"),
    ("eurobeat", "유로비트: 노래보다 화려한 신스 리프, 위로 튀는 옥타브 베이스"),
    ("hardcore", "해피 하드코어: 장조의 외치는 가락, 찌그러진 킥과 엇박의 동크"),
    ("ambient", "앰비언트: 길이가 다른 고리들이 겹치는 느린 울림. 씨앗에 따라 잔잔한 맥박이 흐른다"),
    ("chiptune", "칩튠: 펄스 둘, 삼각파, 잡음. 아르페지오로 내는 화음"),
    ("vocaloid", "보컬로이드풍: 빠르고 촘촘한 가락, 왕도 진행, 사비에서 단3도 위로"),
];
pub const KNOBS: &[&str] = &["harmony", "rhythm", "melody", "form", "sound", "direct"];

struct Dice(Rng);

impl Dice {
    fn new(seed: u32, salt: u32) -> Dice {
        let mut r = Rng((seed.wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(40_503).wrapping_add(0x5bd1_e995)) | 1);
        for _ in 0..4 {
            r.next_u32();
        }
        Dice(r)
    }

    fn unit(&mut self) -> f32 {
        self.0.unit()
    }

    fn yes(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n - 1)
    }

    fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }

    /// 무게대로 하나를 고른다.
    fn pick<T: Copy>(&mut self, all: &[(T, f32)]) -> T {
        let mut x = self.unit() * all.iter().map(|a| a.1).sum::<f32>();
        for (v, w) in all {
            x -= w;
            if x < 0.0 {
                return *v;
            }
        }
        all[all.len() - 1].0
    }
}

// ───────────── 화성 ─────────────

const NAMES: [&str; 12] = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

/// 한 마디의 코드: (이름, 16분음표 수).
type Bar = Vec<(String, u32)>;

/// 한 코드가 울리는 동안의 실제 음들.
struct Slot {
    at: u32,
    len: u32,
    chord: Chord,
    keys: Vec<i32>,
    pad: Vec<i32>,
    wall: Vec<i32>,
    bass: i32,
}

/// 반음이 맞닿거나 단9도로 부딪친다.
fn rubs(a: i32, b: i32) -> bool {
    matches!((a - b).abs(), 1 | 13)
}

/// 코드를 `center` 근처에 놓는다. 저희끼리도 `others`와도 반음이나 단9도로 부딪치지 않는 것만 보고,
/// 그 가운데 앞 화음에서 가장 적게 움직이는 것을 고른다. 음 하나를 빼야만 되면 뺀다.
fn place(chord: &Chord, center: i32, bare: bool, prev: &[i32], others: &[i32]) -> Vec<i32> {
    let mut tones: Vec<u32> = chord.tones.iter().map(|t| t.rem_euclid(12) as u32).collect();
    if tones.len() > 4 {
        tones.remove(if bare { 0 } else { 2 });
    }
    let mut sets = vec![(0, tones.clone())];
    for skip in 0..tones.len() {
        let mut t = tones.clone();
        t.remove(skip);
        if t.len() >= 2 {
            sets.push((if chord.tones.len() > 3 { 9 } else { 25 }, t));
        }
    }
    let mut best: Option<(i32, Vec<i32>)> = None;
    for (toll, set) in &sets {
        for inversion in 0..set.len() {
            for low in center - 15..center {
                let close: Vec<i32> = stack(set, inversion, low.max(24) as u32).iter().map(|p| *p as i32).collect();
                let mut open = close.clone();
                if open.len() >= 4 {
                    // 위에서 둘째 음을 한 옥타브 내린 넓은 배치.
                    let k = open.len() - 2;
                    open[k] -= 12;
                    open.sort();
                }
                for v in [close, open] {
                    let clean = v.iter().enumerate().all(|(i, a)| v[..i].iter().chain(others).all(|b| !rubs(*a, *b)));
                    if !clean || v[0] < center - 14 || v[v.len() - 1] > center + 14 {
                        continue;
                    }
                    let moved: i32 = if prev.is_empty() { 0 } else { v.iter().map(|p| prev.iter().map(|q| (p - q).abs()).min().unwrap()).sum() };
                    let mean = v.iter().sum::<i32>() / v.len() as i32;
                    let cost = toll + moved + 2 * (mean - center).abs();
                    if best.as_ref().is_none_or(|b| cost < b.0) {
                        best = Some((cost, v));
                    }
                }
            }
        }
    }
    best.map(|b| b.1).unwrap_or_default()
}

/// 코드 줄을 실제 음으로. `centers`는 건반·패드·화음 벽의 중심.
fn voice(bars: &[Bar], centers: [i32; 3], bare: bool, floor: i32) -> Vec<Slot> {
    let mut out: Vec<Slot> = Vec::new();
    for (b, bar) in bars.iter().enumerate() {
        let mut at = b as u32 * 16;
        for (name, len) in bar {
            let chord = parse_chord(name).unwrap();
            let bass = floor + (chord.bass - floor).rem_euclid(12);
            let mut heard = vec![bass, bass + 12];
            let mut hands: Vec<Vec<i32>> = Vec::new();
            for (k, center) in centers.into_iter().enumerate() {
                let empty = Vec::new();
                let prev = out.last().map_or(&empty, |s| [&s.keys, &s.pad, &s.wall][k]);
                let v = if center > 0 { place(&chord, center, bare, prev, &heard) } else { Vec::new() };
                heard.extend(&v);
                hands.push(v);
            }
            let wall = hands.pop().unwrap();
            let pad = hands.pop().unwrap();
            out.push(Slot { at, len: *len, chord, keys: hands.pop().unwrap(), pad, wall, bass });
            at += len;
        }
    }
    out
}

/// 무늬의 `*`와 `_`를 그 자리의 음으로 바꾼다. 둘째부터 이어지는 `_+`는 한 옥타브 위다.
fn filled(pattern: &str, slots: &[Slot], hand: fn(&Slot) -> &Vec<i32>) -> String {
    let mut bars = Vec::new();
    let mut last = String::new();
    for (b, bar) in pattern.split(" | ").enumerate() {
        let bar = if bar == "%" { last.clone() } else { bar.to_string() };
        let mut at = b as u32 * 16;
        let mut words = Vec::new();
        for word in bar.split_whitespace() {
            let Some((body, len)) = word.split_once(':') else {
                words.push(word.to_string());
                continue;
            };
            let slot = slots.iter().rev().find(|s| s.at <= at).unwrap();
            let body = match body {
                "*" if hand(slot).is_empty() => "-".to_string(),
                "*" => format!("[{}]", hand(slot).iter().map(|p| pitch_name(*p)).collect::<Vec<_>>().join(" ")),
                "_" => pitch_name(slot.bass),
                "_+" => pitch_name(slot.bass + 12),
                b => b.to_string(),
            };
            words.push(format!("{body}:{len}"));
            let cells: String = len.chars().take_while(|c| c.is_ascii_digit()).collect();
            at += cells.parse::<u32>().unwrap_or(0);
        }
        let done = words.join(" ");
        bars.push(done);
        last = bar;
    }
    repeat(&bars)
}

struct Harmony {
    slots: Vec<Slot>,
    tonic: i32,
    minor: bool,
    /// 네 마디 두 번. 둘째는 끝을 바꾼다.
    bars: Vec<Bar>,
}

impl Harmony {
    fn scale(&self) -> [i32; 7] {
        if self.minor { [0, 2, 3, 5, 7, 8, 10] } else { [0, 2, 4, 5, 7, 9, 11] }
    }

    fn text(bars: &[Bar]) -> String {
        let bars: Vec<String> = bars
            .iter()
            .map(|b| if b.len() == 1 { b[0].0.clone() } else { b.iter().map(|(n, l)| format!("{n}:{l}")).collect::<Vec<_>>().join(" ") })
            .collect();
        bars.join(" | ")
    }

    fn slot(&self, at: u32) -> &Slot {
        self.slots.iter().find(|s| at % 128 < s.at + s.len).unwrap()
    }

    /// 여덟 마디 안의 16분음표 자리에서 울리는 코드.
    fn at(&self, at: u32) -> &Chord {
        &self.slot(at).chord
    }

    /// 이 음이 그 자리에서 얼마나 거슬리는가. 0 = 코드 음, 1 = 긴장음, 9 = 피할 음.
    fn rough(&self, at: u32, pitch: i32) -> i32 {
        let s = self.slot(at);
        let near = s.keys.iter().chain(&s.pad).chain(&s.wall).any(|p| rubs(*p, pitch));
        if near || s.chord.tones.iter().any(|t| !s.chord.has(pitch) && (pitch - t).rem_euclid(12) == 1) {
            9
        } else if s.chord.has(pitch) {
            0
        } else {
            1
        }
    }

    fn splits(&self, bar: usize) -> bool {
        self.bars[bar % 8].len() > 1
    }
}

fn name(root: i32, kind: &str) -> String {
    format!("{}{kind}", NAMES[root.rem_euclid(12) as usize])
}

/// 장조의 기능을 따라 걷는 재즈 진행. 네 마디의 끝은 늘 첫 코드로 이끈다.
fn jazz(d: &mut Dice) -> Harmony {
    let tonic = d.below(12) as i32;
    // 도수: 0=I 1=ii 2=iii 3=IV 4=V 5=vi 6=iv(빌려 온 단조)
    let next: [&[(usize, f32)]; 7] = [
        &[(5, 3.0), (3, 3.0), (2, 2.0), (1, 1.5), (6, 0.5)],
        &[(4, 5.0), (2, 1.0), (3, 0.6)],
        &[(5, 4.0), (3, 2.0)],
        &[(2, 3.0), (1, 2.0), (4, 1.5), (6, 1.5), (0, 1.0)],
        &[(0, 4.0), (5, 2.0), (3, 1.0)],
        &[(1, 4.0), (3, 2.0), (4, 1.0), (2, 1.0)],
        &[(0, 4.0), (2, 1.5)],
    ];
    let root = [0, 2, 4, 5, 7, 9, 5];
    let kinds: [&[(&str, f32)]; 7] = [
        &[("maj9", 4.0), ("69", 1.0), ("maj7", 1.0)],
        &[("m9", 4.0), ("m7", 1.0), ("m11", 1.0)],
        &[("m7", 1.0)],
        &[("maj9", 4.0), ("maj7", 1.5)],
        &[("9sus4", 3.0), ("13", 2.0), ("9", 1.0)],
        &[("m9", 4.0), ("m7", 1.0), ("m11", 0.7)],
        &[("m6", 1.0), ("m9", 1.0)],
    ];
    let first = d.pick(&[(0usize, 3.0), (3, 4.0), (5, 2.0), (1, 2.0)]);
    let walk = |d: &mut Dice| loop {
        let mut w = vec![first];
        while w.len() < 4 {
            let n = d.pick(next[w[w.len() - 1]]);
            w.push(n);
        }
        // 마지막이 첫 코드로 이어질 수 있고, 같은 곳만 맴돌지 않아야 한다.
        let turns = next[w[3]].iter().any(|n| n.0 == first) || w[3] == 4;
        let mut kinds = w.clone();
        kinds.sort();
        kinds.dedup();
        if turns && kinds.len() >= 3 {
            return w;
        }
    };
    let one = walk(d);
    let mut two = one.clone();
    if d.yes(0.7) {
        // 둘째 네 마디는 앞부분을 지키고 끝을 바꾼다.
        for _ in 0..20 {
            let w = walk(d);
            if w != one {
                two[2..].copy_from_slice(&w[2..]);
                break;
            }
        }
        if !next[two[1]].iter().any(|n| n.0 == two[2]) {
            two = one.clone();
        }
    }
    let line: Vec<usize> = one.iter().chain(&two).copied().collect();
    let named: Vec<String> = line.iter().map(|k| name(tonic + root[*k], d.pick(kinds[*k]))).collect();
    let mut bars: Vec<Bar> = named.iter().map(|n| vec![(n.clone(), 16)]).collect();
    // 다음 코드를 5도 위에서 끌어당기는 코드(또는 반음 위의 대리)를 마디 뒤쪽에 넣는다.
    let mut added = 0;
    for b in 0..8 {
        let to = line[(b + 1) % 8];
        let target = tonic + root[to];
        let small = matches!(to, 1 | 2 | 5 | 6);
        if line[b] == to || added >= 4 || b == 0 {
            continue;
        }
        let already = (tonic + root[line[b]] - target).rem_euclid(12) == 7;
        if already && d.yes(0.55) {
            // V 앞에 그 ii를 붙인다.
            let two = name(target + 2, if small { "m7b5" } else { "m9" });
            let five = if small { name(target + 7, "7b9") } else { bars[b][0].0.clone() };
            bars[b] = vec![(two, 8), (five, 8)];
            added += 1;
        } else if !already && d.yes(0.38) {
            let pull = if small { name(target + 7, "7b9") } else if d.yes(0.3) { name(target + 1, "maj7") } else { name(target + 7, "13") };
            bars[b] = vec![(bars[b][0].0.clone(), 8), (pull, 8)];
            added += 1;
        }
    }
    Harmony { slots: voice(&bars, [62, 62, 0], true, 34), tonic, minor: false, bars }
}

/// 자연단음계 위의 넓은 화음. 한 마디에 하나씩, 끝은 첫 코드로 돌아간다.
fn dark(d: &mut Dice) -> Harmony {
    let tonic = d.pick(&[(5, 3.0), (6, 2.0), (4, 2.0), (3, 1.5), (7, 1.5), (2, 1.0), (8, 1.0)]);
    // 0=i 1=III 2=iv 3=v 4=VI 5=VII 6=V(이끔음)
    let next: [&[(usize, f32)]; 7] = [
        &[(4, 3.0), (1, 2.0), (5, 2.0), (2, 1.5)],
        &[(5, 3.0), (4, 2.0), (2, 1.0)],
        &[(5, 2.0), (0, 1.5), (4, 1.0), (6, 1.0)],
        &[(4, 3.0), (0, 1.0)],
        &[(5, 5.0), (0, 1.5), (1, 1.5), (2, 0.7)],
        &[(0, 5.0), (1, 2.0), (3, 1.0), (4, 1.0)],
        &[(0, 1.0), (4, 0.7)],
    ];
    let root = [0, 3, 5, 7, 8, 10, 7];
    let kinds: [&[(&str, f32)]; 7] = [
        &[("m7", 3.0), ("madd9", 2.0), ("m", 1.0)],
        &[("", 2.0), ("add9", 2.0)],
        &[("m7", 2.0), ("madd9", 1.0)],
        &[("m7", 1.0)],
        &[("add9", 3.0), ("maj7", 2.0)],
        &[("", 3.0), ("add9", 1.0), ("sus4", 0.7)],
        &[("", 1.0)],
    ];
    let first = d.pick(&[(4usize, 5.0), (0, 4.0), (1, 1.0)]);
    let walk = |d: &mut Dice| loop {
        let mut w = vec![first];
        while w.len() < 4 {
            let n = d.pick(next[w[w.len() - 1]]);
            w.push(n);
        }
        let mut k = w.clone();
        k.sort();
        k.dedup();
        if next[w[3]].iter().any(|n| n.0 == first) && k.len() >= 3 && w.contains(&0) {
            return w;
        }
    };
    let one = walk(d);
    let mut line = one.clone();
    line.extend(&one);
    if d.yes(0.5) {
        let w = walk(d);
        if next[line[5]].iter().any(|n| n.0 == w[2]) {
            line[6] = w[2];
            line[7] = w[3];
        }
    }
    let bars: Vec<Bar> = line.iter().map(|k| vec![(name(tonic + root[*k], d.pick(kinds[*k])), 16)]).collect();
    Harmony { slots: voice(&bars, [67, 62, 62], false, 29), tonic, minor: true, bars }
}

// ───────────── 멜로디 ─────────────

#[derive(Clone, Copy, PartialEq, Debug)]
struct Tone {
    /// 여덟 마디 안의 16분음표 자리.
    at: u32,
    len: u32,
    pitch: i32,
}

struct Style {
    lengths: &'static [(u32, f32)],
    /// 마디 앞에서 쉬는 칸.
    lead: &'static [(u32, f32)],
    /// 마디 끝에 남기는 칸.
    rest: &'static [(u32, f32)],
    low: i32,
    high: i32,
    /// 마디당 음 수의 목표.
    dense: f32,
    /// 당김음 비율의 목표.
    push: f32,
    /// 음역의 목표(반음).
    span: f32,
    forms: &'static [Form],
}

/// 한 마디짜리 동기: 리듬과, 음에서 음으로 가는 음계 걸음.
#[derive(Clone)]
struct Motif {
    beats: Vec<(u32, u32)>,
    steps: Vec<i32>,
}

fn motif(d: &mut Dice, s: &Style) -> Motif {
    let end = 16 - d.pick(s.rest);
    let mut at = d.pick(s.lead);
    let mut beats = Vec::new();
    while at < end {
        let len = d.pick(s.lengths).min(end - at);
        beats.push((at, len));
        at += len;
    }
    let mut steps = vec![0];
    let mut last = 0i32;
    for _ in 1..beats.len() {
        // 순차가 많고, 크게 뛰면 다음은 반대쪽으로 걷는다.
        let step = if last.abs() >= 3 {
            -last.signum() * d.pick(&[(1, 4.0), (2, 1.5)])
        } else {
            d.pick(&[(0, 1.2), (1, 3.0), (2, 1.6), (3, 0.9), (4, 0.5), (5, 0.25)]) * if d.yes(0.5) { 1 } else { -1 }
        };
        steps.push(step);
        last = step;
    }
    Motif { beats, steps }
}

/// 네 마디 두 번의 짜임. (동기 번호, 걸음 이동, 끝을 바꾸는가). 동기 3은 마무리.
type Form = [(usize, i32, bool); 8];
const FORMS: &[Form] = &[
    [(0, 0, false), (0, -1, true), (1, 0, false), (3, 0, false), (0, 0, false), (0, 1, true), (1, 2, false), (3, 0, false)],
    [(0, 0, false), (1, 0, false), (0, -1, false), (3, 0, false), (0, 0, false), (1, 0, true), (2, 2, false), (3, 0, false)],
    [(0, 0, false), (0, 1, false), (0, 2, true), (3, 0, false), (0, 0, false), (0, 1, false), (2, 3, false), (3, 0, false)],
    [(0, 0, false), (1, 0, false), (0, 0, true), (1, -1, true), (0, 1, false), (1, 1, false), (2, 2, false), (3, 0, false)],
];

struct Theme {
    motifs: [Motif; 4],
    form: usize,
}

fn theme(d: &mut Dice, s: &Style) -> Theme {
    let mut end = motif(d, s);
    // 마무리는 짧게 치고 길게 머문다.
    let keep = d.pick(&[(1usize, 1.0), (2, 2.0), (3, 2.0)]).min(end.beats.len());
    end.beats.truncate(keep);
    end.steps.truncate(keep);
    let last = keep - 1;
    end.beats[last].1 = d.pick(&[(4, 1.0), (6, 2.0), (8, 2.0)]).min(16 - end.beats[last].0);
    Theme { motifs: [motif(d, s), motif(d, s), motif(d, s), end], form: d.below(s.forms.len()) }
}

fn sing(d: &mut Dice, s: &Style, h: &Harmony, t: &Theme) -> Vec<Tone> {
    let scale = h.scale();
    let pitch = |deg: i32| 60 + h.tonic + scale[deg.rem_euclid(7) as usize] + 12 * deg.div_euclid(7);
    // 음역의 아래쪽에서 시작해 뒤로 갈수록 오를 자리를 남긴다.
    let mut home = 0;
    while pitch(home) < s.low + 3 {
        home += 1;
    }
    while pitch(home) > s.low + 9 {
        home -= 1;
    }
    let home = home + d.below(4) as i32;
    let mut out: Vec<Tone> = Vec::new();
    let mut prev = home;
    for (b, (m, shift, tail)) in s.forms[t.form].iter().enumerate() {
        let motif = &t.motifs[*m];
        let mut deg = if *m == 3 { prev + d.pick(&[(-1, 2.0), (0, 1.0), (1, 1.0)]) } else { home + shift };
        let half = motif.steps.len() / 2;
        for (k, (at, len)) in motif.beats.iter().enumerate() {
            let step = if *tail && k > half { d.pick(&[(-1, 2.0), (1, 2.0), (-2, 1.0), (2, 1.0), (0, 0.5)]) } else { motif.steps[k] };
            deg += step;
            while pitch(deg) > s.high {
                deg -= 2;
            }
            while pitch(deg) < s.low {
                deg += 2;
            }
            let here = b as u32 * 16 + at;
            let heavy = at % 8 == 0 || *len >= 4;
            let last = *m == 3 && k + 1 == motif.beats.len();
            // 센 자리의 긴장음은 셋에 하나쯤 남긴다. 피할 음과 마지막 음은 가장 가까운 코드 음으로 옮긴다.
            let allow = if last { 0 } else if heavy && d.yes(0.65) { 0 } else { 1 };
            let bad = |deg: i32| {
                let mut worst = 0;
                for k in (0..*len).step_by(2) {
                    worst = worst.max(h.rough(here + k, pitch(deg)));
                }
                worst > allow && (heavy || *len >= 2)
            };
            if bad(deg) {
                let way = if step >= 0 { 1 } else { -1 };
                for off in [way, -way, 2 * way, -2 * way, 3 * way] {
                    let p = pitch(deg + off);
                    if !bad(deg + off) && p >= s.low && p <= s.high {
                        deg += off;
                        break;
                    }
                }
            }
            out.push(Tone { at: here, len: *len, pitch: pitch(deg) });
        }
        prev = deg;
    }
    out
}

/// 목표에서 벗어난 만큼 깎는다.
fn near(x: f32, want: f32, wide: f32) -> f32 {
    -((x - want).abs() / wide).min(3.0)
}

/// 멜로디의 점수. 걸음·음역·당김·밀도의 목표는 미디 멜로디 499곡의 장르별 중간값을 보고 정했다.
/// 꼭대기의 자리, 긴장음의 수, 앞뒤의 끝맺음은 작곡 관습이다. 점수는 어설픈 것을 거를 뿐 좋다는 뜻은 아니다.
fn worth(m: &[Tone], s: &Style, h: &Harmony) -> f32 {
    if m.len() < 12 {
        return -99.0;
    }
    let n = m.len() as f32;
    let leaps: Vec<i32> = m.windows(2).map(|w| w[1].pitch - w[0].pitch).collect();
    let share = |lo: i32, hi: i32| leaps.iter().filter(|i| (lo..=hi).contains(&i.abs())).count() as f32 / leaps.len() as f32;
    let top = m.iter().map(|t| t.pitch).max().unwrap();
    let low = m.iter().map(|t| t.pitch).min().unwrap();
    let peak = m.iter().find(|t| t.pitch == top).unwrap().at as f32 / 128.0;
    let peaks = m.iter().filter(|t| t.pitch == top).count() as f32;
    let onsets: Vec<u32> = m.iter().map(|t| t.at).collect();
    let pushed = onsets.iter().filter(|a| *a % 4 != 0 && !onsets.contains(&((*a / 4 + 1) * 4))).count() as f32 / n;
    let tense = m.iter().filter(|t| (t.at % 8 == 0 || t.len >= 4) && !h.at(t.at).has(t.pitch)).count() as f32;
    let turned = leaps.windows(2).filter(|w| w[0].abs() >= 5).count() as f32;
    let back = leaps.windows(2).filter(|w| w[0].abs() >= 5 && w[0] * w[1] < 0).count() as f32;
    let wild = leaps.iter().filter(|i| i.abs() == 6 || i.abs() > 9).count() as f32;
    let sung = m.iter().map(|t| t.len).sum::<u32>() as f32 / 128.0;
    let last = m[m.len() - 1];
    let mid = m.iter().rev().find(|t| t.at < 64).unwrap();
    let scale = |p: i32| (p - h.tonic).rem_euclid(12);
    let mut v = 0.0;
    v += 2.0 * near(share(1, 2), 0.44, 0.10);
    v += 1.5 * near(share(0, 0), 0.13, 0.08);
    v += 1.0 * near(share(5, 12), 0.12, 0.06);
    v += 1.5 * near((top - low) as f32, s.span, 2.5);
    v += 1.5 * near(peak, 0.6, 0.22) + near(peaks, 1.5, 1.0);
    v += 2.0 * near(pushed, s.push, 0.08);
    v += 1.5 * near(n / 8.0, s.dense, 0.9);
    v += 1.5 * near(tense, 4.0, 1.5);
    v += 1.0 * near(sung, 0.74, 0.1);
    v += if turned > 0.0 { near(back / turned, 0.8, 0.3) } else { 0.0 } - 1.5 * wild;
    // 앞 네 마디는 열린 채, 뒤 네 마디는 닫힌 채 끝난다.
    v += if [0, 3, 4].contains(&scale(last.pitch)) { 1.5 } else if scale(last.pitch) == 7 { 0.7 } else { 0.0 };
    v += if scale(mid.pitch) != 0 { 1.0 } else { 0.0 };
    v
}

/// 많이 만들어 가장 나은 것을 고른다. 동기를 주면 그 동기로만 만든다.
fn melody(d: &mut Dice, s: &Style, h: &Harmony, given: Option<Theme>, tries: usize) -> (Vec<Tone>, Theme) {
    let mut best: Option<(f32, Vec<Tone>, Theme)> = None;
    for k in 0..tries {
        let t = match &given {
            Some(t) => Theme { motifs: t.motifs.clone(), form: (t.form + k) % s.forms.len() },
            None => theme(d, s),
        };
        let m = sing(d, s, h, &t);
        let v = worth(&m, s, h);
        if best.as_ref().is_none_or(|b| v > b.0) {
            best = Some((v, m, t));
        }
    }
    let (_, m, t) = best.unwrap();
    (m, t)
}

/// 쉼 자리에 코드 음으로 짧게 받는 가락.
fn answer(d: &mut Dice, h: &Harmony, lead: &[Tone], low: i32) -> Vec<Tone> {
    let mut out = Vec::new();
    for b in 0..8u32 {
        let end = lead.iter().filter(|t| t.at / 16 == b).map(|t| t.at + t.len).max().unwrap_or(b * 16).max(b * 16);
        let end = end.div_ceil(2) * 2;
        let room = ((b + 1) * 16).saturating_sub(end);
        if room < 4 || (b % 2 == 0 && room < 8) {
            continue;
        }
        let chord = h.at(end);
        let mut tones: Vec<i32> = (low..low + 13).filter(|p| chord.tones.contains(&p.rem_euclid(12))).collect();
        if d.yes(0.5) {
            tones.reverse();
        }
        let from = d.below(tones.len().saturating_sub(2).max(1));
        let mut at = end;
        for p in tones.iter().skip(from).take(if room >= 8 { 3 } else { 2 }) {
            let len = if room >= 8 { 2 } else { room / 2 };
            if (at..at + len).all(|a| h.rough(a, *p) == 0) {
                out.push(Tone { at, len, pitch: *p });
            }
            at += len;
        }
    }
    out
}

/// 가락을 악보의 마디로 적는다.
/// `mark`가 `v`면 노래처럼: 박 사이의 짧은 음은 여리고, 가까운 음은 더 자주 잇는다.
fn written(m: &[Tone], bars: u32, mark: &str, slur: bool) -> String {
    let sung = mark == "v";
    let mark = if sung { "" } else { mark };
    let mut out = Vec::new();
    for b in 0..bars {
        let mut words = Vec::new();
        let mut at = b * 16;
        let here: Vec<&Tone> = m.iter().filter(|t| t.at / 16 == b).collect();
        for (k, t) in here.iter().enumerate() {
            if t.at > at {
                words.push(format!("-:{}", t.at - at));
            }
            let loud = match () {
                _ if sung && t.at % 4 != 0 && t.len <= 2 => "?",
                _ if sung && t.len >= 6 && t.at % 32 >= 8 => "!",
                _ if t.at % 16 == 0 && !mark.contains('?') => "!",
                _ => "",
            };
            // 짧은 걸음은 가끔 이어 부른다.
            let join = slur && k + 1 < here.len() && here[k + 1].at == t.at + t.len && (here[k + 1].pitch - t.pitch).abs() <= 2 && here[k + 1].pitch != t.pitch && (t.at % 16 == 8 || (sung && t.at % 8 == 4));
            words.push(format!("{}:{}{mark}{loud}{}", pitch_name(t.pitch), t.len, if join { "~" } else { "" }));
            at = t.at + t.len;
        }
        if here.is_empty() {
            out.push("-".to_string());
            continue;
        }
        if at < (b + 1) * 16 {
            words.push(format!("-:{}", (b + 1) * 16 - at));
        }
        out.push(words.join(" "));
    }
    out.join(" | ")
}

// ───────────── 편곡과 믹싱 ─────────────

struct Inst {
    name: &'static str,
    /// `layer`면 원래 악기.
    of: Option<&'static str>,
    def: String,
    /// 믹싱의 목표: 마스터 앞에서 잰 이 파트의 음량(LUFS).
    want: f64,
    gain: f64,
}

fn inst(name: &'static str, def: String, want: f64) -> Inst {
    Inst { name, of: None, def, want, gain: -10.0 }
}

/// 소수 한 자리. `-0.0`은 `0.0`으로 적어 접었다 펴도 같은 글이 되게 한다.
fn tenth(x: f64) -> String {
    let t = format!("{x:.1}");
    if t == "-0.0" { "0.0".to_string() } else { t }
}

struct Song {
    head: String,
    insts: Vec<Inst>,
    /// lfo·arp·gator 줄.
    moves: String,
    body: String,
    /// 마스터가 닮을 색: 같은 장르의 곡들에서 잰 다섯 대역의 크기(dB, `desk::EDGES`).
    aim: Option<[f64; 5]>,
    tone: [f64; 5],
}

impl Song {
    fn text(&self) -> String {
        let mut out = self.head.clone();
        if self.aim.is_some() {
            let t: Vec<String> = self.tone.iter().map(|x| tenth(*x)).collect();
            out.push_str(&format!("tone {}\n", t.join(" ")));
        }
        out.push('\n');
        for i in &self.insts {
            let word = match i.of {
                Some(of) => format!("layer {} of {}:", i.name, of),
                None => format!("inst  {}:", i.name),
            };
            out.push_str(&format!("{word:<22} {} gain={}\n", i.def, tenth(i.gain)));
        }
        out.push_str(&self.moves);
        out.push_str(&self.body);
        out
    }

    /// 대표되는 대목만 연주해 파트마다 음량을 재고 목표에 맞춘다. 음색이나 음 수가 달라져도 균형이 같다.
    fn mix(&mut self) -> Result<(), String> {
        // 이득은 파트의 맨 끝에 곱하므로 한 번 재면 맞는다. 앞 소리에 비켜 주는(`give`) 파트는 앞 소리를 맞춘 뒤에 잰다.
        for giving in [false, true] {
            let score = Score::parse(&self.text())?;
            let which: Vec<bool> = score.parts.iter().map(|p| (p.patch.give > 0.0) == giving).collect();
            if !which.contains(&true) {
                continue;
            }
            for (i, l) in self.insts.iter_mut().zip(Player::balance(&score, &which)) {
                if l > -80.0 {
                    i.gain = (i.gain + i.want - l).clamp(-45.0, 14.0);
                }
            }
        }
        let Some(aim) = self.aim else { return Ok(()) };
        let raw = Player::raw(&Score::parse(&self.text())?);
        for _ in 0..3 {
            let mut color = Spectrum::new();
            Player::finish(&Score::parse(&self.text())?, &raw, |f| color.feed(f));
            self.lean(&aim, &color.bands());
        }
        Ok(())
    }

    /// 마스터 EQ를 장르의 색 쪽으로 옮긴다. 곡마다 다른 색을 지우지 않게 모자란 만큼의 7할만, 4 dB까지.
    fn lean(&mut self, aim: &[f64; 5], now: &[f64; 5]) {
        let mut want = [0.0; 5];
        for b in 0..5 {
            // 지금 소리에서 이미 준 이득을 빼면 EQ 전의 소리다.
            want[b] = 0.7 * (aim[b] - (now[b] - self.tone[b]));
        }
        // 모두 함께 오르내리는 것은 음량이지 색이 아니다.
        let all = want.iter().sum::<f64>() / 5.0;
        for b in 0..5 {
            self.tone[b] = (want[b] - all).clamp(-4.0, 4.0);
        }
    }
}

/// 파트마다 마스터 앞에서 잰 음량(LUFS).
pub fn levels(score: &Score) -> Vec<f64> {
    let mut p = Player::new(score);
    p.meter();
    p.parts_only();
    let mut buf = [0.0; 2 * BLOCK];
    while !p.finished() {
        p.render(&mut buf);
    }
    (0..score.parts.len()).map(|i| p.meter_of(i).map_or(-99.0, |m| m.integrated())).collect()
}

fn repeat(bars: &[String]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for (i, b) in bars.iter().enumerate() {
        out.push(if i > 0 && bars[i - 1] == *b { "%" } else { b });
    }
    out.join(" | ")
}

fn grid(cells: &[char]) -> String {
    cells.iter().collect()
}

/// 로파이의 노래: 두 마디 말하고 끝을 비운다. 첫 박을 비우고 들어오는 일이 많다.
const LAZY: hook::Voice = hook::Voice {
    say: &[("....x-x-x----x--", 2.0), ("..x-x-x---x-x---", 2.0), ("x--x--x---x-....", 1.5), ("x-----x-x-x-----", 1.5), ("....x--x--x-x---", 1.5), ("x---x--x-----x--", 1.5), ("..x---x-x---x---", 1.0)],
    breathe: &[("x-----x-........", 2.0), ("x---x-----......", 2.0), ("..x-x-----......", 1.5), ("x-------........", 1.5), ("x--x--x-----....", 1.0)],
    close: &[("x-------........", 1.5), ("x--x--x-----....", 1.5), ("x---x-------....", 1.0)],
    low: 67,
    high: 85,
    jump: &[(2, 1.0), (3, 2.0), (4, 2.0), (5, 0.7)],
    stay: 1.3,
    fresh: 0.35,
};

/// 로파이가 도는 네 마디. 으뜸음에서 잰 반음과 화음 종류, 한 마디에 하나나 둘.
type Turn = [&'static [(i32, &'static str)]; 4];
const TURNS: &[(Turn, f32)] = &[
    ([&[(5, "maj9")], &[(4, "m7")], &[(2, "m9")], &[(0, "maj9")]], 2.0),
    ([&[(2, "m9")], &[(7, "13")], &[(0, "maj9")], &[(9, "7b9")]], 2.0),
    ([&[(0, "maj9")], &[(0, "maj9")], &[(5, "m9")], &[(10, "13")]], 1.5),
    ([&[(5, "maj9")], &[(5, "m6")], &[(4, "m7")], &[(9, "m9")]], 1.5),
    ([&[(9, "m9")], &[(2, "m9")], &[(9, "m9")], &[(4, "m7")]], 1.5),
    ([&[(9, "m9")], &[(7, "9sus4")], &[(5, "maj9")], &[(5, "maj9"), (7, "9sus4")]], 1.5),
    ([&[(5, "maj9"), (4, "m7")], &[(2, "m9"), (0, "maj9")], &[(5, "maj9"), (4, "m7")], &[(2, "m9"), (7, "9sus4")]], 1.5),
    ([&[(0, "maj9")], &[(9, "m9")], &[(2, "m9")], &[(7, "9sus4")]], 1.0),
    ([&[(0, "maj9"), (4, "m7")], &[(5, "maj9")], &[(2, "m9")], &[(5, "m6"), (7, "9sus4")]], 1.0),
];

/// 걷는 진행이거나, 적어 둔 네 마디 고리. 고리는 둘째 바퀴의 끝을 바꾼다.
fn mellow(d: &mut Dice) -> Harmony {
    if d.yes(0.35) {
        return jazz(d);
    }
    let tonic = d.below(12) as i32;
    circled(d, tonic, None)
}

fn circled(d: &mut Dice, tonic: i32, not: Option<&Bar>) -> Harmony {
    loop {
        let t = d.pick(TURNS);
        let bar = |b: usize| -> Bar { t[b].iter().map(|(r, k)| (name(tonic + r, k), 16 / t[b].len() as u32)).collect() };
        let mut bars: Vec<Bar> = (0..8).map(|b| bar(b % 4)).collect();
        if not == Some(&bars[0]) {
            continue;
        }
        if t[3].len() == 1 {
            // 돌아가는 마디를 둘로 나눠 처음으로 끌어당긴다.
            let (home, kind) = t[0][0];
            let pull = if !kind.starts_with("maj") {
                (7, if d.yes(0.5) { "7b9" } else { "9sus4" })
            } else if d.yes(0.65) {
                (7, if d.yes(0.6) { "9sus4" } else { "13" })
            } else {
                (1, "maj7")
            };
            bars[7] = vec![(bars[7][0].0.clone(), 8), (name(tonic + home + pull.0, pull.1), 8)];
        }
        return Harmony { slots: voice(&bars, [62, 62, 0], true, 34), tonic, minor: false, bars };
    }
}

/// 반주의 손: `*` 다 함께, `L` 아래 두 음, `U` 나머지 윗음. 화음을 굴려 치거나 나눠 친다.
fn comped(slots: &[Slot], bars: &[String]) -> String {
    let mut out = Vec::new();
    for (b, bar) in bars.iter().enumerate() {
        let mut at = b as u32 * 16;
        let mut words = Vec::new();
        for word in bar.split_whitespace() {
            let (body, len) = word.split_once(':').unwrap();
            let all = &slots.iter().rev().find(|s| s.at <= at).unwrap().keys;
            let low = 2.min(all.len());
            let part = match body {
                "L" => &all[..low],
                "U" if all.len() > 2 => &all[low..],
                "-" => &all[..0],
                _ => &all[..],
            };
            let what = if part.is_empty() { "-".to_string() } else { format!("[{}]", part.iter().map(|p| pitch_name(*p)).collect::<Vec<_>>().join(" ")) };
            words.push(if part.is_empty() { format!("-:{}", len.trim_end_matches(['?', '!'])) } else { format!("{what}:{len}") });
            at += len.trim_end_matches(['?', '!']).parse::<u32>().unwrap();
        }
        out.push(words.join(" "));
    }
    repeat(&out)
}

/// 베이스: 화음마다 근음에서 시작해 5음이나 옥타브를 지나고, 끝에서 다음 근음으로 걸어 들어간다.
fn strolled(slots: &[Slot], bars: u32, ways: &[&str]) -> String {
    let mut out = vec![Vec::new(); bars as usize];
    let here: Vec<&Slot> = slots.iter().filter(|s| s.at < bars * 16).collect();
    for (i, s) in here.iter().enumerate() {
        let next = here[(i + 1) % here.len()].bass;
        let clean = |p: i32| s.keys.iter().chain(&s.pad).all(|q| !rubs(p, *q));
        // 5음이 화음에 없으면 근음으로 버틴다.
        let fifth = if s.bass + 7 <= 48 { s.bass + 7 } else { s.bass - 5 };
        let fifth = if s.chord.has(fifth) && clean(fifth) { fifth } else { s.bass };
        let step = [next - 2, next + 2, next - 1, next + 1, next - 5, next + 7]
            .into_iter()
            .find(|p| (33..=50).contains(p) && *p != s.bass && clean(*p) && s.chord.tones.iter().all(|t| (p - t).rem_euclid(12) != 1))
            .unwrap_or(fifth);
        let way = if s.len == 8 { "N:5 -:1 G:2?" } else { ways[(s.at / 16) as usize % ways.len()] };
        let line = way
            .split(' ')
            .map(|w| {
                let (k, len) = w.split_once(':').unwrap();
                match k {
                    "N" => format!("{}:{len}", pitch_name(s.bass)),
                    "F" => format!("{}:{len}", pitch_name(fifth)),
                    "U" => format!("{}:{len}", pitch_name(s.bass + 12)),
                    "G" => format!("{}:{len}", pitch_name(step)),
                    _ => w.to_string(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        out[(s.at / 16) as usize].push(line);
    }
    repeat(&out.iter().map(|b| b.join(" ")).collect::<Vec<_>>())
}

/// 다시 부르는 가락의 앞 네 마디: 뼈대는 그대로 두고 긴 음의 끝을 다음 음으로 가는 화음 음으로 꾸민다.
fn dressed(d: &mut Dice, h: &Harmony, m: &[Tone]) -> Vec<Tone> {
    let mut out = Vec::new();
    for (k, t) in m.iter().enumerate() {
        let next = m.get(k + 1).filter(|n| t.at < 64 && t.len >= 4 && n.at <= t.at + t.len + 2);
        let at = t.at + t.len - 2.min(t.len);
        let turn = next.and_then(|n| {
            let chord = h.at(at);
            (t.pitch.min(n.pitch) - 1..=t.pitch.max(n.pitch) + 4)
                .filter(|p| *p != t.pitch && *p != n.pitch && *p <= 86 && (p - n.pitch).abs() <= 5 && (p - t.pitch).abs() <= 5)
                .filter(|p| chord.tones.contains(&p.rem_euclid(12)) && h.rough(at, *p) == 0)
                .min_by_key(|p| (p - n.pitch).abs())
        });
        match turn {
            Some(p) if d.yes(0.7) => {
                out.push(Tone { at: t.at, len: t.len - 2, pitch: t.pitch });
                out.push(Tone { at, len: 2, pitch: p });
            }
            _ => out.push(*t),
        }
    }
    out
}

/// 뒤에 들어오는 현: 화음마다 한 음씩 가장 가까운 데로 옮겨 가고, 다섯째 마디부터 아래 음이 하나 붙는다.
fn bowed(h: &Harmony, lead: &[Tone]) -> String {
    let mut out = vec![Vec::new(); 8];
    let mut last = 71;
    for s in &h.slots {
        let sung = |p: i32| lead.iter().filter(|t| t.at < s.at + s.len && t.at + t.len > s.at && (rubs(p, t.pitch) || p == t.pitch)).count() as i32;
        let free = |p: &i32| s.chord.tones.contains(&p.rem_euclid(12)) && s.keys.iter().chain(&s.pad).all(|q| !rubs(*p, *q));
        let top = (66..=78).filter(free).min_by_key(|p| (p - last).abs() + 4 * sung(*p));
        let Some(top) = top else {
            out[(s.at / 16) as usize].push(format!("-:{}", s.len));
            continue;
        };
        last = top;
        let under = (top - 9..=top - 3).rev().filter(free).min_by_key(|p| 4 * sung(*p));
        let body = match under {
            Some(u) if s.at >= 64 => format!("[{} {}]", pitch_name(u), pitch_name(top)),
            _ => pitch_name(top),
        };
        // 한 마디 안에서 같은 음이면 활을 바꾸지 않는다.
        let bar = &mut out[(s.at / 16) as usize];
        if s.len == 8 && bar.last() == Some(&format!("{body}:8")) {
            *bar = vec![format!("{body}:16")];
        } else {
            bar.push(format!("{body}:{}", s.len));
        }
    }
    repeat(&out.iter().map(|b| b.join(" ")).collect::<Vec<_>>())
}

/// 드럼의 얼굴: 킥 두 마디, 하이햇 두 마디.
const FEELS: &[(([&str; 2], [&str; 2]), f32)] = &[
    ((["x......x..x.....", "x......x..x....o"], ["x.o.x.o.x.o.x.oo", "x.o.x.oox.o.x.o."]), 2.0),
    ((["x.....x.........", "x.....x...x....."], ["x.o.x.o.x.o.x.o.", "x.o.x.o.x.oox.o."]), 1.5),
    ((["x..x......x.....", "x..x......x..o.."], ["x.o.x.o.x.o.x.o.", "x.oox.o.x.o.x.oo"]), 1.5),
    ((["x.......x..x....", "x......xx......."], ["o.x.o.x.o.x.o.x.", "o.x.o.x.o.x.o.xo"]), 1.5),
    ((["x.........x.....", "x..o......x....."], ["x..ox..ox..ox..o", "x..ox..ox..ox.o."]), 1.2),
    ((["x......x........", "x......x..x..x.."], ["x...x..ox...x...", "x...x...x..ox.o."]), 1.2),
    ((["x.x.......x.....", "x.x....x..x....."], ["x.o.x.o.x.o.x.o.", "x.o.x.o.x.o....."]), 1.0),
];

fn lofi(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let h = mellow(g);
    // 다리는 같은 조에서 다른 화음으로 떠난다.
    let away = circled(g, h.tonic, Some(&h.bars[0]));

    let f = &mut Dice::new(seed("form"), 5);
    let play = f.pick(&[
        ("intro groove tune break again outro", 1.5),
        ("intro tune groove break again outro", 1.5),
        ("intro tune bridge again outro", 1.5),
        ("groove tune bridge groove again outro", 1.2),
        ("break tune groove again outro", 1.2),
        ("intro groove tune bridge again outro", 1.2),
        ("tune break groove again outro", 1.0),
    ]);
    // 구간의 마지막 마디에서 드럼이 숨 쉬는 법.
    let rest = f.below(4);
    let long = f.yes(0.5);

    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let style = Style {
        lengths: &[(1, 0.7), (2, 5.0), (3, 2.6), (4, 2.0), (6, 1.0)],
        lead: &[(0, 4.0), (2, 2.0), (4, 1.5), (3, 0.7)],
        rest: &[(0, 1.5), (2, 2.0), (4, 2.0), (6, 1.0)],
        low: 67,
        high: 86,
        dense: d.between(3.2, 4.5),
        push: 0.22,
        span: 12.5,
        forms: FORMS,
    };
    let (one, two) = if d.yes(0.6) {
        // 다시 부를 때는 앞 네 마디를 그대로 두고 뒤를 새로 잇는다. 잇는 데서 멀리 뛰지 않는 것을 고른다.
        let one = hook::hook(d, &LAZY, &h);
        let end = one.iter().rev().find(|t| t.at < 64).map_or(74, |t| t.pitch);
        let more: Vec<Vec<Tone>> = (0..4).map(|_| hook::hook(d, &LAZY, &h)).collect();
        let far = |m: &Vec<Tone>| m.iter().find(|t| t.at >= 64).map_or(99, |t| (t.pitch - end).abs());
        let more = more.iter().min_by_key(|m| far(m)).unwrap();
        let two = one.iter().filter(|t| t.at < 64).chain(more.iter().filter(|t| t.at >= 64)).copied().collect();
        (one, two)
    } else {
        let (one, t) = melody(d, &style, &h, None, 500);
        let (two, _) = melody(d, &style, &h, Some(t), 120);
        (one, two)
    };
    let two = dressed(d, &h, &two);
    let (reply, reply2) = (answer(d, &h, &one, 69), answer(d, &h, &two, 69));
    let hook: Vec<Tone> = one.iter().filter(|x| x.at / 16 % 2 == 0).copied().collect();
    let drift: Vec<Tone> = answer(d, &away, &[], 69).into_iter().filter(|t| t.at / 16 % 2 == 1).collect();

    let r = &mut Dice::new(seed("rhythm"), 3);
    let halves: [&[(&str, f32)]; 2] = [
        &[("*:8", 1.0), ("*:6 *:2?", 2.5), ("*:6 -:2", 2.0), ("*:3 -:3 *:2?", 1.5), ("L:2 U:4 -:2", 1.5), ("L:3? U:5", 1.0), ("*:3 U:3? -:2", 1.2)],
        &[("*:8", 1.5), ("*:2? *:6?", 2.0), ("-:2 *:6", 2.0), ("*:6 *:2?", 1.5), ("L:2? U:6?", 1.2), ("*:3? -:1 U:4?", 1.0), ("-:4 U:4?", 1.0), ("-:3 *:5?", 2.0), ("*:3? *:5?", 1.5)],
    ];
    let comp: Vec<(&str, &str)> = (0..3).map(|_| (r.pick(halves[0]), r.pick(halves[1]))).collect();
    // 두 마디씩 같다가 넷째 마디에서 손이 달라진다. 코드가 마디 가운데서 바뀌면 거기서 새로 짚는다.
    let hand = |h: &Harmony, bars: u32| -> Vec<String> {
        (0..bars as usize)
            .map(|b| {
                let (a, z) = comp[[0, 1, 0, 2][b % 4]];
                format!("{a} {}", if h.splits(b) && !z.starts_with('*') { "*:8" } else { z })
            })
            .collect()
    };
    let held = |h: &Harmony, bars: u32| repeat(&(0..bars as usize).map(|b| if h.splits(b) { "*:8 *:8".to_string() } else { "*:16".to_string() }).collect::<Vec<_>>());
    let ways: [&str; 4] = r.pick(&[
        (["N:5 -:1 N:2 U:3? -:1 N:4", "N:6 -:2 N:6 -:1 G:1?", "N:5 -:1 N:2 U:3? -:1 N:4", "N:7 -:1 F:4 G:4?"], 2.0),
        (["N:6 -:2 F:4 N:4", "N:7 -:1 N:6 -:1 G:1?", "N:6 -:2 F:4 N:4", "N:6 -:2 F:4 G:4?"], 1.5),
        (["N:11 -:1 F:2? N:2", "N:12 -:3 G:1?", "N:10 -:2 F:2? N:2", "N:8 F:4 G:4?"], 1.5),
        (["N:5 -:1 N:5 -:1 F:4", "N:5 -:1 N:5 -:1 U:2? G:2?", "N:5 -:1 N:5 -:1 F:4", "N:5 -:1 N:5 -:1 G:4?"], 1.5),
        (["N:4 F:4 U:4? F:4", "N:8 F:4 G:4?", "N:4 F:4 U:4? F:4", "N:6 -:2 N:4 G:4?"], 1.0),
    ]);
    let (kick, hat) = r.pick(FEELS);
    // 얼굴은 표에서, 잔 표정은 우연에서. 스윙은 홀수 칸만 늦추니, 거기에 여린 소리가 있어야 들린다.
    let mut spice = |bar: &str, spots: &[usize], p: f32| {
        let mut c: Vec<char> = bar.chars().collect();
        for at in spots {
            if c[*at] == '.' && r.yes(p) {
                c[*at] = 'o';
            }
        }
        grid(&c)
    };
    let feel = ([kick[0].to_string(), spice(kick[1], &[7, 15], 0.5)], [spice(hat[0], &[3, 7, 11, 15], 0.35), spice(hat[1], &[3, 7, 11, 15], 0.45)]);
    let mut back: Vec<char> = "....x.......x...".chars().collect();
    let plain = grid(&back);
    for at in [7, 9, 15] {
        if r.yes(0.45) {
            back[at] = 'o';
        }
    }
    let ghost = grid(&back);
    let click = r.pick(&[("..........o.....", 1.5), ("......o.........", 1.0), ("...........o..o.", 1.0), ("-", 1.5)]);
    // 마지막 마디: 반 마디 멈추기, 넷째 박만 비우기, 킥 빼기, 림으로 받기. 스네어는 굴리지 않는다.
    let kicks = |bars: usize| {
        let mut all: Vec<String> = (0..bars).map(|b| feel.0[(b % 4 == 3) as usize].to_string()).collect();
        all[bars - 1] = match rest {
            0 => format!("{}........", &feel.0[0][..8]),
            2 => "................".to_string(),
            _ => format!("{}....", &feel.0[1][..12]),
        };
        repeat(&all)
    };
    let snares = |bars: usize| {
        let mut all: Vec<String> = (0..bars).map(|b| match b % 4 { 3 => ghost.clone(), 1 => "....x..o....x...".to_string(), _ => plain.clone() }).collect();
        if rest == 0 {
            all[bars - 1] = "....x...........".to_string();
        }
        repeat(&all)
    };
    let hats = |bars: usize, full: bool| {
        let mut all: Vec<String> = (0..bars)
            .map(|b| {
                let mut c: Vec<char> = feel.1[b % 2].chars().collect();
                if full {
                    // 돌아온 구간은 빈 16분을 여리게 채운다.
                    for at in [7, 15] {
                        if c[at] == '.' {
                            c[at] = 'o';
                        }
                    }
                }
                grid(&c)
            })
            .collect();
        let keep = if rest == 0 || rest == 3 { 8 } else { 12 };
        all[bars - 1] = format!("{}{}", &all[bars - 1][..keep], ".".repeat(16 - keep));
        repeat(&all)
    };
    let rims = |bars: usize| {
        let all: Vec<String> = (0..bars).map(|b| if b + 1 == bars && rest == 3 { "..........o.o.o.".to_string() } else if b % 2 == 1 { click.to_string() } else { "-".to_string() }).collect();
        repeat(&all)
    };

    let s = &mut Dice::new(seed("sound"), 4);
    let tempo = s.between(70.0, 84.0) as u32;
    let lead = s.pick(&[("flute pan=-0.12", 4.0), ("vibes pan=-0.12 d=1.8", 2.0), ("felt pan=-0.12 cut=2000 rev=0.28", 3.0), ("nylon pan=-0.12 cut=1700 a=0.006 rev=0.32", 1.5)]);
    let second = if lead.starts_with("vibes") { "felt pan=0.18" } else { "vibes pan=0.18" };
    let extra = if s.yes(0.4) { " pha=0.35 phat=64 phaf=0.3" } else { "" };
    let insts = vec![
        inst("keys", format!("rhodes{extra}"), -15.9),
        inst("bells", second.to_string(), -20.0),
        inst("lead", lead.to_string(), -16.3),
        inst("pad", format!("pad center=62 cut={} bare=1", s.between(700.0, 1100.0) as u32), -24.2),
        inst("strings", "strings cut=1500 env=0 a=0.4 d=1 r=0.9 vib=9 det=9".to_string(), -25.5),
        inst("bass", "round".to_string(), -18.1),
        inst("kick", "thud".to_string(), -18.6),
        inst("snare", "dust".to_string(), -22.5),
        inst("hat", "tick cut=5000 late=4 loose=2".to_string(), -37.1),
        inst("shaker", "shaker cut=4500".to_string(), -49.5),
        inst("rim", "rim pan=0.25".to_string(), -40.0),
        // 쉬어 가는 구간의 낡은 라디오 같은 건반과, 구간의 마지막에 한 번만 멀리 울리는 스네어.
        inst("radio", format!("rhodes{extra} hp=420 cut=1500"), -20.5),
        inst("far", "dust rev=0.7".to_string(), -29.0),
    ];
    let title = title(s, &["Dawn", "After Rain", "After Last Train", "Winter", "Late", "Sleepy", "Cloudy", "Lights Out"], &["Windowsill", "Rooftop", "Alley", "Vending Machine", "Bus Stop", "Desk", "Hallway", "Corner Store"]);
    let head = format!(
        "title {title}\ntempo {tempo}\nloudness -16\nswing {}\ntape {:.2}\nvinyl {:.2}\nspace {:.1}\n",
        s.between(56.0, 62.0) as u32,
        s.between(0.3, 0.5),
        s.between(0.3, 0.55),
        s.between(1.4, 2.0)
    );
    let (first, all) = (Harmony::text(&h.bars[..4]), Harmony::text(&h.bars));
    let keys = |h: &Harmony, bars: u32| comped(&h.slots, &hand(h, bars));
    let pads = |h: &Harmony, bars: u32| filled(&held(h, bars), &h.slots, |s| &s.pad);
    let mut body = format!("\n[intro 4]\nchords: {first}\nkeys: {}\nbells: {}\nrim: - | - | - | ............o.o.\n", keys(&h, 4), written(&hook, 4, "?", false));
    body += &format!(
        "\n[groove 8]\nchords: {all}\nkeys: {}\npad: {}\nbass: {}\nkick: {}\nsnare: {}\nhat: {}\nrim: {}\nbells: {}\n",
        keys(&h, 8), pads(&h, 8), strolled(&h.slots, 8, &ways), kicks(8), snares(8), hats(8, false), rims(8), written(&hook, 8, "?", false)
    );
    for (n, m, reply) in [("tune", &one, &reply), ("again", &two, &reply2)] {
        let full = n == "again";
        body += &format!(
            "\n[{n} 8]\nchords: {all}\nkeys: {}\npad: {}\nbass: {}\nkick: {}\nsnare: {}\nhat: {}\nshaker: {}\nlead: {}\nbells: {}\n",
            keys(&h, 8), pads(&h, 8), strolled(&h.slots, 8, &ways), kicks(8), snares(8), hats(8, full),
            repeat(&(0..8).map(|b| if full || b >= 4 { "o.o.o.o.o.o.o.o.".to_string() } else { "-".to_string() }).collect::<Vec<_>>()),
            written(m, 8, "v", true), written(reply, 8, "?", false)
        );
        if full {
            body += &format!("rim: {}\nstrings: {}\n", rims(8), bowed(&h, &two));
        } else {
            body += "far: - | - | - | - | - | - | - | ............x...\n";
        }
    }
    // 다리: 베이스는 길게, 드럼은 성기게. 가락은 쉬고 받는 악기만 멀리서 말한다.
    let n = if long { 8 } else { 4 };
    let easy = repeat(&(0..n).map(|b| if b + 1 == n { "x...............".to_string() } else { "x.........o.....".to_string() }).collect::<Vec<_>>());
    body += &format!(
        "\n[bridge {n}]\nchords: {}\nkeys: {}\npad: {}\nbass: {}\nkick: {easy}\nsnare: {}\nhat: {}\nbells: {}\n",
        Harmony::text(&away.bars[..n]), keys(&away, n as u32), pads(&away, n as u32), strolled(&away.slots, n as u32, &["N:12 -:4", "N:12 G:4?"]),
        repeat(&vec!["............x...".to_string(); n]), repeat(&vec!["x...x...x...x...".to_string(); n]), written(&drift, n as u32, "?", false)
    );
    body += &format!("\n[break 4]\nchords: {first}\nradio: {}\nbells: {}\n", keys(&h, 4), written(&hook, 4, "?", false));
    let mut close: Vec<Bar> = h.bars[..3].to_vec();
    close.push(vec![(name(h.tonic, "maj9"), 16)]);
    let end = Harmony { slots: voice(&close, [62, 62, 0], true, 34), tonic: h.tonic, minor: false, bars: close };
    let mut last = (0..3).map(|b| hand(&h, 4)[b].clone()).collect::<Vec<_>>();
    last.push("*:16?".to_string());
    body += &format!("\n[outro 4]\nchords: {}\nkeys: {}\nbass: {} | {}:16?\n", Harmony::text(&end.bars), comped(&end.slots, &last), strolled(&end.slots, 3, &ways), pitch_name(end.slots[end.slots.len() - 1].bass));
    body += &format!("\nplay {play}\n");
    Song { head, insts, moves: String::new(), body, aim: None, tone: [0.0; 5] }
}

fn title(d: &mut Dice, a: &[&str], b: &[&str]) -> String {
    format!("{} {}", a[d.below(a.len())], b[d.below(b.len())])
}

fn arrange(genre: &str, of: &dyn Fn(&str) -> u32, salt: u32) -> Option<Song> {
    Some(match genre {
        "lofi" => lofi(of, salt),
        "dubstep" => wub::dubstep(of, salt),
        "trap" => street::trap(of, salt),
        "futurebass" => idol::futurebass(of, salt),
        "dnb" => street::dnb(of, salt),
        "techno" => club::techno(of, salt),
        "trance" => club::trance(of, salt),
        "house" => night::house(of, salt),
        "electronica" => film::electronica(of, salt),
        "aria" => aria::aria(of, salt),
        "twostep" => film::twostep(of, salt),
        "synthwave" => night::synthwave(of, salt),
        "eurobeat" => rave::eurobeat(of, salt),
        "hardcore" => rave::hardcore(of, salt),
        "ambient" => still::ambient(of, salt),
        "chiptune" => chip::chiptune(of, salt),
        "vocaloid" => idol::vocaloid(of, salt),
        _ => return None,
    })
}

/// 첫 줄의 `# jd make 장르 씨앗 갈래=씨앗`을 읽는다.
fn asked(src: &str) -> Option<(String, u32, Vec<(String, u32)>)> {
    let mut words = src.lines().next()?.strip_prefix("# jd make ")?.split_whitespace();
    let (genre, seed) = (words.next()?.to_string(), words.next()?.parse().ok()?);
    let knobs = words.map(|w| w.split_once('=').and_then(|(k, v)| Some((k.to_string(), v.parse().ok()?)))).collect::<Option<Vec<_>>>()?;
    Some((genre, seed, knobs))
}

/// 점검을 통과하는 첫 초안.
fn drafted(genre: &str, of: &dyn Fn(&str) -> u32) -> Result<(Song, Score), String> {
    let mut left = String::new();
    for salt in 0..40 {
        let song = arrange(genre, of, salt).ok_or_else(|| format!("unknown genre {genre:?}. Available: {}", GENRES.iter().map(|g| g.0).collect::<Vec<_>>().join(" ")))?;
        let score = Score::parse(&song.text()).map_err(|e| format!("the generated score does not parse: {e}\n{}", song.text()))?;
        match lint::notes(&score).iter().find(|f| f.wrong) {
            Some(f) => left = f.text.clone(),
            None => return Ok((song, score)),
        }
    }
    Err(format!("still not clean after 40 drafts: {left}"))
}

/// 지은 곡에서 한두 갈래만 새 씨앗으로 다시 짓는다. 그대로인 악기는 앞 곡의 균형을 물려받아 몇 배 빠르다.
/// 바꾼 코드(`swap`)와, 음이 그대로인 파트에 손으로 고친 음(`edit`)은 남는다.
pub fn again(old: &str, change: &[(String, u32)]) -> Result<String, String> {
    let (genre, seed, was) = asked(old).ok_or("only a generated song can be made again")?;
    if let Some((k, _)) = change.iter().find(|(k, _)| !KNOBS.contains(&k.as_str())) {
        return Err(format!("unknown knob {k:?}. Available: {}", KNOBS.join(" ")));
    }
    let find = |all: &[(String, u32)], k: &str| all.iter().find(|x| x.0 == k).map(|x| x.1);
    let before = |k: &str| find(&was, k).unwrap_or(seed);
    let after = |k: &str| find(change, k).unwrap_or(before(k));
    let turned = |k: &str| before(k) != after(k);
    let (first, one) = drafted(&genre, &before)?;
    let (mut song, two) = drafted(&genre, &after)?;
    // 앞 곡의 글에서 이득과 마스터 색을 읽는다.
    let gain_of = |name: &str| -> Option<f64> {
        let line = old.lines().find(|l| {
            let mut w = l.split_whitespace();
            matches!(w.next(), Some("inst" | "layer")) && w.next().is_some_and(|w| w.trim_end_matches(':') == name)
        })?;
        line.rsplit_once(" gain=")?.1.trim().parse().ok()
    };
    if let Some(t) = old.lines().find_map(|l| l.strip_prefix("tone ")) {
        let t: Vec<f64> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if let Ok(t) = <[f64; 5]>::try_from(t) {
            song.tone = t;
        }
    }
    let notes = |s: &Score, name: &str| s.parts.iter().find(|p| p.name == name).map(|p| p.notes.iter().map(|n| (n.start, n.dur, n.pitch)).collect::<Vec<_>>());
    let played = turned("melody") || turned("rhythm") || turned("sound");
    let mut fresh: Vec<bool> = Vec::new();
    let mut moved: Vec<&str> = Vec::new();
    for i in song.insts.iter_mut() {
        let same_def = first.insts.iter().any(|j| j.name == i.name && j.def == i.def);
        let same_notes = notes(&one, i.name) == notes(&two, i.name);
        let gain = gain_of(i.name);
        i.gain = gain.unwrap_or(i.gain);
        fresh.push(!same_def || gain.is_none() || (played && !same_notes));
        if !same_notes {
            moved.push(i.name);
        }
    }
    // 음만 바뀌었으면 이득을 한 번 옮기면 되고, 음색이 바뀌었으면 한 번 더 듣는다.
    for _ in 0..if !fresh.contains(&true) { 0 } else if turned("sound") { 2 } else { 1 } {
        let score = Score::parse(&song.text())?;
        let now = Player::balance(&score, &fresh);
        for (i, l) in song.insts.iter_mut().zip(now).enumerate().filter(|x| fresh[x.0]).map(|x| x.1) {
            if l > -80.0 {
                i.gain = (i.gain + i.want - l).clamp(-45.0, 14.0);
            }
        }
    }
    led(&genre, after("direct"), &mut song);
    let mut knobs: Vec<(String, u32)> = Vec::new();
    for k in KNOBS {
        if after(k) != seed {
            knobs.push((k.to_string(), after(k)));
        }
    }
    let knobs: String = knobs.iter().map(|(k, v)| format!(" {k}={v}")).collect();
    let mut text = format!("# jd make {genre} {seed}{knobs}\n{}", song.text());
    let same_shape = !turned("harmony") && !turned("form") && !turned("direct");
    for l in old.lines() {
        let keep = match l.split_once(' ') {
            Some(("swap", rest)) => same_shape || (!turned("harmony") && !rest.starts_with(|c: char| c.is_ascii_digit())),
            Some(("edit", rest)) => same_shape && rest.split_once(':').is_some_and(|(name, _)| !moved.contains(&name.trim())),
            // 곡 전체에 걸어 둔 손잡이와 끈 파트는 구성이 바뀌어도 남는다. 없는 파트면 아래에서 걸러진다.
            Some(("move", rest)) => same_shape || rest.split_once(':').is_some_and(|x| x.1.split_whitespace().count() == 1 && x.1.trim().starts_with("1.1=")),
            Some(("mute" | "fit", _)) => true,
            _ => false,
        };
        if keep {
            let more = format!("{}\n{l}\n", text.trim_end());
            if Score::parse(&more).is_ok() {
                text = more;
            }
        }
    }
    Ok(text)
}

/// 지은 곡을 몇 줄로 줄인다: 청한 말, 악기의 이득과 마스터 색(0.1 dB 단위), 뒤에 붙인 줄들.
/// `whole`로 글자까지 그대로 펴지지 않으면(손으로 다르게 고친 곡) 없다.
pub fn brief(text: &str) -> Option<String> {
    let (genre, seed, knobs) = asked(text)?;
    let mut nums: Vec<i32> = Vec::new();
    let tenth = |w: &str| w.parse::<f64>().ok().map(|v| (v * 10.0).round() as i32);
    for l in text.lines().take_while(|l| !l.starts_with('[')) {
        match l.split_once(' ') {
            Some(("inst" | "layer", rest)) => nums.push(tenth(rest.rsplit_once(" gain=")?.1.trim())?),
            _ => {}
        }
    }
    let tone = text.lines().find_map(|l| l.strip_prefix("tone "));
    let tone = tone.map_or(Some(Vec::new()), |t| t.split_whitespace().map(tenth).collect::<Option<Vec<_>>>())?;
    let row = |v: &[i32]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
    let knobs: String = knobs.iter().map(|(k, v)| format!(" {k}={v}")).collect();
    let mut tail: Vec<&str> = text.lines().rev().take_while(|l| ["swap ", "edit ", "move ", "mute ", "fit "].iter().any(|w| l.starts_with(w)) || l.trim().is_empty()).collect();
    tail.reverse();
    tail.retain(|l| !l.trim().is_empty());
    let out = format!("{genre} {seed}{knobs}\n{}\n{}\n{}", row(&nums), row(&tone), tail.join("\n"));
    (whole(&out).ok()?.trim_end() == text.trim_end()).then_some(out)
}

/// `brief`를 다시 편다. 재지 않으므로 순식간이다. 같은 판의 작곡기라야 같은 곡이 된다.
pub fn whole(brief: &str) -> Result<String, String> {
    let bad = || "the song link is damaged".to_string();
    let mut lines = brief.split('\n');
    let ask = lines.next().ok_or_else(bad)?;
    let (genre, seed, knobs) = asked(&format!("# jd make {ask}")).ok_or_else(bad)?;
    let mut row = || lines.next().ok_or_else(bad)?.split_whitespace().map(|w| w.parse::<i32>().map(|v| v as f64 / 10.0).map_err(|_| bad())).collect::<Result<Vec<f64>, String>>();
    let (gains, tone) = (row()?, row()?);
    let of = |k: &str| knobs.iter().find(|x| x.0 == k).map_or(seed, |x| x.1);
    let (mut song, _) = drafted(&genre, &of)?;
    if gains.len() != song.insts.len() {
        return Err("this song was made with another version".to_string());
    }
    song.insts.iter_mut().zip(gains).for_each(|(i, g)| i.gain = g);
    if let Ok(t) = <[f64; 5]>::try_from(tone) {
        song.tone = t;
    }
    led(&genre, of("direct"), &mut song);
    let mut text = format!("# jd make {ask}\n{}", song.text());
    for l in lines.filter(|l| !l.is_empty()) {
        text = format!("{}\n{l}\n", text.trim_end());
    }
    Ok(text)
}

/// 균형은 온전한 구간들로 맞추고, 연출은 그 위에 얹는다. 0이면 장르가 적은 차례 그대로다.
fn led(genre: &str, direct: u32, song: &mut Song) {
    let Some(taste) = taste::of(genre).filter(|_| direct > 0) else { return };
    for go in 0..12 {
        let fate = direct::Fate(direct.wrapping_add(1_000_003 * go));
        let Some(body) = direct::direct(fate, song, taste) else { return };
        let old = std::mem::replace(&mut song.body, body);
        match Score::parse(&song.text()) {
            Ok(s) if !lint::notes(&s).iter().any(|f| f.wrong) => return,
            _ => song.body = old,
        }
    }
}

/// 장르와 씨앗에서 악보를 만든다. `knobs`로 갈래 하나만 다른 씨앗을 줄 수 있다.
pub fn song(genre: &str, seed: u32, knobs: &[(String, u32)]) -> Result<String, String> {
    if let Some((k, _)) = knobs.iter().find(|(k, _)| !KNOBS.contains(&k.as_str())) {
        return Err(format!("unknown knob {k:?}. Available: {}", KNOBS.join(" ")));
    }
    let of = |k: &str| knobs.iter().find(|x| x.0 == k).map_or(seed, |x| x.1);
    let (mut song, _) = drafted(genre, &of)?;
    song.mix()?;
    led(genre, of("direct"), &mut song);
    let knobs: String = knobs.iter().map(|(k, v)| format!(" {k}={v}")).collect();
    Ok(format!("# jd make {genre} {seed}{knobs}\n{}", song.text()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 믹싱 없이 악보만.
    fn draft(genre: &str, seed: u32, salt: u32) -> String {
        let of = |_: &str| seed;
        arrange(genre, &of, salt).unwrap().text()
    }

    #[test]
    fn every_seed_makes_a_clean_score() {
        for (genre, _) in GENRES {
            for seed in 0..60 {
                let clean = (0..40).any(|salt| {
                    let text = draft(genre, seed, salt);
                    let score = Score::parse(&text).unwrap_or_else(|e| panic!("{genre} {seed}: {e}\n{text}"));
                    !lint::notes(&score).iter().any(|f| f.wrong)
                });
                assert!(clean, "{genre} {seed}");
            }
        }
    }

    /// 어느 장르의 어느 코드를 제안대로 바꿔도 고칠 것이 생기지 않는다.
    #[test]
    fn every_offered_chord_fits_the_song() {
        let (mut tried, mut bad) = (0, Vec::new());
        for (genre, _) in GENRES {
            for seed in 0..4 {
                let clean = (0..40).map(|salt| draft(genre, seed, salt)).find(|t| !lint::notes(&Score::parse(t).unwrap()).iter().any(|f| f.wrong)).unwrap();
                let s = Score::parse(&clean).unwrap();
                let mut names: Vec<usize> = (0..s.chords.len()).collect();
                names.retain(|i| s.chords[..*i].iter().all(|c| c.name != s.chords[*i].name));
                for i in names.into_iter().take(4) {
                    for (mood, to) in s.offers(i) {
                        let line = format!("{clean}\nswap {}: {}\n", s.chords[i].name, to.name);
                        let t = Score::parse(&line).unwrap_or_else(|e| panic!("{genre} {seed}: {e}"));
                        tried += 1;
                        if let Some(f) = lint::notes(&t).iter().find(|f| f.wrong) {
                            bad.push(format!("{genre} {seed} {}→{} ({mood}): {}", s.chords[i].name, to.name, f.text));
                        }
                    }
                }
            }
        }
        assert!(tried > 500 && bad.is_empty(), "{}/{tried}\n{}", bad.len(), bad[..bad.len().min(40)].join("\n"));
    }

    #[test]
    fn asking_one_member_again_keeps_the_others() {
        let old = song("lofi", 3, &[]).unwrap() + "swap 1.1: Am7\nedit kick: 1.2=x@0.5\n";
        let new = again(&old, &[("melody".to_string(), 77)]).unwrap();
        assert!(new.starts_with("# jd make lofi 3 melody=77\n"));
        assert!(new.contains("\nswap 1.1: Am7\n") && new.contains("\nedit kick: 1.2=x@0.5\n"));
        let (a, b) = (Score::parse(&old).unwrap(), Score::parse(&new).unwrap());
        let of = |s: &Score, name: &str| s.parts.iter().find(|p| p.name == name).unwrap().notes.iter().map(|n| (n.start, n.pitch)).collect::<Vec<_>>();
        for name in ["kick", "bass", "keys"] {
            assert_eq!(of(&a, name), of(&b, name), "{name}");
        }
        assert_ne!(of(&a, "lead"), of(&b, "lead"));
        let back = again(&new, &[("melody".to_string(), 3)]).unwrap();
        assert!(back.starts_with("# jd make lofi 3\n"));
        assert!(again("title x\n", &[]).is_err());
    }

    #[test]
    fn a_song_folds_into_a_few_lines() {
        let text = song("lofi", 5, &[("melody".to_string(), 8)]).unwrap();
        let mine = format!("{}\nswap 1.1: Am7\nedit kick: 1.2=x@0.5\n", text.trim_end());
        for t in [&text, &mine] {
            let b = brief(t).unwrap();
            assert!(b.len() < 400, "{b}");
            assert_eq!(whole(&b).unwrap().trim_end(), t.trim_end());
        }
        // 손으로 바꾼 곡은 줄이지 않는다.
        assert!(brief(&text.replacen("tempo ", "tempo 1", 1)).is_none());
        for bad in ["", "lofi", "lofi 5\n1 2\n\n", "lofi 5\nx\n\n", "nope 1\n\n\n"] {
            assert!(whole(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn seeds_differ_and_repeat() {
        for (genre, _) in GENRES {
            let all: Vec<String> = (0..30).map(|s| draft(genre, s, 0)).collect();
            for i in 0..all.len() {
                assert_eq!(all[i], draft(genre, i as u32, 0));
                assert!(all[..i].iter().all(|a| *a != all[i]));
            }
        }
    }

    #[test]
    fn one_knob_turns_one_thing() {
        let line = |text: &str, key: &str| text.lines().filter(|l| l.starts_with(key)).map(|l| l.to_string()).collect::<Vec<_>>();
        let of = |k: &str| if k == "melody" { 9 } else { 4 };
        let (a, b) = (draft("lofi", 4, 0), lofi(&of, 0).text());
        for key in ["chords", "keys", "bass", "kick", "inst", "tempo"] {
            assert_eq!(line(&a, key), line(&b, key));
        }
        assert_ne!(line(&a, "lead"), line(&b, "lead"));
    }
}
