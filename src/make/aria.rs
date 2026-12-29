//! 달리는 하우스 위에서 바이올린이 길게 노래한다. 피아노로 열고, 같은 노래가 한 옥타브 위로 뛰어오르며 절정이 온다.
//!
//! 반주는 잘게 달리고 가락은 길게 뻗는다. 이 둘의 빠르기 차이가 이 장르의 전부다.

use super::club::{Plan, Sheet, later, only, phrase};
use super::color;
use super::more::{Kinds, spelled, times};
use super::*;

const FIRST: &[&str] = &["Tidal", "Coral", "Silver", "Distant", "Pearl", "Sunken", "Northern", "Weightless"];
const SECOND: &[&str] = &["Aria", "Voyage", "Lantern", "Horizon", "Current", "Cathedral", "Meridian", "Garden"];

/// 두 마디의 말. x 켜기, - 끌기, . 쉬기. 긴 음과 짧은 음이 섞여야 노래가 된다.
const WORDS: &[(&str, f32)] = &[
    ("x-----x---------x---x---x-------", 2.0),
    ("x-------x---x---x-----------x---", 2.0),
    ("x-----x-x-------x-----x-x-------", 1.5),
    ("x-----------x---x-----x-x-------", 2.0),
    ("x---x---x-------x---x---x-------", 1.0),
    ("....x---x---x---x---------------", 1.5),
    ("x-----x---x-----x-----------....", 1.5),
];
/// 한 마디짜리 디딤. 같은 말을 한 계단 올려 되풀이하며 밀어 올린다.
const STAIRS: &[(&str, f32)] = &[("x-----x-x-------", 2.0), ("x-----x---x-----", 1.5), ("x---x---x-------", 1.0), ("x-------x---x---", 1.5)];
/// 꼭대기와 내려오는 길.
const CROWNS: &[(&str, f32)] = &[
    ("x---------x---x-x---------------", 2.0),
    ("x-------x---x---x---------------", 2.0),
    ("x-----------x---x---x-----------", 1.5),
    ("x-----x---x-----x---------------", 1.0),
];

fn read(word: &str) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (i, c) in word.chars().enumerate() {
        match c {
            'x' => out.push((i as u32, 1)),
            '-' => out.last_mut().unwrap().1 += 1,
            _ => {}
        }
    }
    out
}

/// 한 벌의 말. 이것만 정하면 여덟 마디가 정해진다.
struct Words {
    word: Vec<(u32, u32)>,
    shape: Vec<i32>,
    stair: Vec<(u32, u32)>,
    climb: Vec<i32>,
}

impl Words {
    fn draw(d: &mut Dice) -> Words {
        let word = read(d.pick(WORDS));
        // 얼굴은 위로 뛰는 도약 하나다. 나머지는 대개 걸어서 내려온다.
        let leap = 1 + d.below((word.len() - 1).min(3));
        let mut shape = vec![0];
        for k in 1..word.len() {
            let step = if k == leap { d.pick(&[(3, 2.0), (4, 2.0), (5, 1.5), (7, 0.7)]) } else { d.pick(&[(-1, 4.0), (1, 1.8), (-2, 1.2), (2, 0.5)]) };
            shape.push(shape[k - 1] + step);
        }
        let stair = read(d.pick(STAIRS));
        let mut climb = vec![0];
        for k in 1..stair.len() {
            climb.push(climb[k - 1] + d.pick(&[(1, 3.0), (-1, 1.5), (2, 1.5), (3, 0.7)]));
        }
        Words { word, shape, stair, climb }
    }
}

/// 여덟 마디: 묻고(두 마디), 답하고(두 마디), 계단을 두 번 오르고, 꼭대기에서 걸어 내려온다.
fn sing(d: &mut Dice, w: &Words, h: &Harmony, low: i32, high: i32) -> Option<Vec<Tone>> {
    let scale = h.scale();
    let pitch = |g: i32| 60 + h.tonic + scale[g.rem_euclid(7) as usize] + 12 * g.div_euclid(7);
    let worst = |at: u32, len: u32, p: i32| (0..len).map(|c| h.rough(at + c, p)).max().unwrap();
    let can: Vec<i32> = (-14..14).filter(|g| (low..=low + 9).contains(&pitch(*g))).collect();
    let home = can[d.below(can.len())];
    let answer = d.pick(&[(0, 2.0), (-1, 1.5), (1, 1.5), (-2, 0.7)]);
    let up = d.pick(&[(1, 2.0), (2, 1.5)]);
    let foot = home + d.pick(&[(1, 1.0), (2, 1.5), (3, 1.5), (4, 1.0)]);
    let crown = read(d.pick(CROWNS));
    let mut plan: Vec<(u32, u32, i32)> = Vec::new();
    for (k, (at, len)) in w.word.iter().enumerate() {
        plan.push((*at, *len, home + w.shape[k]));
    }
    for (k, (at, len)) in w.word.iter().enumerate() {
        let bend = if k + 1 == w.word.len() { d.pick(&[(-1, 1.0), (1, 1.0), (2, 0.7), (-2, 0.7)]) } else { 0 };
        plan.push((32 + at, *len, home + w.shape[k] + answer + bend));
    }
    for turn in 0..2 {
        for (k, (at, len)) in w.stair.iter().enumerate() {
            plan.push((64 + 16 * turn + at, *len, foot + w.climb[k] + up * turn as i32));
        }
    }
    let mut g = plan.iter().map(|p| p.2).max().unwrap() + d.pick(&[(1, 2.0), (2, 1.5), (3, 0.7)]);
    for (at, len) in &crown {
        plan.push((96 + at, *len, g));
        g += d.pick(&[(-1, 4.0), (-2, 1.5), (1, 0.8)]);
    }
    // 길게 머무는 음은 그때의 화음에, 스치는 음은 음계에 둔다.
    let mut out: Vec<Tone> = Vec::new();
    let last = plan.len() - 1;
    for (i, (at, len, want)) in plan.into_iter().enumerate() {
        let long = len >= 6 || at % 16 == 0;
        let ok = |g: &i32| {
            let p = pitch(*g);
            (low..=high).contains(&p) && worst(at, len, p) <= if long { 0 } else { 1 } && (i != last || matches!((p - h.tonic).rem_euclid(12), 0 | 4))
        };
        let reach = if i == last { 3 } else { 1 };
        let g = (0..=reach).flat_map(|k| [want - k, want + k]).find(ok)?;
        out.push(Tone { at, len, pitch: pitch(g) });
    }
    Some(out)
}

/// 못 부를 것은 버리고 남은 것을 견준다.
fn judge(m: &[Tone], h: &Harmony) -> Option<f32> {
    let leaps: Vec<i32> = m.windows(2).map(|w| w[1].pitch - w[0].pitch).collect();
    let top = m.iter().map(|t| t.pitch).max()?;
    let floor = m.iter().map(|t| t.pitch).min()?;
    let bad = leaps.iter().any(|l| matches!(l.abs(), 6 | 10 | 11) || l.abs() > 12)
        || leaps.windows(2).any(|w| w[0].abs() >= 5 && w[1].abs() >= 5 && w[0] * w[1] > 0)
        || leaps.windows(2).any(|w| w[0] == 0 && w[1] == 0);
    if bad {
        return None;
    }
    let mut s = 0.0;
    // 꼭대기는 일곱째 마디에 한 번.
    s += if m.iter().filter(|t| t.pitch == top).all(|t| t.at >= 96) { 3.0 } else { -3.0 };
    s += 1.5 * near((top - floor) as f32, 17.0, 3.0);
    // 위로 뛰는 도약은 넷 안팎, 뛴 다음에는 거꾸로 걷는다.
    let jumps = leaps.iter().filter(|l| **l >= 5).count();
    s += 1.5 * near(jumps as f32, 3.5, 1.2);
    s -= 1.5 * leaps.iter().filter(|l| **l <= -7).count() as f32;
    s -= 1.0 * leaps.windows(2).filter(|w| w[0] >= 5 && w[1] > 0).count() as f32;
    s -= 0.7 * leaps.iter().filter(|l| **l == 0).count() as f32;
    // 긴장하는 음이 조금은 있어야 화음 연습처럼 들리지 않는다.
    let tense = m.iter().filter(|t| h.rough(t.at, t.pitch) > 0).count() as f32 / m.len() as f32;
    s += near(tense, 0.18, 0.1);
    s += match (m[0].pitch - h.tonic).rem_euclid(12) { 4 | 7 => 1.0, 0 => -0.3, _ => 0.0 };
    // 끝은 으뜸음으로 걸어 들어간다.
    s += if (m[m.len() - 1].pitch - h.tonic).rem_euclid(12) == 0 { 1.0 } else { 0.0 };
    s += if leaps[leaps.len() - 1].abs() <= 2 { 1.0 } else { -1.5 };
    Some(s)
}

/// 앞의 네 마디는 같고 오르는 길과 꼭대기가 다른 노래 두 벌.
fn songs(d: &mut Dice, h: &Harmony, low: i32, high: i32) -> [Vec<Tone>; 2] {
    let mut all: Vec<(f32, Vec<Tone>)> = Vec::new();
    for _ in 0..30_000 {
        let w = Words::draw(d);
        if let Some(m) = sing(d, &w, h, low, high)
            && let Some(s) = judge(&m, h)
        {
            all.push((s, m));
        }
        if all.len() >= 500 {
            break;
        }
    }
    if all.is_empty() {
        let m = hook::hook(d, &hook::ANTHEM, h);
        return [m.clone(), m];
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let n = (all.len() / 25).max(1);
    // E6보다 높이 오래 머물면 바이올린이 얇고 날카롭다. 첫 노래는 F#6까지, 더 높이 오르는 둘째 노래도 E6에서 멈춘다.
    let peak = |m: &[Tone]| m.iter().map(|t| t.pitch).max().unwrap();
    let first = d.below(n);
    let one = all[first..].iter().chain(&all[..first]).find(|m| peak(&m.1) <= 90).map_or(&all[first], |m| m).1.clone();
    // 두 번째 노래: 앞은 그대로, 뒤는 더 높이 오르는 다른 노래에서 빌린다.
    let front: Vec<Tone> = one.iter().filter(|t| t.at < 64).copied().collect();
    let mut two = one.clone();
    let mut best = f32::MIN;
    for (_, m) in &all {
        let mix: Vec<Tone> = front.iter().chain(m.iter().filter(|t| t.at >= 64)).copied().collect();
        if let Some(s) = judge(&mix, h) {
            let s = s + if (1..=4).contains(&(peak(&mix) - peak(&one))) { 2.0 } else { 0.0 } - if peak(&mix) > 88 { 6.0 } else { 0.0 };
            if s > best && mix != one {
                (best, two) = (s, mix);
            }
        }
    }
    [one, two]
}

/// 활의 글. 마디를 넘는 음은 잇고, 붙어 있는 짧은 음은 한 활에 켠다.
fn bowing(m: &[Tone], bars: u32, mark: &str) -> String {
    let mut out = Vec::new();
    for b in 0..bars {
        let (from, to) = (b * 16, b * 16 + 16);
        let (mut words, mut now) = (Vec::new(), from);
        for (k, t) in m.iter().enumerate().filter(|(_, t)| t.at < to && t.at + t.len > from) {
            let (at, end) = (t.at.max(from), (t.at + t.len).min(to));
            if at > now {
                words.push(format!("-:{}", at - now));
            }
            let next = m.get(k + 1).filter(|n| n.at == t.at + t.len);
            // 두 마디마다 활을 새로 들고, 멀리 뛸 때와 긴 음 앞에서는 뒤집는다.
            let over = t.at + t.len > to;
            let join = over || next.is_some_and(|n| n.at % 32 != 0 && (n.pitch - t.pitch).abs() <= 4 && n.pitch != t.pitch && (n.len <= 4 || t.len <= 2));
            let loud = if at == t.at && t.len >= 8 && mark.is_empty() { "!" } else { "" };
            words.push(format!("{}:{}{mark}{loud}{}", pitch_name(t.pitch), end - at, if join { "~" } else { "" }));
            now = end;
        }
        if words.is_empty() {
            out.push("-".to_string());
            continue;
        }
        if now < to {
            words.push(format!("-:{}", to - now));
        }
        out.push(words.join(" "));
    }
    out.join(" | ")
}

/// 노래 아래에 붙는 둘째 소리: 3도나 6도쯤 아래의 화음 음.
fn under(m: &[Tone], h: &Harmony) -> Vec<Tone> {
    m.iter()
        .filter_map(|t| {
            let p = (3..=9).map(|k| t.pitch - k).find(|p| (0..t.len).all(|c| h.slot(t.at + c).chord.has(*p) && h.rough(t.at + c, *p) == 0))?;
            Some(Tone { pitch: p, ..*t })
        })
        .collect()
}

/// 화음 음을 아래에서 위로.
fn rungs(h: &Harmony, at: u32, low: i32, high: i32) -> Vec<i32> {
    (low..=high).filter(|p| h.slot(at).chord.has(*p) && h.rough(at, *p) == 0).collect()
}

/// 피아노의 굴리는 왼손과 오른손, 8분음표. 첫 음은 근음이다.
fn rolling(h: &Harmony, n: usize, order: &[usize; 8], mark: &str) -> String {
    let bars: Vec<String> = (0..n as u32)
        .map(|b| {
            let bass = h.slot(b * 16).bass + 12;
            let set = rungs(h, b * 16, bass + 5, bass + 34);
            (0..8).map(|k| {
                let p = if k == 0 || set.is_empty() { bass } else { set[order[k].min(set.len() - 1)] };
                format!("{}:2{}", pitch_name(p), if k % 4 == 0 { "" } else { mark })
            }).collect::<Vec<_>>().join(" ")
        })
        .collect();
    repeat(&bars)
}

/// 16분음표로 달리는 무늬. 세 음이나 다섯 음을 돌아 박과 어긋난다.
fn running(h: &Harmony, n: usize, order: &[usize], low: i32) -> String {
    let bars: Vec<String> = (0..n as u32)
        .map(|b| {
            let set = rungs(h, b * 16, low, low + 16);
            if set.is_empty() {
                return "-".to_string();
            }
            (0..16usize).map(|k| {
                let p = set[order[k % order.len()] % set.len()];
                format!("{}:1{}", pitch_name(p), if k % order.len() == 0 { "" } else { "?" })
            }).collect::<Vec<_>>().join(" ")
        })
        .collect();
    repeat(&bars)
}

const PLANS: &[(Plan, f32)] = &[
    (&[
        ("in", 8, "roll? air pad?2 swell"),
        ("verse", 8, "roll song? cello pad arp?2 air rise swell"),
        ("lift", 8, "kick bass roll song stac pad arp off fall"),
        ("run", 8, "kick bass roll song2 low stac pad arp off hat clap"),
        ("break", 8, "roll? cello song? pad air rise swell"),
        ("peak", 16, "kick bass comp song12 low stac pad arp off hat clap fall"),
        ("out", 4, "last cello1 air"),
    ], 2.0),
    // 곧장 노래로 연다.
    (&[
        ("in", 8, "roll? song? air pad?2 swell"),
        ("lift", 8, "kick bass roll arp pad stac off hat?2 fall"),
        ("run", 8, "kick bass roll song stac pad arp off hat clap"),
        ("break", 8, "roll? cello song? air rise swell"),
        ("peak", 16, "kick bass comp song12 low stac pad arp off hat clap fall"),
        ("out", 4, "last cello1 air"),
    ], 1.5),
];

const CLEAR: Kinds = [
    &[("add9", 2.0), ("", 1.5)],
    &[("m7", 1.0)],
    &[("m7", 1.0)],
    &[("maj7", 1.5), ("add9", 2.0)],
    &[("", 2.0), ("add9", 1.0)],
    &[("m7", 2.0), ("m", 1.0)],
    &[("maj7", 1.0)],
    &[("add9", 1.0)],
    &[("7", 1.0)],
];

pub fn aria(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    // 바이올린의 빈 줄이 울리는 조.
    let tonic = g.pick(&[(2, 3.0), (7, 2.0), (9, 1.5), (4, 1.0), (0, 1.0), (5, 0.7)]);
    // 여덟 마디 동안 되풀이하지 않고 걸어가다 으뜸화음으로 닫는다. 0=I 1=ii 2=iii 3=IV 4=V 5=vi
    let line = g.pick(&[
        ([0usize, 4, 5, 2, 3, 0, 1, 4], 2.0),
        ([5, 3, 0, 4, 5, 3, 4, 0], 2.0),
        ([3, 4, 2, 5, 3, 4, 0, 0], 2.0),
        ([0, 2, 3, 4, 5, 2, 3, 4], 1.0),
        ([5, 2, 3, 0, 1, 5, 4, 0], 1.0),
        ([3, 0, 4, 5, 3, 0, 4, 0], 1.5),
    ]);
    let h = spelled(g, &line, &CLEAR, tonic);
    let [one, two] = songs(&mut Dice::new(seed("melody"), 2 + 1000 * salt), &h, 69, 93);
    let down: Vec<Tone> = one.iter().map(|t| Tone { pitch: t.pitch - 12, ..*t }).collect();

    let r = &mut Dice::new(seed("rhythm"), 3);
    let order: &[usize; 8] = r.pick(&[(&[0, 1, 3, 4, 6, 4, 3, 1], 2.0), (&[0, 2, 4, 5, 7, 5, 4, 2], 1.5), (&[0, 1, 2, 4, 5, 4, 2, 4], 1.5)]);
    let spin: &[usize] = r.pick(&[(&[0, 2, 4][..], 2.0), (&[4, 2, 1, 3, 0], 1.5), (&[0, 3, 1, 4], 1.0)]);
    let walk: &str = r.pick(&[("-:2 N:2 -:2 N:2 -:2 N:2 -:2 N:2", 2.0), ("-:2 N:2 N:2 -:2 N:2 N:2 -:2 U:2", 1.5), ("-:1 N:1 N:2 -:1 N:1 N:2 -:1 N:1 N:2 -:1 N:1 U:2", 1.0)]);
    let comp: [&str; 2] = r.pick(&[
        (["*:6 *:6? *:4?", "*:6 *:4? *:2? *:4?"], 2.0),
        (["*:3 *:3? *:4? *:6?", "*:3 *:3? *:4? *:2? *:4?"], 1.5),
    ]);
    // 짧게 끊는 현의 말달리기.
    let bows = r.pick(&[("x.xxx.xxx.xxx.xx", 2.0), ("x.x.xxx.x.x.xxx.", 1.5), ("x..x..x.x..x..x.", 1.0)]);
    let clap = r.pick(&[("....x.......x...", 3.0), ("....x.......x..o", 1.0)]);
    let hats = r.pick(&[("oo.ooo.ooo.ooo.o", 2.0), ("o.oxo.oxo.oxo.ox", 1.5)]);
    let (kick, gap, open) = ("X...X...X...X...", "X...X...X.......", "X...............");

    let s = &mut Dice::new(seed("sound"), 4);
    let plan = Dice::new(seed("form"), 5).pick(PLANS);
    let insts = vec![
        inst("kick", "bang live=0.2 drive=0.1".to_string(), -15.0),
        inst("bass", s.pick(&[("sub duck=0.6 sub=0.2 drive=0.35 r=0.06", 2.0), ("round late=0 duck=0.6 drive=0.45 sub=0.35", 1.0)]).to_string(), -16.5),
        inst("violin", "violin front=1".to_string(), -16.5),
        inst("second", "violins pan=-0.2 give=0.3".to_string(), -23.5),
        inst("piano", "piano give=0.35 r=0.6 pan=0.08".to_string(), -20.0),
        inst("arp", s.pick(&[("tine cut=3000 duck=0.35 give=0.6 plt=0.3 del=0.3", 1.5), ("gem cut=900 env=2 d=0.16 duck=0.35 give=0.6 plt=0.3 del=0.35", 1.5)]).to_string(), -25.5),
        inst("stac", "violins a=0.008 r=0.09 gate=0.55 vib=0 duck=0.25 give=0.6 pan=0.25".to_string(), -25.0),
        inst("strings", "violins a=0.25 r=0.7 duck=0.35 give=0.6 mud=-2 plt=0.4".to_string(), -25.0),
        inst("cello", "cello pan=-0.15".to_string(), -22.0),
        inst("clap", "clap plt=0.25 rev=0".to_string(), -22.5),
        inst("off", "metalo live=0.5 cut=9000".to_string(), -29.0),
        inst("hat", "metal live=1 loose=3 pan=0.25 cut=9000".to_string(), -33.0),
        inst("air", "breeze a=1.2 r=1.5".to_string(), -37.0),
        inst("fall", "boom rev=0 plt=0.4 cut=2400".to_string(), -25.0),
        inst("riser", "riser cut=5000".to_string(), -35.0),
        inst("swell", "swell cut=6000 plt=0.3".to_string(), -31.0),
    ];
    let title = title(s, FIRST, SECOND);
    let head = format!(
        "title {title}\ntempo {}\nloudness -13\nspace 2.6\nplate 2.2\nroom 0.2\npump 0.5\ndip 3\ndrums 0.3\nclip 1\nmono 120\nwide 0.4\n",
        s.between(124.0, 132.0) as u32
    );
    let hands = |pattern: &[&str], n: usize| filled(&(0..n).map(|b| pattern[b % pattern.len()]).collect::<Vec<_>>().join(" | "), &h.slots, |s| &s.keys);
    // 짧은 현은 화음의 위 두 음을 번갈아 끊는다.
    let chopped = |n: usize| {
        repeat(&(0..n as u32).map(|b| {
            let set = rungs(&h, b * 16, 60, 74);
            let c: Vec<char> = bows.chars().collect();
            (0..16).map(|k| if c[k] == 'x' && !set.is_empty() { format!("{}:1{}", pitch_name(set[set.len() - 1 - (k / 4 % 2).min(set.len() - 1)]), if k % 4 == 0 { "" } else { "?" }) } else { "-:1".to_string() }).collect::<Vec<_>>().join(" ")
        }).collect::<Vec<_>>())
    };
    let bassline = |n: usize| super::more::rooted(&h, &vec![walk; n]);
    let deep = |n: usize| (0..n as u32).map(|b| format!("{}:16", pitch_name(h.slot(b * 16).bass + 12))).collect::<Vec<_>>().join(" | ");
    let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
    let half = |n: usize, x: String| vec!["-"; n / 2].join(" | ") + " | " + &unrolled(&x).split(" | ").skip(n / 2).collect::<Vec<_>>().join(" | ");
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        let of = |f: &dyn Fn(usize) -> String| if n > 8 { format!("{} | {}", f(8), f(8)) } else { f(n) };
        sheet.open(name, n);
        let wide: Vec<Bar> = (0..n).map(|b| h.bars[b % 8].clone()).collect();
        sheet.put("chords", Harmony::text(&wide));
        for word in words.split_whitespace() {
            let (part, text) = match word {
                "kick" => ("kick", phrase(n, kick, kick, gap)),
                "bass" => ("bass", of(&bassline)),
                "roll" => ("piano", of(&|n| rolling(&h, n, order, ""))),
                "roll?" => ("piano", of(&|n| rolling(&h, n, order, "?"))),
                "comp" => ("piano", of(&|n| hands(&comp, n))),
                "last" => ("piano", only(n, 0, &filled("*:16", &h.slots, |s| &s.keys))),
                // 처음에는 한 옥타브 아래에서 여리게.
                "song?" => ("violin", bowing(&down, 8, "")),
                "song" => ("violin", bowing(&one, 8, "")),
                "song2" => ("violin", bowing(&two, 8, "")),
                "song12" => ("violin", bowing(&one, 8, "") + " | " + &bowing(&two, 8, "")),
                "low" => ("second", if n > 8 { bowing(&under(&one, &h), 8, "") + " | " + &bowing(&under(&two, &h), 8, "") } else { bowing(&under(&two, &h), 8, "") }),
                "stac" => ("stac", of(&chopped)),
                "arp" => ("arp", of(&|n| running(&h, n, spin, 72))),
                "arp?2" => ("arp", half(n, running(&h, n, spin, 72))),
                "pad" => ("strings", of(&pads)),
                "pad?2" => ("strings", half(n, pads(n))),
                "cello" => ("cello", deep(n)),
                "cello1" => ("cello", only(n, 0, &deep(1))),
                "clap" => ("clap", times(clap, n)),
                "off" => ("off", times("..x...x...x...x.", n)),
                "hat" => ("hat", times(hats, n)),
                "hat?2" => ("hat", later(n, n / 2, hats)),
                "air" => ("air", (0..n).map(|b| format!("{}:16", pitch_name(h.slot(b as u32 * 16).pad[0]))).collect::<Vec<_>>().join(" | ")),
                "fall" => ("fall", only(n, 0, open)),
                "rise" => ("riser", only(n, n - 1, open)),
                "swell" => ("swell", only(n, n - 1, open)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
        }
    }
    Song { head, insts, moves: String::new(), body: sheet.done(), aim: Some(color::DEEP), tone: [0.0; 5] }
}

/// `%`를 편다.
fn unrolled(x: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for bar in x.split(" | ") {
        let bar = if bar == "%" { out[out.len() - 1] } else { bar };
        out.push(bar);
    }
    out.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_song_answers_itself_and_peaks_near_the_end() {
        let mut crowned = 0;
        for seed in 0..60 {
            let h = spelled(&mut Dice::new(seed, 1), &[5, 3, 0, 4, 5, 3, 4, 0], &CLEAR, 2);
            for m in songs(&mut Dice::new(seed, 2), &h, 67, 90) {
                let beat = |a: u32| m.iter().filter(|t| t.at / 32 == a).map(|t| (t.at % 32, t.len)).collect::<Vec<_>>();
                assert_eq!(beat(0), beat(1));
                assert!(m.windows(2).all(|w| w[0].at + w[0].len <= w[1].at));
                assert!(m.iter().all(|t| (67..=90).contains(&t.pitch)));
                let top = m.iter().map(|t| t.pitch).max().unwrap();
                crowned += m.iter().filter(|t| t.pitch == top).all(|t| t.at >= 96) as u32;
            }
        }
        assert!(crowned >= 100, "{crowned}/120");
    }
}
