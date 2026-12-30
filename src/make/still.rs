//! 앰비언트: 길이가 서로 나눠지지 않는 고리들을 겹쳐 둔다. 아무도 연주하지 않아도 매번 다르게 만난다.
//! 뼈대는 넷이고 씨앗이 고른다: 고리만 겹치는 안개, 잔잔한 분산화음의 시내, 화음이 숨 쉬는 노을, 저음 하나 위의 표류.
//! 열에 일곱은 맥박이 있는 갈래(`tide`)다: 물결 같은 분산화음, 둥근 킥과 베이스, 피아노의 노래.
//! 어느 것이든 가운데서 화음이 한 번 자리를 옮기고, 그 앞에서 한 번 비운다.

use super::hook::Voice;
use super::*;

const MIST_A: &[&str] = &["Dawn", "Frozen", "Distant", "Underwater", "Empty", "Slow", "White", "Sleeping"];
const MIST_B: &[&str] = &["Lake", "Greenhouse", "Runway", "Mist", "Space Station", "Library", "Window", "Island"];

/// 다섯 음 음계. 어떤 둘이 겹쳐도 반음으로 부딪치지 않는다.
const FIVE: [i32; 5] = [0, 2, 4, 7, 9];

/// 한 마디에 두세 음. 말하고 오래 쉰다.
const SLOW: Voice = Voice {
    say: &[("x-------x---x---", 2.0), ("x-----------x---", 1.5), ("....x-----x-----", 2.0), ("x-----x---x-----", 1.5), ("x---x-----------", 1.5), ("......x---x-----", 1.0)],
    breathe: &[("x-----------....", 2.0), ("x-------........", 1.5), ("x---x-------....", 2.0), ("....x-------....", 1.0)],
    close: &[("x-----------....", 2.0), ("x-----x---------", 1.0)],
    low: 65,
    high: 81,
    jump: &[(2, 1.0), (3, 2.0), (4, 2.0)],
    stay: 1.0,
    fresh: 0.25,
    early: 0.35,
};

/// 구간 하나: 이름, 마디 수, 어느 화음(0 처음, 1 옮긴 자리, 2 마지막), 울리는 층.
type Scene = (&'static str, u32, usize, &'static str);
const FRAMES: &[(&[Scene], f32)] = &[
    // 안개: 고리들이 만나고 흩어진다.
    (&[("in", 8, 0, "pad deep near air"), ("verse", 8, 0, "pad deep near far breath air pulse"), ("break", 4, 1, "pad near air"), ("peak", 8, 1, "pad deep near far high song pulse"), ("again", 4, 0, "pad deep near breath"), ("out", 4, 2, "pad deep near")], 1.0),
    // 시내: 분산화음이 처음부터 흐르고 노래가 그 위에 뜬다.
    (&[("in", 4, 0, "stream air"), ("verse", 8, 0, "stream pad deep song"), ("break", 4, 1, "pad far air"), ("peak", 8, 1, "stream pad deep high far breath"), ("again", 8, 0, "stream pad deep song far"), ("out", 4, 2, "pad deep near")], 1.4),
    // 노을: 노래부터 나오고, 합창이 받는다.
    (&[("in", 8, 0, "pad song deep"), ("verse", 8, 1, "pad deep breath near high"), ("break", 4, 0, "near air"), ("peak", 8, 0, "pad deep high song far breath"), ("out", 4, 2, "pad deep breath")], 1.0),
    // 표류: 여린 맥박으로 시작해 가운데가 비고, 분산화음이 뒤에서 들어온다.
    (&[("in", 4, 0, "pad deep pulse"), ("verse", 8, 0, "pad deep pulse near far"), ("break", 8, 1, "pad breath song air"), ("peak", 8, 0, "stream pad deep high song"), ("out", 4, 2, "pad deep far")], 1.0),
];

struct Loop {
    /// 고리의 길이(칸).
    round: u32,
    /// 시작, 길이, 높이.
    notes: Vec<(u32, u32, i32)>,
}

/// 음 하나에서 넷. 나머지는 빈자리다.
fn ring(d: &mut Dice, round: u32, count: usize, len: (f32, f32), tonic: i32, low: i32) -> Loop {
    let scale: Vec<i32> = (low..low + 15).filter(|p| FIVE.contains(&(p - tonic).rem_euclid(12))).collect();
    let mut at = d.below(4) as u32 * 2;
    let mut k = d.below(scale.len());
    let mut notes = Vec::new();
    for i in 0..count {
        let long = d.between(len.0, len.1) as u32;
        if at + long >= round {
            break;
        }
        notes.push((at, long, scale[k]));
        // 붙은 음은 이웃으로 걷고 가끔 건너뛴다.
        let step = d.pick(&[(1i32, 3.0), (2, 1.5), (3, 0.7)]) * if d.yes(0.5) { 1 } else { -1 };
        let to = k as i32 + step;
        k = if to < 0 || to >= scale.len() as i32 { (k as i32 - step).clamp(0, scale.len() as i32 - 1) } else { to } as usize;
        at += long + if i % 2 == 0 { d.below(4) as u32 } else { 6 + d.below(10) as u32 };
    }
    Loop { round, notes }
}

/// 구간들을 늘어놓은 길. 마디마다 어느 화음의 몇째 마디인지 안다.
struct Road<'a> {
    hs: &'a [Harmony; 3],
    /// (구간의 첫 마디, 마디 수, 화음 번호)
    parts: Vec<(u32, u32, usize)>,
}

impl Road<'_> {
    fn bars(&self) -> u32 {
        self.parts.iter().map(|p| p.1).sum()
    }

    /// 곡의 칸을 그 구간의 화음과 화음 안의 칸으로.
    fn local(&self, at: u32) -> (&Harmony, u32) {
        let p = self.parts.iter().rev().find(|p| p.0 * 16 <= at).unwrap();
        (&self.hs[p.2], at - p.0 * 16)
    }
}

/// 고리를 곡 길이만큼 돌린다. 그때의 화음과 부딪치면 가까운 음으로 비켜 간다.
fn turned(l: &Loop, road: &Road) -> Vec<Tone> {
    let mut out = Vec::new();
    let whole = road.bars() * 16;
    for k in 0..whole / l.round + 1 {
        for (at, len, pitch) in &l.notes {
            let at = k * l.round + at;
            let len = (*len).min(whole.saturating_sub(at));
            if len == 0 {
                continue;
            }
            // 두 번에 한 번은 옥타브나 이웃으로 자리를 바꾼다. 같은 고리도 똑같이 돌아오지 않는다.
            let pitch = if k % 4 == 2 && l.notes.len() > 2 { pitch + 5 } else { *pitch };
            let fits = |p: i32| {
                (0..len).step_by(2).all(|c| {
                    let (h, here) = road.local(at + c);
                    (FIVE.contains(&(p - h.tonic).rem_euclid(12)) || h.at(here).has(p)) && h.rough(here, p) <= 1
                })
            };
            if let Some(pitch) = (0..8).flat_map(|k| [pitch - k, pitch + k]).find(|p| fits(*p)) {
                out.push(Tone { at, len, pitch });
            }
        }
    }
    out
}

/// 마디를 넘는 음은 붙임줄로 잇는다.
fn spread(m: &[(u32, u32, String)], from: u32, bars: u32) -> String {
    let mut out = Vec::new();
    for b in from..from + bars {
        let (from, to) = (b * 16, b * 16 + 16);
        let mut words = Vec::new();
        let mut at = from;
        for (s, len, what) in m {
            let (a, z) = ((*s).max(from), (s + len).min(to));
            if a >= z || a < at {
                continue;
            }
            if a > at {
                words.push(format!("-:{}", a - at));
            }
            words.push(format!("{what}:{}{}", z - a, if s + len > to { "~" } else { "" }));
            at = z;
        }
        if words.is_empty() {
            out.push("-".to_string());
            continue;
        }
        if at < to {
            words.push(format!("-:{}", to - at));
        }
        out.push(words.join(" "));
    }
    out.join(" | ")
}

/// 화음마다 한 번씩, 울리는 동안 내내.
fn held(h: &Harmony, bars: u32, f: &dyn Fn(&Slot) -> String) -> String {
    let mut all: Vec<(u32, u32, String)> = Vec::new();
    for s in h.slots.iter().filter(|s| s.at < bars * 16) {
        let (what, len) = (f(s), s.len.min(bars * 16 - s.at));
        match all.last_mut() {
            Some(l) if l.2 == what => l.1 += len,
            _ => all.push((s.at, len, what)),
        }
    }
    spread(&all, 0, bars)
}

fn chord(p: &[i32]) -> String {
    format!("[{}]", p.iter().map(|p| pitch_name(*p)).collect::<Vec<_>>().join(" "))
}

/// 여덟 음짜리 물결. 화음의 음을 차례대로 짚고 첫 음과 꼭대기만 조금 세다.
fn stream(h: &Harmony, bars: u32, wave: &[usize; 8], up: i32, thin: bool) -> String {
    let mut out = Vec::new();
    for b in 0..bars {
        let s = h.slot(b * 16);
        let mut set = s.pad.clone();
        set.push(s.pad[0] + 12);
        set.push(s.pad[1] + 12);
        // 패드와 반음이나 단9도로 스치는 음은 가까운 다른 화음 음으로 바꾼다.
        let clean = |p: i32| s.pad.iter().all(|q| !rubs(p, *q));
        let pool: Vec<i32> = set.iter().flat_map(|p| [*p, p + 12]).filter(|p| clean(*p)).collect();
        for p in set.iter_mut() {
            *p += up;
            if !clean(*p) {
                *p = pool.iter().copied().min_by_key(|q| (q - *p).abs()).unwrap_or(s.pad[0]);
            }
        }
        let words: Vec<String> = wave
            .iter()
            .enumerate()
            .map(|(k, w)| {
                // 두 마디에 한 번 끝을 비워 숨을 쉰다. 들어오는 구간은 더 성기다.
                if (b % 2 == 1 && k == 7) || (thin && (k == 3 || k == 6)) {
                    return "-:2".to_string();
                }
                let loud = if k == 0 { "" } else if *w >= 4 && b % 2 == 0 { "" } else { "?" };
                format!("{}:2{loud}", pitch_name(set[(*w).min(set.len() - 1)]))
            })
            .collect();
        out.push(words.join(" "));
    }
    repeat(&out)
}

pub fn ambient(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    if Dice::new(seed("form"), 9).yes(0.7) {
        return tide(seed, salt);
    }
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.below(12) as i32;
    // 처음은 둘이나 넷이 천천히 오가고, 옮긴 자리는 다른 데서 시작한다.
    type Four = [(i32, &'static str); 4];
    let one: Four = g.pick(&[
        ([(0, "add9"), (0, "add9"), (5, "maj7"), (5, "maj7")], 2.0),
        ([(9, "m7"), (9, "m7"), (5, "maj7"), (5, "maj7")], 2.0),
        ([(0, "add9"), (9, "m7"), (5, "maj7"), (5, "maj7")], 1.5),
        ([(5, "maj9"), (5, "maj9"), (0, "add9"), (7, "sus4")], 1.5),
        ([(9, "m9"), (4, "m7"), (5, "maj7"), (0, "add9")], 1.5),
        ([(0, "maj9"), (0, "maj9"), (2, "m9"), (2, "m9")], 1.0),
    ]);
    let two: Four = g.pick(&[
        ([(2, "m9"), (2, "m9"), (5, "maj7"), (7, "sus4")], 2.0),
        ([(5, "maj7"), (7, "add9"), (9, "m7"), (9, "m7")], 2.0),
        ([(8, "maj7"), (8, "maj7"), (10, "add9"), (10, "add9")], 1.2),
        ([(4, "m7"), (5, "maj7"), (9, "m7"), (7, "add9")], 1.5),
        ([(9, "m9"), (9, "m9"), (2, "m9"), (5, "maj9")], 1.5),
    ]);
    let spelled = |four: &Four| -> Harmony {
        let bars: Vec<Bar> = (0..8).map(|b| vec![(name(tonic + four[b / 2].0, four[b / 2].1), 16)]).collect();
        Harmony { slots: voice(&bars, [0, 60, 0], true, 31), tonic, minor: false, bars }
    };
    let hs = [spelled(&one), spelled(&two), spelled(&[one[0]; 4])];

    let frame = Dice::new(seed("form"), 5).pick(FRAMES);
    let mut parts = Vec::new();
    let mut from = 0;
    for s in frame {
        parts.push((from, s.1, s.2));
        from += s.1;
    }
    let road = Road { hs: &hs, parts };

    let r = &mut Dice::new(seed("rhythm"), 3);
    let rounds = r.pick(&[([68u32, 76, 92], 1.0), ([62, 74, 86], 1.0), ([58, 82, 94], 1.0), ([52, 70, 110], 1.0)]);
    let wave: [usize; 8] = r.pick(&[([0, 2, 3, 1, 4, 3, 2, 1], 2.0), ([0, 1, 2, 3, 4, 3, 2, 1], 1.0), ([0, 3, 2, 4, 1, 3, 2, 4], 1.5), ([0, 2, 1, 3, 2, 4, 3, 5], 1.5), ([4, 3, 2, 1, 3, 2, 1, 0], 1.0)]);
    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let near = turned(&ring(d, rounds[0], 4, (4.0, 9.0), tonic, 67), &road);
    let far = turned(&ring(d, rounds[1], 3, (3.0, 7.0), tonic, 79), &road);
    let breath = turned(&ring(d, rounds[2], 3, (16.0, 26.0), tonic, 62), &road);
    // 노래는 화음마다 하나씩 짓는다.
    let songs = [hook::hook(d, &SLOW, &hs[0]), hook::hook(d, &SLOW, &hs[1])];

    let s = &mut Dice::new(seed("sound"), 4);
    let insts = vec![
        inst("pad", s.pick(&[("pad jp=0 rev=0.4 shim=0.25 a=1.4 r=3.5 d=3 cut=1300 env=0.3 duck=0 loose=0 mud=-2", 2.0), ("strings rev=0.4 shim=0.25 a=1.4 r=3.5 cut=1700 duck=0 mud=-2", 1.0), ("prism a=1.4 r=3.5 cut=1500 rev=0.4 shim=0.2 duck=0 uni=4 det=9 spread=1 mud=-2", 1.0)]).to_string(), -21.0),
        inst("deep", "sub a=1.2 r=3 duck=0 sub=0.15".to_string(), -23.0),
        inst("near", s.pick(&[("felt", 2.0), ("keyspace duck=0 shim=0.3 a=0.02 cut=2200", 1.5), ("bowl a=0.05", 1.0), ("harp rev=0.6 dly=0.25 a=0.01 cut=1700", 1.0)]).to_string(), -21.0),
        inst("far", s.pick(&[("glass duck=0 dly=0.4 shim=0.35 pan=0.3 cut=3200 a=0.03", 1.5), ("musicbox rev=0.6 dly=0.4 shim=0.35 pan=0.3 cut=3000 a=0.01", 1.0)]).to_string(), -30.0),
        inst("breath", "choir a=1.8 r=3 duck=0 rev=0.5 cut=2600 pan=-0.25".to_string(), -25.5),
        inst("song", s.pick(&[("flute a=0.25 r=1.4 rev=0.6 duck=0 late=0", 1.5), ("felt", 2.0), ("velvet a=0.25 r=1.4 rev=0.6 duck=0 cut=1300 glide=0.12", 1.0)]).to_string(), -20.5),
        inst("stream", s.pick(&[("felt cut=1500 pan=0.12", 2.0), ("keyspace a=0.012 cut=1500 rev=0.4 duck=0 pan=0.12", 1.5), ("nylon cut=2000 rev=0.4 a=0.006 pan=0.12", 1.0)]).to_string(), -23.0),
        inst("high", "strings oct=1 a=2.4 r=3.5 cut=2400 rev=0.5 shim=0.2 duck=0 hp=400".to_string(), -28.5),
        inst("pulse", "keyspace cut=1300 a=0.03 rev=0.4 dly=0.3 pan=-0.3 duck=0".to_string(), -27.0),
        inst("air", "breeze".to_string(), -36.0),
    ];
    let title = title(s, MIST_A, MIST_B);
    let head = format!("title {title}\ntempo {}\nloudness -17\ntape 0.25\nspace 6\necho 3\nplate 4\nwide 0.5\nmono 100\n", s.between(58.0, 72.0) as u32);
    // 저마다 다른 주기로 아주 느리게 움직인다.
    let moves = format!(
        "lfo   pad: cut {} {} sine 186\nlfo   breath: pan -0.6 0.4 sine 142\nlfo   far: pan 0.6 -0.2 sine 214\nlfo   high: cut 900 2000 sine 158\nlfo   air: cut 500 1500 sine 118\nlfo   air: pan -0.5 0.5 sine 172\n",
        s.between(650.0, 850.0) as u32,
        s.between(1300.0, 1800.0) as u32
    );
    let line = |m: &[Tone], from: u32, bars: u32| {
        // 구간을 넘는 음은 거기서 놓아 준다.
        let cut: Vec<(u32, u32, String)> = m
            .iter()
            .filter(|t| t.at >= from * 16 && t.at < (from + bars) * 16)
            .map(|t| (t.at, t.len.min((from + bars) * 16 - t.at), pitch_name(t.pitch)))
            .collect();
        spread(&cut, from, bars)
    };
    let mut body = String::new();
    let mut from = 0;
    for (n, bars, k, on) in frame {
        let h = &hs[*k];
        body += &format!("\n[{n} {bars}]\nchords: {}\n", Harmony::text(&h.bars[..*bars as usize]));
        for p in on.split(' ') {
            let bar = match p {
                "pad" => held(h, *bars, &|s| chord(&s.pad)),
                "deep" => held(h, *bars, &|s| pitch_name(s.bass)),
                "near" => line(&near, from, *bars),
                "far" => line(&far, from, *bars),
                "breath" => line(&breath, from, *bars),
                "song" => written(&songs[*k % 2].iter().filter(|t| t.at + t.len <= bars * 16).copied().collect::<Vec<_>>(), *bars, "v", true),
                "stream" => stream(h, *bars, &wave, if *n == "peak" && *k == 1 { 12 } else { 0 }, *n == "in"),
                "high" => held(h, *bars, &|s| chord(&s.pad[s.pad.len().saturating_sub(2)..])),
                "pulse" => repeat(&(0..*bars).map(|b| { let s = h.slot(b * 16); vec![format!("{}:2? {}:2?", pitch_name(s.bass + 24), pitch_name(s.bass + if s.chord.has(s.bass + 7) { 31 } else { 24 })); 4].join(" ") }).collect::<Vec<_>>()),
                // 바람은 음이 없지만 점검이 음으로 읽으므로 패드의 맨 아래 음으로 적는다.
                _ => held(h, *bars, &|s| pitch_name(s.pad[0])),
            };
            if bar.split(" | ").all(|b| b == "-") {
                continue;
            }
            body += &format!("{p}: {bar}\n");
        }
        from += bars;
    }
    let names: Vec<&str> = frame.iter().map(|s| s.0).collect();
    body += &format!("\nplay {}\n", names.join(" "));
    Song { head, insts, moves, body, aim: None, tone: [0.0; 5] }
}

// ───────────── 맥박이 있는 갈래 ─────────────

/// 피아노가 말하듯 부르는 가락. 서너 음을 말하고 끝을 오래 울린다.
const TELL: Voice = Voice {
    say: &[("x---x-x-x-------", 2.0), ("x-----x-x---x---", 2.0), ("..x-x-x-x-------", 1.5), ("x---x---x-x-----", 1.5), ("x-----x-------x-", 1.0), ("....x-x-x---x---", 1.5), ("x-x-x-------x---", 1.0)],
    breathe: &[("x-----------....", 2.0), ("x-x-x-------....", 1.5), ("x---x-------....", 2.0), ("x-----x-----....", 1.5), ("..x-x-------....", 1.0)],
    close: &[("x---x-----------", 1.5), ("x-----------....", 1.5), ("x-x-x-----------", 1.0)],
    low: 67,
    high: 84,
    jump: &[(3, 2.0), (4, 2.5), (5, 1.0)],
    stay: 1.4,
    fresh: 0.35,
    early: 0.45,
};

/// 층이 하나씩 들어와 차오르고, 한 번 비운 뒤 더 크게 돌아온다. `+`가 붙은 노래는 돌아온 노래다.
const TIDES: &[(&[Scene], f32)] = &[
    // 물결이 먼저 흐르고 피아노가 얹힌 다음에야 맥박이 온다.
    (&[("in", 4, 0, "pad brook air"), ("verse", 8, 0, "pad brook song deep"), ("groove", 8, 1, "pad stream low kick shaker reply hum"), ("break", 4, 0, "pad song air"), ("peak", 8, 0, "pad stream low kick rim shaker song+ reply high"), ("out", 4, 2, "pad brook deep")], 1.5),
    // 피아노 혼자 말을 꺼내고, 곧 맥박이 받는다.
    (&[("in", 4, 0, "pad song air"), ("verse", 8, 0, "pad brook low kick song"), ("groove", 8, 1, "pad stream low kick rim shaker reply hum"), ("break", 4, 1, "pad brook air"), ("peak", 8, 0, "pad stream low kick rim shaker song+ reply high"), ("out", 4, 2, "pad brook deep")], 1.2),
    // 맥박부터 깔리고 노래는 천천히 온다. 가운데가 길게 빈다.
    (&[("in", 4, 0, "pad brook low"), ("verse", 8, 0, "pad brook low kick shaker hum"), ("tune", 8, 0, "pad stream low kick shaker rim song"), ("break", 8, 1, "pad song air deep"), ("peak", 8, 0, "pad stream low kick rim shaker song+ reply high"), ("out", 4, 2, "pad brook deep")], 1.2),
];

/// 화음의 넓은 자리: 아래에서 두 옥타브를 채우고, 맞닿는 음은 뺀다.
fn wide(s: &Slot) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    for p in s.bass + 12..=79 {
        let clean = out.iter().chain(&s.pad).all(|q| !rubs(p, *q) && (p - q).abs() != 2 || p == *q);
        if p >= 50 && s.chord.has(p) && clean {
            out.push(p);
        }
    }
    out
}

/// 넓은 자리를 오르내리는 물결. 세 칸씩 묶이는 센 음이 박을 밀고, 네 마디에 걸쳐 차올랐다 잦아든다.
fn brook(h: &Harmony, bars: u32, wave: &[usize; 16], step: u32) -> String {
    let mut out = Vec::new();
    for b in 0..bars {
        let mut words = Vec::new();
        for k in 0..16 / step {
            let at = k * step;
            let s = h.slot(b * 16 + at);
            let set = &s.wall;
            // 네 마디의 셋째에서 한 음 더 높은 데까지 간다.
            let up = if b % 4 == 2 { 1 } else { 0 };
            let i = (wave[(k % 16) as usize] + up).min(set.len() - 1);
            if b % 4 == 3 && at >= 14 {
                words.push(format!("-:{step}"));
                continue;
            }
            let loud = if at == 0 { "" } else if [6, 12].contains(&at) && b % 4 != 3 { "" } else { "?" };
            words.push(format!("{}:{step}{loud}", pitch_name(set[i])));
        }
        out.push(words.join(" "));
    }
    repeat(&out)
}

/// 돌아온 노래: 셋째 구절부터 한 옥타브 위로 올라가고, 긴 음에는 아래 화음이 붙는다.
fn grown(d: &mut Dice, h: &Harmony, m: &[Tone], bars: u32) -> String {
    let lifted: Vec<Tone> = dressed(d, h, m).iter().map(|t| Tone { pitch: if t.at >= 64 && t.pitch <= 76 { t.pitch + 12 } else { t.pitch }, ..*t }).collect();
    let all: Vec<(u32, u32, String)> = lifted
        .iter()
        .map(|t| {
            let under = (t.pitch - 9..=t.pitch - 3).rev().find(|p| t.len >= 4 && (0..t.len).all(|c| h.rough(t.at + c, *p) == 0) && !rubs(*p, t.pitch));
            let what = under.map_or(pitch_name(t.pitch), |u| chord(&[u, t.pitch]));
            (t.at, t.len, what)
        })
        .collect();
    spread(&all, 0, bars)
}

fn tide(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.below(12) as i32;
    type Four = [(i32, &'static str); 4];
    let one: Four = g.pick(&[
        ([(5, "maj7"), (0, "add9"), (9, "m7"), (7, "add9")], 2.0),
        ([(9, "m7"), (5, "maj7"), (0, "add9"), (7, "sus4")], 2.0),
        ([(0, "add9"), (4, "m7"), (9, "m7"), (5, "maj7")], 1.5),
        ([(9, "m9"), (4, "m7"), (5, "maj7"), (0, "add9")], 1.5),
        ([(5, "maj9"), (7, "add9"), (9, "m7"), (0, "add9")], 1.5),
    ]);
    let two: Four = g.pick(&[
        ([(2, "m9"), (9, "m7"), (5, "maj7"), (7, "sus4")], 2.0),
        ([(9, "m7"), (4, "m7"), (5, "maj7"), (7, "add9")], 1.5),
        ([(5, "maj7"), (4, "m7"), (2, "m9"), (7, "add9")], 2.0),
        ([(2, "m7"), (4, "m7"), (5, "maj7"), (5, "maj7")], 1.0),
    ]);
    let spelled = |four: &[(i32, &'static str)]| -> Harmony {
        let bars: Vec<Bar> = (0..8).map(|b| vec![(name(tonic + four[b % four.len()].0, four[b % four.len()].1), 16)]).collect();
        let mut slots = voice(&bars, [0, 60, 0], true, 31);
        // 노래가 물결과 부딪치지 않게 물결의 음도 화성에 넣는다.
        for s in slots.iter_mut() {
            s.wall = wide(s);
        }
        Harmony { slots, tonic, minor: false, bars }
    };
    let hs = [spelled(&one), spelled(&two), spelled(&[(0, "add9")])];
    let frame = Dice::new(seed("form"), 5).pick(TIDES);

    let r = &mut Dice::new(seed("rhythm"), 3);
    let wave: [usize; 16] = r.pick(&[
        ([0, 2, 3, 4, 5, 4, 3, 2, 1, 3, 4, 5, 6, 5, 4, 3], 2.0),
        ([0, 1, 2, 3, 4, 5, 6, 5, 4, 3, 2, 3, 4, 5, 4, 2], 1.5),
        ([0, 3, 2, 4, 3, 5, 4, 6, 5, 3, 4, 2, 3, 1, 2, 3], 1.5),
        ([0, 2, 4, 6, 5, 3, 4, 2, 0, 2, 4, 5, 6, 4, 3, 1], 1.5),
    ]);
    // 여덟 음으로 느리게 흐를 때는 한 옥타브 반을 한 번에 건넌다.
    let slow: [usize; 16] = r.pick(&[([0, 2, 4, 5, 6, 5, 4, 2, 0, 2, 4, 5, 6, 5, 4, 2], 2.0), ([0, 3, 2, 4, 6, 4, 5, 3, 0, 3, 2, 4, 6, 4, 5, 3], 1.5), ([0, 2, 5, 4, 3, 5, 4, 2, 0, 2, 5, 4, 3, 5, 4, 2], 1.0)]);
    let kick = r.pick(&[("x.........x.....", 2.0), ("x......x..x.....", 1.5), ("x.......x.......", 1.0), ("x..x......x.....", 1.0)]);
    let rim = r.pick(&[("....x.......x...", 2.0), ("....x.......x..o", 1.0), ("............x...", 1.0)]);
    let shaker = r.pick(&[("o.x.o.x.o.x.o.x.", 2.0), ("..x...x...x...x.", 1.5), ("o.xoo.xoo.xoo.xo", 1.0)]);
    let low = r.pick(&[("_:8 -:2 _:4? -:2", 2.0), ("_:6 _:2? _:6 -:2", 1.5), ("_:10 _:4? -:2", 1.5), ("_:3 _:5? -:2 _:6?", 1.0)]);

    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let songs = [hook::hook(d, &TELL, &hs[0]), hook::hook(d, &TELL, &hs[1])];
    let replies = [answer(d, &hs[0], &songs[0], 76), answer(d, &hs[1], &[], 74)];

    let s = &mut Dice::new(seed("sound"), 4);
    let insts = vec![
        inst("pad", s.pick(&[("pad jp=0 rev=0.35 shim=0.15 a=0.9 r=2.5 d=3 cut=1400 env=0.3 duck=0.3 loose=0 mud=-2 give=0.4", 2.0), ("strings rev=0.35 shim=0.15 a=0.9 r=2.5 cut=1700 duck=0.3 mud=-2 give=0.4", 1.0)]).to_string(), -22.5),
        inst("deep", "sub a=0.6 r=2 duck=0 sub=0.15".to_string(), -24.0),
        inst("low", "round a=0.012 r=0.15 late=0 loose=4 duck=0.35 drive=0.3".to_string(), -20.5),
        inst("song", s.pick(&[("felt a=0.004 cut=2600 rev=0.35 front=1", 2.0), ("rhodes a=0.008 cut=2600 rev=0.35 dly=0.12 front=1", 1.2)]).to_string(), -19.0),
        inst("stream", s.pick(&[("felt a=0.006 cut=1700 r=0.5 pan=0.15 rev=0.3 give=0.5", 1.5), ("keyspace a=0.006 cut=1700 rev=0.35 dly=0.2 duck=0.2 pan=0.15 give=0.5", 1.5), ("nylon cut=2300 rev=0.3 a=0.004 pan=0.15 give=0.5", 1.2)]).to_string(), -22.5),
        inst("reply", s.pick(&[("vibes late=0 rev=0.4 dly=0.3 pan=-0.25 cut=3000", 1.5), ("glass duck=0 dly=0.35 rev=0.45 pan=-0.25 cut=3600 a=0.01", 1.5)]).to_string(), -27.0),
        inst("hum", "choir a=0.7 r=2 duck=0.2 rev=0.5 cut=2600 pan=-0.2".to_string(), -27.5),
        inst("high", "strings oct=1 a=1.6 r=3 cut=2600 rev=0.5 shim=0.2 duck=0.2 hp=400".to_string(), -28.0),
        inst("kick", "thud".to_string(), -21.0),
        inst("rim", "rim live=0.6 late=6 rev=0.35 cut=3800 pan=0.15".to_string(), -33.0),
        inst("shaker", "shaker live=0.8 cut=7000 pan=-0.3 rev=0.1".to_string(), -37.0),
        inst("rise", "swell plt=0.5 cut=5500".to_string(), -31.0),
        inst("fall", "boom rev=0.5 cut=900".to_string(), -28.0),
        inst("air", "breeze".to_string(), -37.0),
    ];
    let title = title(s, MIST_A, MIST_B);
    let head = format!("title {title}\ntempo {}\nloudness -16\ntape 0.2\nspace 4.5\npump 0.15\ndip 3.6\necho 3\nplate 3.5\nwide 0.45\nmono 110\n", s.between(70.0, 82.0) as u32);
    let moves = format!(
        "lfo   pad: cut {} {} sine 256\nlfo   stream: cut {} {} sine 192\nlfo   air: cut 500 1500 sine 118\n",
        s.between(800.0, 1000.0) as u32,
        s.between(1700.0, 2300.0) as u32,
        s.between(1100.0, 1400.0) as u32,
        s.between(2600.0, 3400.0) as u32
    );
    let mut body = String::new();
    for (n, bars, k, on) in frame {
        let (h, bars) = (&hs[*k], *bars);
        body += &format!("\n[{n} {bars}]\nchords: {}\n", Harmony::text(&h.bars[..bars as usize]));
        let cut = |m: &[Tone]| m.iter().filter(|t| t.at + t.len <= bars * 16).copied().collect::<Vec<_>>();
        // 숨 고르는 구간으로 넘어가기 전 마디는 타악이 비켜 선다.
        let beat = |p: &str| {
            let mut all = vec![p.to_string(); bars as usize];
            all[bars as usize - 1] = format!("{}........", &p[..8]);
            repeat(&all)
        };
        // 큰 구간 앞마디에서 숨을 들이쉬고, 첫 박에 낮게 내려앉는다.
        let next = frame.iter().skip_while(|s| s.0 != *n).nth(1).map_or("", |s| s.0);
        if ["groove", "tune", "peak"].contains(&next) {
            body += &format!("rise: {}X...............\n", "- | ".repeat(bars as usize - 1));
        }
        if ["groove", "tune", "peak"].contains(n) {
            body += &format!("fall: x...............{}\n", " | -".repeat(bars as usize - 1));
        }
        for p in on.split(' ') {
            let (to, bar) = match p {
                "pad" => (p, held(h, bars, &|s| chord(&s.pad))),
                "deep" => (p, held(h, bars, &|s| pitch_name(s.bass))),
                "low" => (p, filled(&vec![low; bars as usize].join(" | "), &h.slots[..bars as usize], |s| &s.pad)),
                "brook" => ("stream", brook(h, bars, &slow, 2)),
                "stream" => (p, brook(h, bars, &wave, 1)),
                "song" => (p, written(&cut(&songs[*k % 2]), bars, "v", false)),
                "song+" => ("song", grown(&mut Dice::new(seed("melody"), 8), h, &songs[*k % 2], bars)),
                "reply" => (p, written(&cut(&replies[*k % 2]), bars, "?", false)),
                "hum" => (p, held(h, bars, &|s| pitch_name(s.pad[s.pad.len() - 1]))),
                "high" => (p, held(h, bars, &|s| chord(&s.pad[s.pad.len().saturating_sub(2)..]))),
                "kick" => (p, beat(kick)),
                "rim" => (p, beat(rim)),
                "shaker" => (p, beat(shaker)),
                _ => (p, held(h, bars, &|s| pitch_name(s.pad[0]))),
            };
            if bar.split(" | ").all(|b| b == "-") {
                continue;
            }
            body += &format!("{to}: {bar}\n");
        }
    }
    let names: Vec<&str> = frame.iter().map(|s| s.0).collect();
    body += &format!("\nplay {}\n", names.join(" "));
    Song { head, insts, moves, body, aim: None, tone: [0.0; 5] }
}
