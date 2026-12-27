//! 퓨처 베이스와 보컬로이드풍. 하나는 화음이 숨을 쉬고, 하나는 신스가 말을 한다.

use super::color;
use super::hook::Voice;
use super::more::{POP, WARM, layer, rooted, spelled, times};
use super::*;

const POP_A: &[&str] = &["Lightspeed", "Glittering", "Upside-Down", "Transparent", "Sky Blue", "Heartbeat", "Electric", "After School"];
const POP_B: &[&str] = &["Soda", "Shooting Star", "Confession", "Crossroad", "Fireworks", "Spaceship", "Summer", "Password"];

/// 목소리 조각: 화음의 윗음 두셋을 16분으로 오가는 한 마디. 화음이 쉬는 칸에서만 말한다.
fn chops(d: &mut Dice, h: &Harmony, cells: &str, low: i32) -> Vec<Tone> {
    let on: Vec<u32> = cells.chars().enumerate().filter(|c| c.1 == 'x').map(|c| c.0 as u32).collect();
    let turn: Vec<usize> = on.iter().map(|_| d.pick(&[(0usize, 1.5), (1, 2.0), (2, 1.5), (3, 0.7)])).collect();
    let mut out = Vec::new();
    for b in 0..8u32 {
        for (i, at) in on.iter().enumerate() {
            let here = b * 16 + at;
            let c = h.at(here);
            let keys: Vec<i32> = (low..low + 19).filter(|p| c.tones.contains(&p.rem_euclid(12)) && h.rough(here, *p) == 0).collect();
            if keys.is_empty() {
                continue;
            }
            let k = turn[i] + usize::from(b % 4 == 3 && i + 1 == on.len());
            let len = (on.get(i + 1).copied().unwrap_or(16) - at).min(3);
            out.push(Tone { at: here, len, pitch: keys[k % keys.len()] });
        }
    }
    out
}

/// 이웃한 씨앗이 늘 다른 것을 고른다. 곡의 뼈대에 쓴다.
pub(super) fn turn<T: Copy>(seed: u32, all: &[T]) -> T {
    all[seed as usize % all.len()]
}

/// 구간 하나를 적는다. 빈 줄은 뺀다.
pub(super) fn section(name: &str, bars: usize, lines: &[(&str, String)]) -> String {
    let mut out = format!("\n[{name} {bars}]\n");
    for (part, text) in lines {
        if !text.is_empty() {
            out += &format!("{part}: {text}\n");
        }
    }
    out
}

/// 여러 마디에서 `from`째부터 `n`마디만.
pub(super) fn cut(x: &str, from: usize, n: usize) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut last = "-";
    for b in x.split(" | ") {
        last = if b == "%" { last } else { b };
        out.push(last);
    }
    out[from..from + n].join(" | ")
}

/// 정한 마디만 바꿔 끼운다.
pub(super) fn patched(x: &str, swaps: &[(usize, &str)]) -> String {
    let n = x.split(" | ").count();
    let all = cut(x, 0, n);
    let mut bars: Vec<&str> = all.split(" | ").collect();
    for (b, new) in swaps {
        bars[*b] = new;
    }
    bars.join(" | ")
}

pub(super) fn rests(n: usize) -> String {
    vec!["-"; n].join(" | ")
}

/// `from`마디째부터의 화음 자리를 앞으로 당겨 온다.
pub(super) fn later(h: &Harmony, from: u32) -> Vec<Slot> {
    let old = h.slots.iter().filter(|s| s.at >= from * 16);
    old.map(|s| Slot { at: s.at - from * 16, len: s.len, chord: s.chord.clone(), keys: s.keys.clone(), pad: s.pad.clone(), wall: s.wall.clone(), bass: s.bass }).collect()
}

/// 모두 `by`반음 옮긴 화음.
pub(super) fn moved(h: &Harmony, by: i32) -> Harmony {
    let bars: Vec<Bar> = h
        .bars
        .iter()
        .map(|b| {
            b.iter()
                .map(|(n, l)| {
                    let c = parse_chord(n).unwrap();
                    let kind = n.trim_start_matches(|c: char| matches!(c, 'A'..='G')).trim_start_matches(['#', 'b']);
                    (name(c.bass + by, kind), *l)
                })
                .collect()
        })
        .collect();
    Harmony { slots: voice(&bars, [67, 62, 62], false, 29), tonic: h.tonic + by, minor: h.minor, bars }
}

pub(super) fn up(m: &[Tone], by: i32) -> Vec<Tone> {
    m.iter().map(|t| Tone { pitch: t.pitch + by, ..*t }).collect()
}

/// `from`마디부터 `n`마디를 앞으로 당겨 온다. 끝에 걸친 음은 자른다.
pub(super) fn piece(m: &[Tone], from: u32, n: u32) -> Vec<Tone> {
    m.iter().filter(|t| t.at >= from * 16 && t.at < (from + n) * 16).map(|t| Tone { at: t.at - from * 16, len: t.len.min((from + n) * 16 - t.at), ..*t }).collect()
}

/// 돌아온 가락. 뼈대는 그대로 두고 긴 음의 꼬리만 화음 음으로 꺾는다.
pub(super) fn grown(d: &mut Dice, m: &[Tone], h: &Harmony, high: i32) -> Vec<Tone> {
    let mut out = Vec::new();
    for (i, t) in m.iter().enumerate() {
        let next = m.get(i + 1).map_or(t.pitch, |n| n.pitch);
        let turn = t.at + t.len - 2;
        let to = [2, 3, 4, 5, -2, -3, -4, 1, -1].into_iter().map(|k| t.pitch + k).find(|p| *p <= high && *p != next && h.rough(turn, *p) == 0 && h.rough(turn + 1, *p) == 0);
        match to {
            Some(p) if t.len >= 4 && i + 1 < m.len() && d.yes(0.6) => {
                out.push(Tone { len: t.len - 2, ..*t });
                out.push(Tone { at: turn, len: 2, pitch: p });
            }
            _ => out.push(*t),
        }
    }
    out
}

/// `to`를 향해 음계를 16분으로 달려 오른다(또는 내려간다). `at`부터 `n`칸.
pub(super) fn dash(h: &Harmony, at: u32, n: u32, to: i32, rise: bool) -> Vec<Tone> {
    let scale = h.scale();
    let mut line = Vec::new();
    let mut p = to;
    while line.len() < n as usize {
        p += if rise { -1 } else { 1 };
        if scale.contains(&(p - h.tonic).rem_euclid(12)) {
            line.push(p);
        }
    }
    line.iter().rev().enumerate().map(|(k, p)| Tone { at: at + k as u32, len: 1, pitch: *p }).collect()
}

/// 가락 아래에서 가장 가까운 화음 음으로 나란히 부른다.
pub(super) fn below(m: &[Tone], h: &Harmony) -> Vec<Tone> {
    m.iter().filter(|t| t.len >= 2).filter_map(|t| (3..10).map(|k| t.pitch - k).find(|p| (0..t.len).all(|c| h.rough(t.at + c, *p) == 0)).map(|pitch| Tone { pitch, ..*t })).collect()
}

/// 화음을 따라 가장 가까운 음으로만 걷는 긴 대선율.
pub(super) fn thread(h: &Harmony, from: i32, low: i32, high: i32) -> Vec<Tone> {
    let mut out: Vec<Tone> = Vec::new();
    let mut last = from;
    for s in h.slots.iter().filter(|s| s.at < 128) {
        let free = |p: &i32| (s.at..s.at + s.len).all(|a| h.rough(a, *p) == 0);
        // 머무르기보다 한 걸음 움직이는 쪽을 고른다.
        let best = (low..=high).filter(free).min_by_key(|p| if *p == last { 5 } else { 2 * (p - last).abs() });
        if let Some(p) = best {
            out.push(Tone { at: s.at, len: s.len, pitch: p });
            last = p;
        }
    }
    out
}

/// 드롭의 말: 가락의 한 마디 리듬, 그 리듬으로 숨 쉬는 화음, 화음이 쉴 때 말하는 목소리 조각의 칸.
const BREATHS: &[(&str, &str, &str)] = &[
    ("x-----..x-..x---", "*:6@3! -:2 *:2! -:2 *:4@2!", "......xx..xx...."),
    ("x--x--..x-------", "*:3! *:3! -:2 *:8@4!", "......xx........"),
    ("x---..x-x-..x---", "*:4@2! -:2 *:2! *:2! -:2 *:4@4!", "....xx....xx...."),
    ("x--x--x---..x-x-", "*:3! *:3! *:4@2 -:2 *:2! *:2!", "..........xx...."),
    ("x-----x-..x-----", "*:6@2! *:2 -:2 *:6@3!", "........xx......"),
    ("x-------x--x--..", "*:8@4! *:3! *:3! -:2", "..............xx"),
    ("x---x---........", "*:4@2! *:4@3! -:8", "........x.xxx.x."),
    ("x-.x-.x-x-------", "*:2! -:1 *:2! -:1 *:2! *:8@8!", "................"),
    ("x-----..x-x-x-..", "*:6@3! -:2 *:2! *:2! *:2! -:2", "......x.......x."),
    ("x---............", "*:4@2! -:12", "....x.xxx.x.x..."),
];

const BREATH: Voice = Voice {
    say: &[("x-----..x-..x---", 2.0), ("x--x--..x-------", 2.0), ("x---..x-x-..x---", 1.5), ("x--x--x---..x-x-", 1.5)],
    breathe: &[("x-----x-..x-----", 2.0), ("x-------x--x--..", 1.5), ("x---x---........", 1.0)],
    close: &[("x-.x-.x-x-------", 1.5), ("x-----..x-x-x-..", 1.0), ("x---............", 1.0)],
    low: 72,
    high: 89,
    jump: &[(3, 1.5), (4, 3.0), (5, 1.5)],
    stay: 1.6,
    fresh: 0.0,
};

/// 가락의 마디마다 같은 리듬의 화음을 찾는다. (화음 무늬, 가락 줄, 목소리의 칸)
fn breathed(m: &[Tone]) -> (String, String, Vec<&'static str>) {
    let (mut wall, mut crown, mut says) = (Vec::new(), Vec::new(), Vec::new());
    for b in 0..8 {
        let here: Vec<&Tone> = m.iter().filter(|t| t.at / 16 == b).collect();
        let mine = |r: &str| {
            let at: Vec<u32> = r.chars().enumerate().filter(|c| c.1 == 'x').map(|c| c.0 as u32).collect();
            at == here.iter().map(|t| t.at % 16).collect::<Vec<_>>()
        };
        let (_, chord, say) = BREATHS.iter().find(|r| mine(r.0)).unwrap();
        let mut notes = here.iter();
        wall.push(chord.to_string());
        crown.push(chord.split(' ').map(|w| if w.starts_with('*') { w.replace('*', &pitch_name(notes.next().unwrap().pitch)) } else { w.to_string() }).collect::<Vec<_>>().join(" "));
        says.push(*say);
    }
    (wall.join(" | "), crown.join(" | "), says)
}

pub fn futurebass(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.below(12) as i32;
    let line: [usize; 8] = g.pick(&[
        ([3, 4, 2, 5, 3, 4, 8, 5], 3.0),
        ([3, 2, 5, 0, 3, 2, 1, 4], 2.0),
        ([3, 4, 5, 0, 3, 4, 6, 7], 2.0),
        ([5, 3, 0, 4, 5, 3, 1, 4], 1.5),
        ([1, 4, 0, 5, 1, 4, 2, 5], 1.5),
    ]);
    let h = spelled(g, &line, &WARM, tonic);
    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let tune = hook::hook(d, &hook::FLOAT, &h);
    let crown = hook::hook(d, &BREATH, &h);

    let f = &mut Dice::new(seed("form"), 5);
    // 둘째 드롭: 박이 두 배로 달리거나, 네 박으로 뛰거나, 노래가 위로 얹힌다.
    let peak = turn(seed("form"), &[0, 2, 1]);
    let rise = f.pick(&[(0, 2.0), (2, 1.0), (1, 0.6)]);
    let top = moved(&h, rise);

    let r = &mut Dice::new(seed("rhythm"), 3);
    let speak = |m: &[Tone], h: &Harmony| {
        let (wall, line, says) = breathed(m);
        let mut voices: Vec<Tone> = Vec::new();
        for (i, cells) in says.iter().enumerate() {
            if cells.contains('x') {
                let salted = 40 + salt * 1000 + cells.len() as u32 + i as u32 % 2;
                voices.extend(chops(&mut Dice::new(seed("melody"), salted), h, cells, 72).into_iter().filter(|t| t.at / 16 == i as u32));
            }
        }
        (filled(&wall, &h.slots, |s| &s.wall), line, written(&voices, 8, "", false))
    };
    let (k, j) = (r.pick(&[("X.....x.........", 2.0), ("X.........x.....", 1.5), ("X..x......x.....", 1.0)]), r.pick(&[("X.........x.....", 2.0), ("X.....x.......x.", 1.0)]));
    let half = format!("{k} | {j} | {k} | X.....x...x.x... | {k} | {j} | {k} | X.....x.........");
    let back = "........X....... | % | % | ........X.....o. | ........X....... | % | % | ........X...x.x.";
    let hat = r.pick(&[("x.o.x.o.x.o.x.33 | x.o.x.o.x.o.x.o.", 2.0), ("xoxoxoxoxoxoxoxo | xoxoxoxoxoxoxo22", 1.0), ("x..x..x.x..x..x. | x..x..x.x..x.x22", 1.5)]);
    let hat = [hat; 4].join(" | ");
    let soft = r.pick(&[("X.........x.....", 2.0), ("X.....x.........", 1.5), ("X..x............", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let cute = s.yes(0.55);
    let opener = s.pick(&[("musicbox rev=0 plt=0.45 dly=0 del=0.3", if cute { 2.0 } else { 0.5 }), ("glass rev=0 plt=0.5 del=0.35", 1.0), ("harp rev=0 plt=0.45 del=0.3", 1.0)]);
    let det = s.between(17.0, 23.0) as u32;
    let insts = vec![
        inst("bell", opener.to_string(), -20.0),
        inst("song", if cute { "diva plt=0.45 del=0.3 duck=0.15" } else { "velvet rev=0 plt=0.45 del=0.35 cut=3000 duck=0.15" }.to_string() + " front=1", -18.5),
        inst("keys", s.pick(&[("epiano rev=0 plt=0.35 cut=5200 duck=0.2 give=0.6 mud=-2", 2.0), ("grand plt=0.3 duck=0.2 give=0.6 mud=-2", 1.2)]).to_string(), -20.5),
        inst("pad", "choir a=0.2 plt=0.7 give=0.7 mud=-3".to_string(), -25.0),
        inst("bloom", format!("bloom jp=1 uni=7 det={det} rev=0 plt=0.16 cut={} wdep=3 give=0.8 mud=-3 shine=2", s.between(6500.0, 9000.0) as u32), -15.0),
        layer("bloom", "square", "bloom pulse duty=0.5 uni=4 det=10 rev=0 plt=0.12 cut=4200 wdep=3 oct=1 hp=500", -24.0),
        // 화음의 꼭대기에서 함께 숨 쉬는 가락.
        inst("crown", if cute { "bloom pulse duty=0.25 uni=4 det=9 spread=0.5 rev=0 plt=0.18 del=0.15 cut=7000 wdep=2 hp=350 duck=0.35 front=1" } else { "bloom uni=6 det=12 spread=0.7 rev=0 plt=0.18 del=0.15 cut=9000 wdep=2 hp=350 duck=0.35 front=1" }.to_string(), -17.5),
        layer("crown", "glint", "bell rev=0 plt=0.3 dly=0 oct=1", -27.0),
        // 문밖에서 들리는 듯한 드롭의 예고.
        inst("far", format!("bloom jp=1 uni=6 det={det} rev=0 plt=0.45 cut=1100 wdep=1.6 hp=260 duck=0.3"), -21.5),
        inst("chop", "chops front=1".to_string(), -17.8),
        inst("arp", "chiparp cut=8000 rev=0 plt=0.25 dly=0 del=0.25 duck=0.6".to_string(), -26.0),
        inst("sub", "sub r=0.04 drive=0.4".to_string(), -16.8),
        inst("kick", "bang live=0.2 tune=1".to_string(), -15.8),
        inst("snare", "snap live=0.5 tune=3 plt=0.16 pres=2".to_string(), -17.2),
        layer("snare", "clap", "clap live=0.5 rev=0 plt=0.22", -17.2),
        inst("snaps", "clap live=0.7 rev=0 plt=0.3 tune=5 hp=700".to_string(), -25.0),
        inst("hat", "metal live=0.9 tune=2 pan=0.25".to_string(), -26.5),
        inst("ohat", "metalo live=0.6 pan=-0.2".to_string(), -26.0),
        inst("shaker", "shaker live=0.8 pan=-0.35".to_string(), -30.0),
        inst("tom", "tom live=0.6 plt=0.2 tune=4".to_string(), -21.0),
        inst("crash", "crash rev=0 plt=0.35".to_string(), -23.0),
        inst("climb", "climb".to_string(), -23.0),
        inst("swell", "swell".to_string(), -24.0),
        inst("fall", "boom".to_string(), -23.0),
    ];
    let title = title(s, POP_A, POP_B);
    let head = format!("title {title}\ntempo {}\nloudness -8.5\nspace 1.6\nplate 2.2\npump 0.75\ndip 3.8\ndrums 0.35\nclip 3\nmulti 0.35\nmono 130\nwide 0.45\n", s.between(146.0, 160.0) as u32);

    let (all, first) = (Harmony::text(&h.bars), Harmony::text(&h.bars[..4]));
    let last = Harmony::text(&h.bars[4..]);
    let pads = |h: &Harmony| filled(&times("*:16", 8), &h.slots, |s| &s.pad);
    let comp = r.pick(&[("*:4 -:2 *:4? -:2 *:4?", 2.0), ("*:3! *:3 *:2? *:3 *:3 *:2?", 1.5), ("*:6 *:2? *:6 *:2?", 1.0)]);
    let keys = filled(&times(comp, 8), &h.slots, |s| &s.keys);
    let sung = written(&tune, 8, "v", true);
    let sub = |h: &Harmony| rooted(h, &["N:6 -:2 N:8"; 8]);
    let (wall, line, voices) = speak(&crown, &h);
    let crash = "X............... | - | - | - | X............... | - | - | -";
    let boom = |n: usize| format!("X............... | {}", rests(n - 1));

    let mut body = section("in", 4, &[("chords", first.clone()), ("bell", written(&piece(&tune, 0, 4), 4, "", false)), ("keys", filled(&times("*:16?", 4), &h.slots, |s| &s.keys)), ("pad", format!("- | - | {}", cut(&pads(&h), 2, 2))), ("swell", "- | - | - | X...............".to_string())]);
    // 드롭의 화음과 가락을 먹먹하게 먼저 들려준다.
    body += &section("tease", 4, &[("chords", first.clone()), ("far", cut(&wall, 0, 4)), ("bell", cut(&line.replace("@8", "").replace("@4", "").replace("@3", "").replace("@2", ""), 0, 4)), ("chop", cut(&voices, 0, 4)), ("snaps", times("........x.......", 4)), ("swell", "- | - | - | X...............".to_string())]);
    // 문을 열자마자 드롭의 네 마디.
    body += &section("flash", 4, &[("chords", first.clone()), ("bloom", patched(&cut(&wall, 0, 4), &[(3, &format!("{} -:12", filled("*:4!", &later(&h, 3), |s| &s.wall)))])), ("crown", format!("{} | -", cut(&line, 0, 3))), ("chop", cut(&voices, 0, 3) + " | -"), ("sub", format!("{} | -", cut(&sub(&h), 0, 3))), ("kick", format!("{} | X...............", cut(&half, 0, 3))), ("snare", "........X....... | % | % | -".to_string()), ("hat", format!("{} | -", cut(&hat, 0, 3))), ("crash", boom(4)), ("fall", boom(4))]);
    // 절: 여린 박 위의 노래.
    body += &section("verse", 8, &[
        ("chords", all.clone()),
        ("song", sung.clone()),
        ("keys", keys.clone()),
        ("pad", format!("- | - | - | - | {}", cut(&pads(&h), 4, 4))),
        ("sub", format!("- | - | - | - | {}", cut(&rooted(&h, &["N:12 -:4"; 8]), 4, 4))),
        ("kick", times(soft, 8)),
        ("snaps", times("........x.......", 8)),
        ("shaker", format!("- | - | - | - | {}", times("o.o.o.o.o.o.o.o.", 4))),
        ("crash", boom(8)),
        ("tom", format!("{} | ..........x.x.x.", rests(7))),
    ]);
    // 빌드: 박수가 두 배씩 잦아지고, 마지막 마디는 뒤를 비워 목소리만 남긴다.
    let head_up: Vec<Tone> = piece(&tune, 4, 3).iter().filter(|t| t.at < 48).copied().collect();
    let call = {
        let c = h.at(112 + 8);
        let mut p: Vec<i32> = (74..90).filter(|p| c.has(*p) && h.rough(120, *p) == 0).take(3).collect();
        while p.len() < 3 {
            p.push(p[p.len() - 1]);
        }
        format!("-:8 {}:2 {}:2 {}:2 -:2", pitch_name(p[0]), pitch_name(p[1]), pitch_name(p[2]))
    };
    for (n, song) in [("build", false), ("again", true)] {
        body += &section(n, 4, &[
            ("chords", last.clone()),
            ("song", if song { written(&head_up, 4, "v", true) } else { String::new() }),
            ("arp", if song { String::new() } else { format!("{} | -", cut(&filled(&times("*:16", 8), &h.slots, |s| &s.keys), 4, 3)) }),
            ("far", format!("{} | -", filled("*:2 *:2? *:2 *:2? *:2 *:2? *:2 *:2? | % | *:2 *:2 *:2 *:2 *:2 *:2 *:2 *:2", &later(&h, 4), |s| &s.wall))),
            ("keys", format!("{} | {} -:12", cut(&keys, 4, 3), filled("*:4!", &later(&h, 7), |s| &s.keys))),
            ("chop", format!("- | - | - | {call}")),
            ("kick", "X...X...X...X... | % | X.X.X.X.X.X.X.X. | X...............".to_string()),
            ("snaps", "....x.......x... | ..x...x...x...x. | x.x.x.x.x.x.x.x. | -".to_string()),
            ("climb", rooted(&h, &["-", "-", "-", "-", "U:16~", "U:16~", "U:16~", "U:8 -:8"]).split(" | ").skip(4).collect::<Vec<_>>().join(" | ")),
            ("tom", "- | - | ............x.x. | X.......x..x..x.".to_string()),
            ("swell", "- | - | - | X...............".to_string()),
        ]);
    }
    let kit = |kick: &str, snare: &str| vec![("kick", kick.to_string()), ("snare", snare.to_string()), ("hat", hat.clone()), ("crash", crash.to_string()), ("fall", boom(8)), ("tom", format!("{} | ..........x..x..", rests(7)))];
    let mut lines = vec![("chords", all.clone()), ("bloom", wall.clone()), ("crown", line.clone()), ("chop", voices.clone()), ("sub", sub(&h))];
    lines.extend(kit(&half, back));
    body += &section("drop", 8, &lines);
    // 쉼: 박이 사라지고 노래의 끝만 남는다.
    body += &section("rest", 4, &[("chords", first.clone()), ("song", written(&piece(&tune, 0, 4), 4, "v", true)), ("pad", cut(&pads(&h), 0, 4)), ("bell", written(&answer(&mut Dice::new(seed("melody"), 9), &h, &tune, 79).into_iter().filter(|t| t.at < 64).collect::<Vec<_>>(), 4, "?", false)), ("keys", filled(&times("*:16", 4), &h.slots, |s| &s.keys)), ("fall", boom(4))]);

    let (wall, line, voices) = speak(&up(&crown, rise), &top);
    let (kick, snare) = match peak {
        0 => (format!("{} | X.....x.X..x....", times("X.....x...x.....", 7)), format!("{} | ....X.......X.x.", times("....X.......X...", 7))),
        1 => (format!("{} | X...X...X.......", times("X...X...X...X...", 7)), format!("{} | ....X.......X.x.", times("....X.......X...", 7))),
        _ => (half.clone(), back.to_string()),
    };
    let high = Harmony::text(&top.bars);
    for (n, more) in [("peak", false), ("sky", true)] {
        let mut lines = vec![("chords", high.clone()), ("bloom", wall.clone()), ("crown", line.clone()), ("chop", if more { String::new() } else { voices.clone() }), ("sub", sub(&top)), ("arp", filled(&times("*:16", 8), &top.slots, |s| &s.keys)), ("shaker", times("oooooooooooooooo", 8)), ("ohat", if peak == 2 { String::new() } else { times("..x...x...x...x.", 8) })];
        if more {
            lines.push(("song", written(&up(&tune, rise), 8, "v", true)));
        }
        lines.extend(kit(&kick, &snare));
        body += &section(n, 8, &lines);
    }
    let home = Harmony::text(&top.bars[..4]);
    body += &section("out", 4, &[("chords", home), ("bell", written(&up(&piece(&tune, 0, 2), rise), 4, "?", false)), ("pad", cut(&pads(&top), 0, 4)), ("keys", filled(&times("*:16?", 4), &top.slots, |s| &s.keys)), ("fall", boom(4))]);
    body += turn(seed("form"), &["\nplay in build drop verse again peak sky out\n", "\nplay in verse build drop rest again peak sky out\n", "\nplay tease verse build drop again peak sky out\n", "\nplay flash verse build drop rest peak sky out\n"]);
    Song { head, insts, moves: "arp   arp: updown 1 2\nlfo   climb: cut 350 7500 up 64\n".to_string(), body, aim: Some(color::FUTURE), tone: [0.0; 5] }
}

/// 반 마디마다 화음이 바뀌는 여덟 마디.
fn halves(d: &mut Dice, line: &[[usize; 2]; 8], tonic: i32) -> Harmony {
    let roots = [0, 2, 4, 5, 7, 9, 8, 10, 4];
    let bars: Vec<Bar> = line
        .iter()
        .map(|p| {
            let one = name(tonic + roots[p[0]], d.pick(POP[p[0]]));
            if p[0] == p[1] { vec![(one, 16)] } else { vec![(one, 8), (name(tonic + roots[p[1]], d.pick(POP[p[1]])), 8)] }
        })
        .collect();
    Harmony { slots: voice(&bars, [67, 62, 62], false, 28), tonic, minor: false, bars }
}

/// 반 마디 무늬를 그 자리 근음으로 채운다. N 근음, U 옥타브, F 5음.
pub(super) fn walked(h: &Harmony, half: [&str; 2]) -> String {
    let bars: Vec<String> = (0..8u32)
        .map(|b| {
            (0..2)
                .map(|k| {
                    let s = h.slot(b * 16 + k * 8);
                    let five = if s.chord.has(s.bass + 7) { s.bass + 7 } else { s.bass };
                    half[k as usize].replace('F', &pitch_name(five)).replace('N', &pitch_name(s.bass)).replace('U', &pitch_name(s.bass + 12))
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    repeat(&bars)
}

/// 근음과 5음만 짚는 기타 자리.
pub(super) fn strummed(h: &Harmony, half: [&str; 2]) -> String {
    let bars: Vec<String> = (0..8u32)
        .map(|b| {
            (0..2)
                .map(|k| {
                    let s = h.slot(b * 16 + k * 8);
                    let n = s.bass + 12;
                    let five = if s.chord.has(n + 7) { n + 7 } else { n + 12 };
                    half[k as usize].replace('*', &format!("[{} {}]", pitch_name(n), pitch_name(five)))
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    repeat(&bars)
}

/// 가사 없이 부르는 세 가지.
#[derive(Clone, Copy)]
enum Hum {
    /// 입을 다문 콧노래.
    Closed,
    /// 짧은 음은 우, 긴 음은 아.
    Open,
    /// 나나나.
    Na,
}

/// 가락의 음마다 부를 소리. 이어 부르는 음(`~` 뒤)은 앞소리를 끈다.
fn hummed(m: &[Tone], text: &str, how: Hum) -> (String, Vec<&'static str>) {
    let mut says = Vec::new();
    let mut tied = false;
    let mut notes = m.iter();
    for w in text.split(' ') {
        if !w.contains(':') || w.starts_with('-') {
            tied = tied && w == "|";
            continue;
        }
        let long = notes.next().is_some_and(|t| t.len >= 4);
        says.push(match how {
            _ if tied => "-",
            Hum::Closed => "mm",
            Hum::Open => if long { "a" } else { "u" },
            Hum::Na => "na",
        });
        tied = w.ends_with('~');
    }
    (spoken(text, &says), says)
}

/// 음표 뒤에 음절을 적는다.
fn spoken(text: &str, says: &[&str]) -> String {
    let mut k = 0;
    text.split(' ')
        .map(|w| {
            if !w.contains(':') || w.starts_with('-') {
                return w.to_string();
            }
            k += 1;
            if says[k - 1] == "-" && !w.contains('?') { w.to_string() } else { format!("{w}={}", says[k - 1]) }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// 전주의 재빠른 악기 리프. 목소리가 못 부르는 16분을 섞는다.
const LICK: Voice = Voice {
    say: &[("x-xxx-x-x--x--x-", 2.0), ("x--x--x-xxx-x-x-", 2.0), ("xxx-x-x-x--x--x-", 1.5), ("x-x-xxx-x-x-xxx-", 1.5)],
    breathe: &[("x-x-x--x----....", 2.0), ("x--x--x---x-x-..", 1.5), ("xxx-x-x-----....", 1.5)],
    close: &[("x-x-x-------....", 1.0), ("x--x--x-----....", 1.0)],
    low: 71,
    high: 90,
    jump: &[(3, 1.5), (4, 3.0), (5, 2.0), (7, 1.0)],
    stay: 1.8,
    fresh: 0.0,
};

pub fn vocaloid(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.below(12) as i32;
    let a = spelled(g, &g_line(seed), &POP, tonic);
    let b = spelled(g, &[3, 4, 2, 5, 1, 2, 3, 4], &POP, tonic);
    // 사비는 화음이 두 배로 빨리 바뀐다.
    let run: [[usize; 2]; 8] = g.pick(&[
        ([[3, 4], [2, 5], [3, 4], [0, 0], [3, 4], [8, 5], [1, 4], [0, 0]], 3.0),
        ([[5, 3], [4, 0], [5, 3], [4, 4], [5, 3], [4, 8], [3, 4], [5, 5]], 2.0),
        ([[3, 3], [4, 4], [2, 8], [5, 5], [3, 3], [4, 4], [6, 7], [0, 0]], 2.0),
        ([[0, 4], [5, 2], [3, 0], [1, 4], [0, 4], [5, 8], [3, 4], [0, 0]], 1.5),
    ]);
    let spell = || Dice::new(seed("harmony"), 8);
    let sabi = halves(&mut spell(), &run, tonic);
    // 마지막 사비는 반음이나 온음 위.
    let rise = g.pick(&[(1, 3.0), (2, 1.0)]);
    let high = halves(&mut spell(), &run, tonic + rise);

    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let one = hook::hook(d, &hook::TALK, &a);
    let two: Vec<Tone> = hook::hook(d, &hook::RISE, &b).into_iter().filter(|t| t.at + t.len <= 120).collect();
    let three = hook::hook(d, &hook::SABI, &sabi);
    let last = up(&three, rise);
    // 전주와 간주의 리프: 사비의 앞머리거나, 악기만의 재빠른 말.
    let own = d.yes(0.6);
    let lick = hook::hook(d, &LICK, &sabi);
    let riff: Vec<Tone> = if own { piece(&lick, 0, 4) } else { three.iter().filter(|t| t.at < 60).copied().collect() };
    let again = grown(d, &one, &a, 76);
    let line = thread(&sabi, 79, 74, 89);

    let r = &mut Dice::new(seed("rhythm"), 3);
    // 밴드의 갈래: 기타 록, 전자, 건반.
    let band = turn(seed("sound"), &[0usize, 1, 2]);
    let kick = if band == 1 { r.pick(&[("X...X...X...X...", 2.0), ("X...X...X...X.x.", 1.0)]) } else { r.pick(&[("X..x..x.X..x..x.", 1.0), ("X.x...x.X.x...x.", 2.0), ("X.....x.X.x.....", 2.0)]) };
    let snare = "....X.......X...";
    let ghost = "....X..o.o..X..o";
    let hat = r.pick(&[("XoxoXoxoXoxoXoxo", 2.0), ("X.x.X.x.X.x.X.x.", 1.5), ("..X...X...X...X.", 1.0)]);
    let bass = r.pick(&[(["N:2 N:2 U:2 N:2", "N:2 N:2 U:2 F:2"], 2.0), (["N:2 N:1 N:1 U:2 N:2", "N:2 F:2 U:2 F:2"], 2.0), (["N:2 U:2 N:2 U:2", "N:2 U:2 F:2 U:2"], if band == 1 { 4.0 } else { 1.0 })]);
    let strum = r.pick(&[(["*:3! *:3! *:2", "*:3! *:3! *:2"], 2.0), (["*:2! *:2 *:2 *:2", "*:2! *:2 *:2 *:2"], 2.0), (["*:4! *:2 *:2!", "-:2 *:2! *:2 *:2"], 1.5)]);
    let fill = r.pick(&[("..........x.x.x.", 1.0), ("........x.xxx.x.", 1.0), ("........x..x..x.", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let voice_def = format!("idol front=1 cut=6500 throat={:.2} husk={:.2} vib={}", s.between(1.0, 1.12), s.between(0.55, 0.8), s.between(28.0, 45.0) as u32);
    let face = ["brass a=0.008 rev=0 plt=0.18 del=0.2 cut=1900", "chip duty=0.25 cut=9000 rev=0 plt=0.12 dly=0 del=0.2", "grand oct=0 d=1.2 damp=0.2 cut=9000 plt=0.25 del=0.2"][band];
    let guitar = [-19.0, -22.5, -20.5][band];
    let insts = vec![
        inst("voice", voice_def, -11.0),
        layer("voice", "left", "idol cut=5500 throat=1.09 husk=1 vib=22 pan=-0.75 late=11 plt=0.4", -19.5),
        layer("voice", "right", "idol cut=5500 throat=0.97 husk=0.9 vib=50 vibr=5.1 pan=0.75 late=17 plt=0.4", -19.5),
        inst("harmony", "idol cut=5500 throat=0.96 husk=0.6 plt=0.4 pan=-0.3 give=0.4".to_string(), -22.5),
        inst("riff", face.to_string(), -17.0),
        layer("riff", "glow", "super uni=5 det=14 cut=7000 hp=350 plt=0.25 del=0.2 duck=0", -21.0),
        // 솔로의 주인공. 이름이 lead라야 디렉터가 앞 네 마디에서 숨기지 않는다.
        inst("lead", face.to_string(), -15.5),
        layer("lead", "halo", "super uni=5 det=14 cut=7000 hp=350 plt=0.25 del=0.2 duck=0", -19.5),
        inst("piano", "grand give=0.7 mud=-3 plt=0.18".to_string(), if band == 2 { -18.8 } else { -20.5 }),
        inst("gtl", "crunchy pan=-0.7 give=0.7 mud=-3 shine=2".to_string(), guitar),
        layer("gtl", "gtr", "crunchy pan=0.7 det=13 cut=4200 late=9 give=0.7 mud=-3 shine=2", guitar),
        inst("stab", "super det=14 cut=6000 a=0.001 d=0.14 s=0.25 r=0.06 plt=0.2 del=0 duck=0.3 give=1 mud=-2 pres=-2".to_string(), -24.0),
        // 사비 뒤를 채우는 따뜻한 겹톱니. 목소리가 울리면 비켜 준다.
        inst("bed", "aurora hp=220 cut=4200 plt=0.3 del=0 duck=0.3 give=1 mud=-2".to_string(), -22.0),
        inst("climb", "climb".to_string(), -26.0),
        inst("swell", "swell".to_string(), -25.0),
        inst("strings", "strings rev=0 plt=0.35 a=0.05 cut=5200 duck=0.1 give=0.6 mud=-2".to_string(), -24.5),
        // 노래 위에서 천천히 걷는 현의 대선율.
        inst("line", "strings uni=5 rev=0 plt=0.45 a=0.04 cut=7000 hp=400 duck=0 give=0.5 pan=0.3".to_string(), -25.0),
        inst("bells", "bell rev=0 plt=0.3 dly=0 del=0.3 pan=0.35 give=0.4".to_string(), -25.0),
        inst("arp", "chiparp rev=0 plt=0.12 dly=0".to_string(), -29.0),
        inst("bass", if band == 1 { "slap" } else { s.pick(&[("finger", 2.0), ("slap", 1.0)]) }.to_string(), -17.8),
        inst("kick", "bang live=0.5 tune=2".to_string(), -17.0),
        inst("snare", "snap live=0.8 plt=0.12 pres=2".to_string(), -17.2),
        inst("hat", "metal live=1 pan=0.25".to_string(), -26.5),
        inst("ohat", "metalo live=0.8 pan=0.2".to_string(), -26.0),
        inst("ride", "ride live=0.6 pan=-0.3".to_string(), -26.0),
        inst("tom", "tom live=0.8 plt=0.15".to_string(), -20.5),
        inst("crash", "crash rev=0 plt=0.25".to_string(), -23.5),
    ];
    let title = title(s, POP_A, POP_B);
    let head = format!("title {title}\ntempo {}\nloudness -8\nspace 1.2\nplate 1.5\npump 0\ndip 1.6\ndrums 0.3\nclip 2.5\nmulti 0.3\nmono 130\nwide 0.45\n", s.between(158.0, 184.0) as u32);
    let rolling = |h: &Harmony| filled(&times(if band == 2 { "*:2! *:1? *:1 *:2 *:1? *:1 *:2! *:1? *:1 *:2 *:2" } else { "*:2 *:1? *:1? *:2 *:2? *:2 *:1? *:1? *:2 *:2?" }, 8), &h.slots, |s| &s.keys);
    let sustained = |h: &Harmony| filled(&times("*:8 *:8", 8), &h.slots, |s| &s.pad);
    let struck = |h: &Harmony| if band == 1 { filled(&times("-:2 *:2 -:2 *:2 -:2 *:2 -:2 *:2", 8), &h.slots, |s| &s.keys) } else { String::new() };
    // 네 마디마다 드럼이 말을 바꾸고, 여덟째 마디는 모두 함께 친다.
    let stop = "X..X..X.X.......";
    let kicks = |n: usize| patched(&times(kick, n), &[(n - 1, stop)]);
    let snares = |n: usize| {
        let mut all = vec![snare.to_string(); n];
        for b in (3..n).step_by(4) {
            all[b] = ghost.to_string();
        }
        all[n - 1] = "....X...X.x.X.xx".to_string();
        repeat(&all)
    };
    let low = |h: &Harmony, n: usize| patched(&cut(&walked(h, bass), 0, n), &[(n - 1, &cut(&walked(h, ["N:3! N:3! N:2!", "N:4! F:2 U:2"]), n - 1, 1))]);
    let riffing = |h: &Harmony, n: usize| patched(&cut(&strummed(h, strum), 0, n), &[(n - 1, &cut(&strummed(h, ["*:3! *:3! *:2!", "*:8!"]), n - 1, 1))]);
    let tail = |n: usize, f: &str| format!("{} | {f}", rests(n - 1));
    let boom = |n: usize| format!("X............... | {}", rests(n - 1));
    let block = |h: &Harmony, from: u32| filled("*:4! -:12", &later(h, from), |s| &s.keys);

    let intro = |n: &str| section(n, 4, &[
        ("chords", Harmony::text(&sabi.bars[..4])),
        ("riff", written(&riff, 4, "", false)),
        ("gtl", if band == 1 { String::new() } else { riffing(&sabi, 4) }),
        ("stab", if band == 1 { cut(&struck(&sabi), 0, 4) } else { String::new() }),
        ("piano", cut(&rolling(&sabi), 0, 4)),
        ("arp", if band == 1 { cut(&filled(&times("*:8 *:8", 8), &sabi.slots, |s| &s.keys), 0, 4) } else { String::new() }),
        ("bass", low(&sabi, 4)),
        ("kick", kicks(4)),
        ("snare", snares(4)),
        ("tom", tail(4, fill)),
        ("hat", times(hat, 4)),
        ("crash", boom(4)),
    ]);
    let mut body = intro("in");
    body += &intro("inter");
    // 사비의 앞머리를 건반과 목소리만으로 먼저. 넷째 마디 끝은 비운다.
    let first: Vec<Tone> = piece(&three, 0, 4);
    body += &section("flash", 4, &[
        ("chords", Harmony::text(&sabi.bars[..4])),
        ("voice", hummed(&first, &written(&first, 4, "v", true), Hum::Na).0),
        ("piano", filled(&times("*:8! *:8", 4), &sabi.slots, |s| &s.keys)),
        ("strings", format!("- | - | {}", cut(&sustained(&sabi), 2, 2))),
        ("tom", tail(4, "........x.x.xxx.")),
        ("swell", tail(4, "X...............")),
    ]);
    // A멜로: 목소리와 베이스와 여린 드럼. 기타는 없다.
    let comp: Vec<String> = (0..8u32).map(|b| { let k = format!("[{}]", a.slot(b * 16).keys.iter().map(|p| pitch_name(*p)).collect::<Vec<_>>().join(" ")); format!("{k}:4 -:2 {k}:4? -:2 {k}:4") }).collect();
    let comp = comp.join(" | ");
    let walk = walked(&a, ["N:4 -:2 N:2", "N:4 F:2 N:2"]);
    body += &section("a", 8, &[
        ("chords", Harmony::text(&a.bars)),
        ("voice", hummed(&one, &written(&one, 8, "v", true), Hum::Closed).0),
        ("piano", if band == 2 { comp.clone() } else { format!("{} | {}", rests(4), cut(&comp, 4, 4)) }),
        ("bed", format!("{} | {}", rests(4), cut(&filled(&times("*:16?", 8), &a.slots, |s| &s.pad), 4, 4))),
        ("bass", walk.clone()),
        ("kick", times("X.....x.X.......", 8)),
        ("snare", patched(&times(snare, 8), &[(3, "....X.......X..o"), (7, "....X..o.o..X.o.")])),
        ("hat", times("X.o.X.o.X.o.X.o.", 8)),
        ("crash", boom(8)),
    ]);
    // 둘째 절: 같은 노래의 꼬리를 꺾고, 뜯는 기타와 벨이 받는다.
    body += &section("a2", 8, &[
        ("chords", Harmony::text(&a.bars)),
        ("voice", hummed(&again, &written(&again, 8, "v", true), Hum::Open).0),
        ("piano", comp),
        ("bells", written(&answer(&mut Dice::new(seed("melody"), 9), &a, &one, 79), 8, "?", false)),
        ("gtl", if band == 1 { String::new() } else { format!("{} | {}", rests(4), cut(&strummed(&a, ["*:1? *:1? *:2? *:1? *:1? *:2?", "*:1? *:1? *:2? *:1? *:1? *:2?"]), 4, 4)) }),
        ("stab", if band == 1 { format!("{} | {}", rests(4), cut(&struck(&a), 4, 4)) } else { String::new() }),
        ("bass", walk),
        ("kick", times(kick, 8)),
        ("snare", patched(&times(snare, 8), &[(3, ghost), (7, "....X..o.o..X.xx")])),
        ("hat", times(hat, 8)),
        ("crash", boom(8)),
    ]);
    // B멜로: 박이 반으로 줄고, 마지막 반 마디는 모두 멈춘다.
    body += &section("b", 8, &[
        ("chords", Harmony::text(&b.bars)),
        ("voice", hummed(&two, &written(&two, 8, "v", true), Hum::Open).0),
        ("piano", filled(&format!("{} | *:8 -:8", times("*:4 *:4? *:4 *:4?", 7)), &b.slots, |s| &s.keys)),
        ("strings", filled(&format!("{} | *:8 -:8", times("*:16", 7)), &b.slots, |s| &s.pad)),
        ("bass", rooted(&b, &["N:12 N:4", "N:12 N:4", "N:12 N:4", "N:12 N:4", "N:8 N:8", "N:8 N:8", "N:4 N:4 N:4 N:4", "N:8 -:8"])),
        ("kick", format!("{} | X...X...X...X... | X.X.X.X.X.X.X.X. | X...............", times("X.........x.....", 5))),
        ("snare", format!("{} | ....X.......X... | X...X...X...X... | X.......x.x.xxx.", times("........X.......", 5))),
        ("ride", format!("{} | -", times("x...x...x...x...", 7))),
        ("tom", tail(8, "x..x..x.........")),
        ("climb", format!("{} | {}", rests(4), rooted(&b, &["-", "-", "-", "-", "U:16~", "U:16~", "U:16~", "U:8 -:8"]).split(" | ").skip(4).collect::<Vec<_>>().join(" | "))),
        ("crash", boom(8)),
    ]);
    for (n, h, m, by, full) in [("sabi", &sabi, &three, 0, false), ("high", &high, &last, rise, true)] {
        let (sung, says) = hummed(m, &written(m, 8, "v", true), Hum::Na);
        let under = below(m, h);
        let with: Vec<&str> = under.iter().map(|t| m.iter().position(|o| o.at == t.at).map_or("a", |i| says[i])).collect();
        body += &section(n, 8, &[
            ("chords", Harmony::text(&h.bars)),
            ("voice", sung),
            ("harmony", spoken(&written(&under, 8, "?", false), &with)),
            ("gtl", riffing(h, 8)),
            ("stab", struck(h)),
            ("piano", rolling(h)),
            ("strings", sustained(h)),
            ("bed", sustained(h)),
            ("line", if full || band == 2 { written(&up(&line, by), 8, "", false) } else { String::new() }),
            ("bass", low(h, 8)),
            ("kick", kicks(8)),
            ("snare", snares(8)),
            ("tom", tail(8, fill)),
            ("hat", times(hat, 8)),
            ("ohat", times("..x...x...x...x.", 8)),
            ("crash", "X............... | - | - | - | X............... | - | - | -".to_string()),
            ("arp", if full { filled(&times("*:8 *:8", 8), &h.slots, |s| &s.keys) } else { String::new() }),
            ("ride", if full { times("x...x...x...x...", 8) } else { String::new() }),
        ]);
    }
    // 모두 빠지고 목소리와 건반만. 뒤 네 마디에서 드럼이 돌아와 마지막 사비로 민다.
    let quiet: Vec<Tone> = three.iter().filter(|t| t.at < 120).map(|t| Tone { len: t.len.min(120 - t.at), ..*t }).collect();
    body += &section("fall", 8, &[
        ("chords", Harmony::text(&sabi.bars)),
        ("voice", hummed(&quiet, &written(&quiet, 8, "v", true), Hum::Open).0),
        ("piano", patched(&filled(&times("*:4! *:4? *:4 *:4?", 8), &sabi.slots, |s| &s.keys), &[(7, &block(&sabi, 7))])),
        ("line", format!("{} | {} | -", rests(4), cut(&written(&line, 8, "", false), 4, 3))),
        ("strings", format!("{} | {} | -", rests(4), cut(&sustained(&sabi), 4, 3))),
        ("kick", format!("X............... | {} | X...X...X...X... | X...X...X...X... | X.X.X.X.X.X.X.X. | X...............", rests(3))),
        ("snare", format!("{} | ....x.......x... | x...x...x...x... | x.x.x.x.x.x.x.x. | -", rests(4))),
        ("climb", format!("{} | {} | {}", rests(4), cut(&walked(&sabi, ["U:8~", "U:8~"]), 4, 3), cut(&walked(&sabi, ["U:8", "-:8"]), 7, 1))),
        ("tom", tail(8, "........x.x.xxx.")),
    ]);
    // 쉼이 끝나면 목소리 대신 악기가 먼저 터진다. 앞 네 마디는 말하고, 뒤 네 마디는 16분으로 달려 마지막 사비에 닿는다.
    let e = &mut Dice::new(seed("melody"), 23);
    let talk = hook::hook(e, &LICK, &sabi);
    let run = super::chip::stunt(e, &sabi, 67, last[0].pitch);
    let solo: Vec<Tone> = piece(&talk, 0, 4).into_iter().chain(run.into_iter().filter(|t| t.at >= 64)).collect();
    body += &section("solo", 8, &[
        ("chords", Harmony::text(&sabi.bars)),
        ("lead", written(&solo, 8, "", false)),
        ("gtl", riffing(&sabi, 8)),
        ("stab", struck(&sabi)),
        ("bed", sustained(&sabi)),
        ("bass", low(&sabi, 8)),
        ("kick", kicks(8)),
        ("snare", snares(8)),
        ("tom", tail(8, fill)),
        ("hat", times(hat, 8)),
        ("ride", times("x...x...x...x...", 8)),
        ("crash", boom(8)),
    ]);
    // 맺음: 사비의 첫머리를 목소리와 리프가 한 번 더 외치고, 다 함께 짚고, 으뜸음을 길게 놓는다.
    let home = name(tonic + rise, "");
    let bars: Vec<Bar> = high.bars[..2].iter().cloned().chain([vec![(home.clone(), 16)], vec![(home, 16)]]).collect();
    let end = Harmony { slots: voice(&[&bars[..], &bars[..]].concat(), [67, 62, 62], false, 28), tonic: tonic + rise, minor: false, bars: bars.clone() };
    let tag = piece(&last, 0, 2);
    let mut top = 60 + (tonic + rise).rem_euclid(12);
    if top < 67 {
        top += 12;
    }
    let (top, low_home) = (pitch_name(top), pitch_name(end.slot(48).bass));
    let hits = |p: &str, long: u32| format!("{p}:3! -:3 {p}:2 -:4 {p}:4! | {p}:{long}! -:{}", 16 - long);
    let sung = cut(&hummed(&tag, &written(&tag, 4, "v", true), Hum::Na).0, 0, 2);
    let fifth = format!("[{} {}]", pitch_name(end.slot(48).bass + 12), pitch_name(end.slot(48).bass + 19));
    let hand = format!("[{}]", end.slot(48).keys.iter().map(|p| pitch_name(*p)).collect::<Vec<_>>().join(" "));
    body += &section("out", 4, &[
        ("chords", Harmony::text(&bars)),
        ("voice", format!("{sung} | -:12 {top}:4!~=na | {top}:12=- -:4")),
        ("riff", format!("- | - | {}", hits(&top, 8))),
        ("gtl", format!("{} | {}", cut(&strummed(&end, strum), 0, 2), hits(&fifth, 12))),
        ("piano", format!("{} | {}", cut(&rolling(&end), 0, 2), hits(&hand, 12))),
        ("strings", format!("{} | {hand}:16~ | {hand}:12 -:4", cut(&sustained(&end), 0, 2))),
        ("bass", format!("{} | {}", cut(&walked(&end, bass), 0, 2), hits(&low_home, 12))),
        ("kick", format!("{} | X.....x.....X... | X...............", times(kick, 2))),
        ("snare", format!("{} | X.....x.....X.xx | X...............", times(snare, 2))),
        ("hat", format!("{} | - | -", times(hat, 2))),
        ("crash", "X............... | - | X............... | X...............".to_string()),
    ]);
    // 어느 차례든 쉼을 지나 마지막 사비로 간다. 둘째 절은 첫 사비 뒤에 돌아온다.
    body += turn(seed("form"), &["\nplay in a b sabi inter fall solo high out\n", "\nplay flash in a b sabi a2 fall solo high out\n", "\nplay in a a2 b sabi fall solo high out\n", "\nplay flash a b sabi inter a2 fall solo high out\n"]);
    Song { head, insts, moves: "arp   arp: up 1 2\nlfo   climb: cut 350 7500 up 64\n".to_string(), body, aim: Some(color::JCORE), tone: [0.0; 5] }
}

/// A멜로의 화음: 한 마디에 하나, 으뜸에서 시작하지 않는 것이 많다.
fn g_line(seed: &dyn Fn(&str) -> u32) -> [usize; 8] {
    Dice::new(seed("harmony"), 10).pick(&[([5, 3, 4, 0, 5, 3, 4, 4], 2.0), ([0, 4, 5, 2, 3, 0, 1, 4], 1.5), ([5, 5, 3, 3, 1, 1, 4, 4], 1.5), ([3, 2, 5, 5, 3, 2, 0, 0], 1.0)])
}
