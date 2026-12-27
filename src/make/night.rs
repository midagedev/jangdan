//! 밤의 춤과 밤길: 하우스와 신스웨이브. 하우스는 드럼과 베이스 사이의 틈이, 신스웨이브는 노래하는 리드가 주인공이다.

use super::club::{Plan, Sheet, later, only, phrase};
use super::color;
use super::hook::Voice;
use super::more::{layer, rooted, times};
use super::*;

const CLUB_A: &[&str] = &["Saturday", "After Last Train", "Basement Two", "Violet", "Warm", "Second", "Loose", "Summer"];
const CLUB_B: &[&str] = &["Floor", "Mirror Ball", "Rooftop", "Taxi", "Neon", "Bar", "Rhythm", "Alley"];
const ROAD_A: &[&str] = &["1986", "Pink", "Coastline", "Chrome", "Midnight", "Endless", "Rain-Soaked", "Fading"];
const ROAD_B: &[&str] = &["Highway", "Palm Trees", "Sunset", "Headlights", "Arcade", "Cassette", "Traffic Light", "Horizon"];

/// 두 마디 반복구. 엇박에서 말하고 넉넉히 비운다.
const GROOVE: Voice = Voice {
    say: &[("..x-x--x--x-....", 2.0), ("x--x--x-..x-x-..", 2.0), ("...x--x-x-..x-..", 2.0), ("x-..x-.x--x-....", 1.5)],
    breathe: &[("..x-x-----......", 2.0), ("...x--x---......", 2.0), ("x--x------......", 1.5)],
    close: &[("..x-x--x--......", 1.5), ("x--x--x---......", 1.5)],
    low: 62,
    high: 78,
    jump: &[(2, 1.0), (3, 2.0), (4, 2.0)],
    stay: 3.0,
    fresh: 0.0,
};

/// 기타 독주처럼 길게 끌며 노래하는 리드. 마디에 세 음에서 다섯 음.
const NEON: Voice = Voice {
    say: &[("x-----x-x-------", 2.0), ("x---x---x-----x-", 2.0), ("x-----x---x-x---", 2.0), ("..x-x---x-------", 1.5)],
    breathe: &[("x-----------....", 2.0), ("x---x-------....", 2.0), ("x-----x-----....", 1.5)],
    close: &[("x-------------..", 2.0), ("x---x-----------", 1.5)],
    low: 65,
    high: 83,
    jump: &[(3, 2.0), (4, 3.0), (5, 1.5)],
    stay: 1.2,
    fresh: 0.35,
};

/// 단조의 도수에서 반음 수와 화음 이름들.
const HOUSE_KINDS: [(i32, &[(&str, f32)]); 6] = [
    (0, &[("m9", 2.0), ("m7", 2.0)]),
    (3, &[("maj7", 2.0), ("maj9", 1.0)]),
    (5, &[("m9", 2.0), ("m7", 2.0)]),
    (7, &[("m7", 1.0)]),
    (8, &[("maj9", 1.5), ("maj7", 2.0)]),
    (10, &[("add9", 1.0), ("7", 1.0)]),
];

pub fn house(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.pick(&[(0, 1.0), (2, 1.0), (4, 1.0), (5, 1.5), (7, 1.5), (9, 1.5), (10, 1.0)]);
    // 0=i 1=III 2=iv 3=v 4=VI 5=VII. 네 마디 고리를 바꾸지 않고 돈다.
    let line = g.pick(&[([0usize, 0, 2, 2], 2.0), ([4, 3, 0, 0], 2.0), ([0, 2, 0, 3], 2.0), ([2, 3, 0, 0], 1.5), ([4, 5, 0, 1], 1.5), ([0, 5, 4, 3], 1.5)]);
    let four: Vec<Bar> = line.iter().map(|k| vec![(name(tonic + HOUSE_KINDS[*k].0, g.pick(HOUSE_KINDS[*k].1)), 16)]).collect();
    let bars: Vec<Bar> = [four.clone(), four].concat();
    let h = Harmony { slots: voice(&bars, [64, 60, 0], true, 31), tonic, minor: true, bars };
    let tune = hook::hook(&mut Dice::new(seed("melody"), 2 + 1000 * salt), &GROOVE, &h);

    let r = &mut Dice::new(seed("rhythm"), 3);
    // 베이스는 킥 자리를 비우고, 다음 킥 앞에서 끊는다. F는 5음.
    let walk: [&str; 2] = r.pick(&[
        (["-:2 N:1 N:1? -:2 N:2 -:2 U:1 -:3 N:2", "-:2 N:1 N:1? -:2 N:2 -:2 U:1 -:1 F:1 -:1 U:1 -:1"], 2.0),
        (["-:3 N:1 -:2 N:1 U:1 -:2 N:2 -:2 F:1 -:1", "-:3 N:1 -:2 N:1 U:1 -:2 F:1 N:1 -:2 U:2"], 2.0),
        (["-:2 N:2 -:2 N:1 -:3 N:2 -:2 U:2", "-:2 N:2 -:2 N:1 -:3 N:2 -:1 N:1? U:2"], 1.5),
        (["N:1! -:2 N:2 -:1 U:1 -:2 N:1 -:1 N:2 -:1 F:1 -:1", "N:1! -:2 N:2 -:1 U:1 -:2 N:1 -:1 F:1 -:1 U:1 -:2"], 1.5),
        (["-:2 N:1 U:1 -:2 N:1 U:1 -:2 N:1 U:1 -:2 N:1 U:1", "-:2 N:1 U:1 -:2 N:2 -:2 N:1 U:1 -:2 F:1 U:1"], 1.0),
    ]);
    let step = r.pick(&[(walk[1], 2.0), ("-:2 N:1 N:1? -:2 N:2 -:2 F:1 -:1 F:1 U:1 -:2", 1.0), ("-:2 N:2 -:2 U:1 -:3 F:1 -:1 U:1 F:1 U:1 -:1", 1.0)]);
    let low = |n: usize| {
        let n8 = n;
        repeat(&(0..n).map(|b| {
            let n = h.slot(b as u32 * 16).bass;
            let bar = if n8 == 8 && b == 7 { step } else { walk[b % 2] };
            bar.replace('F', &pitch_name(n + 7)).replace('U', &pitch_name(n + 12)).replace('N', &pitch_name(n))
        }).collect::<Vec<_>>())
    };
    let comp: [&str; 2] = r.pick(&[
        (["-:3 *:1! -:2 *:2 -:2 *:1? -:5", "-:3 *:3! -:4 *:2? -:4"], 2.0),
        (["*:3! -:3 *:2? -:8", "-:2 *:2 -:2 *:2! -:2 *:2? -:4"], 2.0),
        (["*:2! -:1 *:2? -:1 *:2 -:8", "*:2! -:1 *:2? -:1 *:2 -:4 *:2? -:2"], 1.5),
        (["-:2 *:2! -:2 *:2? -:2 *:2 -:2 *:1? -:1", "-:2 *:2! -:2 *:2? -:2 *:2 -:4"], 1.0),
    ]);
    let stab = |n: usize| filled(&(0..n).map(|b| comp[b % 2]).collect::<Vec<_>>().join(" | "), &h.slots, |s| &s.keys);
    let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
    let hats = r.pick(&[("xoXoxoXoxoXoxoXo", 2.0), ("o.Xoo.Xoo.Xoo.Xo", 2.0), ("xoXxoxXoxoXxoxXo", 1.0), ("..Xo..Xo..Xo.oXo", 1.0)]);
    let ghost = r.pick(&[(".......o.o......", 2.0), (".......o.......o", 1.0), ("...o.....o......", 1.0)]);
    let hand = r.pick(&[("..x..x.o..x..o..", 2.0), ("x..x..o...x.o...", 1.5), ("...x..x..o.x..x.", 1.5)]);
    let hand_turn = r.pick(&[("..x..x.o..x.xoxx", 1.0), ("x..x..o.x.xx.ox.", 1.0), ("..x..x.o..xx.xx.", 1.0), ("x.xx..x.x.xx....", 1.0)]);
    let bell = r.pick(&[("..x...x..x....x.", 1.0), ("...x..x...x..x..", 1.0)]);
    let kick = "X...X...X...X...";
    // 여덟 마디의 가운데(넷째 마디 끝)에서 킥이 비고 북이 채운 뒤, 다섯째 마디를 심벌로 연다.
    let f = &mut Dice::new(seed("rhythm"), 23);
    let kick_gap = "X...X...X.......";
    let clap_mid = f.pick(&[("....x.......x..o", 2.0), ("....x..o....x...", 1.5), ("....x.......x.oo", 1.0)]);
    let hand_mid = f.pick(&[("..x..x.o..x..xox", 1.5), ("x..x..o...x.oxox", 1.5), ("...x..x..o.xo.xx", 1.0)]);
    let roll = f.pick(&[("........o.xox.Xx", 1.5), ("..........x.xxXx", 1.0), ("........x..x.xXx", 1.5)]);
    let clap = "....x.......x...";
    let clap_turn = r.pick(&[("....x..o....x..x", 1.0), ("....x.......x.o.", 1.0), ("....x.......x..x", 1.0), ("....x..x....x...", 1.0)]);
    let off = "..x...x...x...x.";
    let open = "X...............";

    let s = &mut Dice::new(seed("sound"), 4);
    let form = &mut Dice::new(seed("form"), 5);
    let deep = s.yes(0.45);
    let plan = form.pick(HOUSES);
    // 짧은 독주. 반복구가 지겨워질 때쯤 한 번만 자유롭게 말한다.
    let e = &mut Dice::new(seed("melody"), 12 + 1000 * salt);
    let (solo, _) = melody(e, &RIFFING, &h, None, 300);
    let reply = answer(e, &h, &tune, 69);

    let song = s.pick(&[("organ uni=2 det=5 spread=0.6 cut=3400 del=0.3 plt=0.3", 1.2), ("grand loose=6 cut=4200 plt=0.3 del=0.25 drive=0.12", 2.0), ("tine loose=6 s=0.45 cut=4600 drive=0.25 plt=0.35 del=0.3", 2.0)]);
    let keys = if deep { "tine loose=6 duck=0.65" } else { s.pick(&[("grand loose=6 cut=4800 duck=0.65 give=0.4 spread=1 det=5 plt=0.2", 2.0), ("organ uni=2 det=6 spread=0.9 duck=0.65 give=0.4", 1.0), ("dusk duck=0.6 give=0.4", 2.0)]) };
    let other = if song.starts_with("grand") { "tine rev=0 plt=0.35 del=0.4" } else { "vibes loose=0 late=0 rev=0 plt=0.35 del=0.4" };
    let bass = s.pick(&[("plum", 2.0), ("plum cut=360 env=1.4 res=0.1 drive=0.6", 1.0), ("finger duck=0.8 gate=0.8", 1.5), ("organ cut=1400 plt=0 duck=0.8 sub=0.6 hp=0 gate=0.8", 1.0)]);
    // 꼭대기의 가락: 앞 네 마디는 아는 반복구, 뒤 네 마디는 독주로 풀어 준다.
    let full: Vec<Tone> = tune.iter().filter(|t| t.at < 64).chain(solo.iter().filter(|t| t.at >= 64)).copied().collect();
    // 그 아래를 나란히 따라가는 둘째 목소리. 화음 안의 음만 짚는다.
    let twin: Vec<Tone> = full.iter().map(|t| {
        let s = h.slot(t.at);
        let p = (3..=9).map(|d| t.pitch - d).find(|p| s.chord.has(*p) && h.rough(t.at, *p) == 0).unwrap_or(t.pitch - 12);
        Tone { pitch: p, ..*t }
    }).collect();
    let insts = vec![
        inst("kick", "bang live=0.3 drive=0.3".to_string(), -12.2),
        inst("bass", bass.to_string(), -16.0),
        inst("stab", keys.to_string(), -18.0),
        layer("stab", "warm", "strings rev=0 plt=0.35 a=0.004 d=0.25 s=0.3 r=0.12 cut=1700 duck=0.5 give=0.5", -25.0),
        inst("song", format!("{song} front=1"), -18.6),
        layer("song", "glow", "tine oct=-1 s=0.5 cut=2600 drive=0.2 plt=0.3 duck=0.3", -22.0),
        layer("song", "haze", "strings rev=0 plt=0.6 a=0.02 r=0.25 cut=2600 duck=0.4", -27.0),
        inst("twin", format!("{song} front=1 pan=0.15"), -24.0),
        inst("reply", other.to_string(), -22.5),
        inst("pad", "strings rev=0 plt=0.55 cut=2200 duck=0.9 give=0.6 mud=-4".to_string(), -23.5),
        inst("clap", "clap live=0.8 rev=0 plt=0.2".to_string(), -18.5),
        inst("snap", "rim live=0.8 late=0 pan=0.2 plt=0.1".to_string(), -28.0),
        inst("hat", "metal live=1 loose=5 pan=0.2".to_string(), -26.0),
        inst("ohat", "metalo live=0.6".to_string(), -21.5),
        inst("shaker", "shaker live=1 loose=8 pan=-0.35".to_string(), -26.5),
        inst("conga", format!("conga live=1 tune={} pan=-0.3 plt=0.15", s.pick(&[(0, 1.0), (2, 1.0), (4, 1.0)])), -25.0),
        inst("bell", "cow live=0.4 tune=3 pan=0.35 del=0.2".to_string(), -32.0),
        inst("crash", "crash plt=0.3".to_string(), -25.0),
        inst("riser", "riser".to_string(), -28.0),
        inst("swell", "swell".to_string(), -26.0),
        inst("fill", "skin rev=0 plt=0.15 tune=2".to_string(), -21.0),
    ];
    let title = title(s, CLUB_A, CLUB_B);
    let bpm = if deep { s.between(118.0, 123.0) } else { s.between(122.0, 128.0) } as u32;
    let head = format!("title {title}\ntempo {bpm}\nswing {}\nloudness -9\nspace 1.4\nplate 1.8\npump 0.6\ndip 3.4\ndrums 0.35\nclip 2.5\nmulti 0.15\nmono 120\nwide 0.6\n", s.between(57.0, 62.0) as u32);
    let moves = format!("lfo   stab: cut {} {} tri 512\n", s.between(900.0, 1300.0) as u32, s.between(3200.0, 4800.0) as u32);
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        let m = n as u32;
        sheet.open(name, n);
        sheet.put("chords", Harmony::text(&h.bars[..n]));
        for word in words.split_whitespace() {
            let (part, text) = match word {
                "kick" => ("kick", phrase(n, kick, kick_gap, kick_gap)),
                // 마지막 마디에서 킥이 빠진다. 큰 드롭 대신 이 빈자리가 긴장이다.
                "hold" => ("kick", phrase(n, kick, kick_gap, open)),
                "pick" => ("kick", only(n, n - 1, "..........x...x.")),
                "end" => ("kick", phrase(n, kick, kick, open)),
                "bass" => ("bass", low(n)),
                "bass3" => ("bass", low(n - 1) + &format!(" | {}:3 -:13", pitch_name(h.slot(16 * (m - 1)).bass))),
                "step" => ("bass", only(n, n - 1, &format!("-:12 {}:2 -:2", pitch_name(h.slot(16 * (m - 1)).bass)))),
                "stab" => ("stab", stab(n)),
                "stablate" => ("stab", vec!["-"; n / 2].join(" | ") + " | " + &stab(n / 2)),
                "ring" => ("stab", filled(&(0..n).map(|b| if b + 1 == n { "*:12 -:4" } else { comp[b % 2] }).collect::<Vec<_>>().join(" | "), &h.slots, |s| &s.keys)),
                "song" => ("song", written(&tune, m, "v", false)),
                "songpeak" => {
                    sheet.put("twin", written(&twin, m, "", false));
                    ("song", written(&full, m, "v", false))
                }
                "kick5" => ("kick", (0..n).map(|b| if b < 4 { kick } else if b == 4 { open } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "clap4" => ("clap", (0..n).map(|b| if b < 4 { clap } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "kicklate" => ("kick", later(n, n / 2, kick)),
                "hatlate" => ("hat", later(n, n / 2, &hats)),
                "songhalf" => ("song", written(&tune, m / 2, "v", false) + &" | -".repeat(n / 2)),
                "solo" => ("song", written(&solo, m, "v", true)),
                "reply" => ("reply", written(&reply, m, "?", false)),
                "pad" => ("pad", pads(n)),
                "clap" => ("clap", phrase(n, clap, clap_mid, clap_turn)),
                "claplate" => ("clap", later(n, n / 2, clap)),
                "clap3" => ("clap", phrase(n, clap, clap, "-")),
                "snap" => ("snap", times(ghost, n)),
                "hat" => ("hat", times(&hats, n)),
                "hat3" => ("hat", phrase(n, &hats, &hats, "-")),
                "off" => ("ohat", phrase(n, off, off, "..x...x...x...xx")),
                "offlate" => ("ohat", later(n, n / 2, off)),
                "shaker" => ("shaker", times("oxooxooxooxoxoox", n)),
                "conga" => ("conga", phrase(n, hand, hand_mid, hand_turn)),
                "conga3" => ("conga", phrase(n, hand, hand, "-")),
                "bell" => ("bell", times(bell, n)),
                "crash" => ("crash", (0..n).map(|b| if b % 4 == 0 { open } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "rise" => ("riser", only(n, n - 1, open)),
                "swell" => ("swell", only(n, n - 1, open)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
        }
        if n == 8 && words.contains("clap ") {
            sheet.put("fill", only(n, 3, roll));
        }
        if *name == "out" {
            sheet.put("crash", only(n, n - 1, open));
        }
    }
    Song { head, insts, moves, body: sheet.done(), aim: Some(color::HOUSE), tone: [0.0; 5] }
}

/// 하우스의 독주. 짧게 몰아치다 숨을 쉰다.
const RIFFING: Style = Style {
    lengths: &[(1, 2.0), (2, 5.0), (3, 2.0), (4, 1.0), (6, 0.5)],
    lead: &[(0, 2.0), (2, 3.0), (3, 1.5), (4, 1.0)],
    rest: &[(2, 2.0), (4, 2.0), (6, 1.5)],
    low: 67,
    high: 86,
    dense: 5.6,
    push: 0.3,
    span: 14.0,
    forms: FORMS,
};

/// 하우스의 뼈대들.
const HOUSES: &[(Plan, f32)] = &[
    (&[
        ("in", 8, "kick claplate hat conga snap offlate stablate swell"),
        ("groove", 8, "hold bass stab conga clap snap hat off shaker crash rise"),
        ("hook", 8, "hold bass stab song conga clap snap hat off shaker crash swell"),
        ("air", 8, "pad stab songhalf shaker claplate step pick rise swell"),
        ("peak", 8, "kick bass stab pad songpeak reply conga bell clap snap hat off shaker crash"),
        ("out", 8, "kick5 bass3 ring clap4 hat conga3"),
    ], 2.0),
    // 반복구를 먼저 들려주고 비트가 들어온다.
    (&[
        ("open", 8, "stab song shaker hatlate conga kicklate swell"),
        ("groove", 8, "hold bass stab conga clap snap hat off shaker crash rise"),
        ("hook", 8, "hold bass stab song reply conga clap snap hat off shaker crash"),
        ("strip", 4, "bass clap shaker conga songhalf swell pick"),
        ("solo", 8, "hold bass stab solo clap snap hat off shaker crash swell"),
        ("peak", 8, "kick bass stab pad songpeak reply conga bell clap snap hat off shaker crash"),
        ("out", 8, "kick5 bass3 ring clap4 hat conga3"),
    ], 2.0),
    // 화음만으로 깊게 시작한다. 꼭대기 뒤에 독주로 한 번 더 간다.
    (&[
        ("open", 8, "pad stab shaker hatlate kicklate conga swell"),
        ("groove", 8, "hold bass stablate conga clap snap hat off shaker crash rise"),
        ("hook", 8, "hold bass stab song conga clap snap hat off shaker crash swell"),
        ("air", 8, "pad stab songhalf shaker claplate step pick rise swell"),
        ("peak", 8, "hold bass stab pad songpeak reply conga bell clap snap hat off shaker crash"),
        ("jam", 8, "kick bass stab pad solo conga bell clap snap hat off shaker crash"),
        ("out", 8, "kick5 bass3 ring clap4 hat conga3"),
    ], 1.5),
];

pub fn synthwave(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.pick(&[(4, 1.5), (5, 1.0), (6, 1.0), (7, 1.0), (9, 2.0), (11, 1.0), (0, 1.0), (2, 1.5)]);
    let root = [0, 3, 5, 7, 8, 10];
    let kinds = ["m", "", "m", "m", "", ""];
    let rich = ["m7", "add9", "m7", "m7", "maj7", "add9"];
    let line = g.pick(&[([0usize, 4, 1, 5], 4.0), ([4, 5, 0, 0], 1.5), ([0, 5, 4, 5], 2.0), ([4, 1, 5, 0], 2.0), ([0, 1, 5, 4], 1.5), ([0, 2, 4, 5], 1.5)]);
    // 두 번째 바퀴의 끝은 다른 화음으로 돌아 나온다.
    let last = g.pick(&[(line[3], 1.0), (3, 1.0), (5, 1.0)]);
    let bars: Vec<Bar> = (0..8)
        .map(|b| {
            let k = if b == 7 { last } else { line[b % 4] };
            vec![(name(tonic + root[k], if g.yes(0.35) { rich[k] } else { kinds[k] }), 16)]
        })
        .collect();
    let h = Harmony { slots: voice(&bars, [69, 60, 62], false, 28), tonic, minor: true, bars };
    let tune = hook::hook(&mut Dice::new(seed("melody"), 2 + 1000 * salt), &NEON, &h);

    let r = &mut Dice::new(seed("rhythm"), 3);
    // 빠른 곡인가는 전개가 정한다. 리듬 씨앗이 정하면 북만 새로 뽑아도 곡이 통째로 바뀐다.
    r.yes(0.35);
    let fast = Dice::new(seed("form"), 3).yes(0.35);
    let kick = r.pick(&[("X.......X.......", 2.0), ("X.......X.X.....", 2.0), ("X.....x.X.......", 1.5), ("X...X...X...X...", if fast { 4.0 } else { 0.7 })]);
    let snare = "....X.......X...";
    let eight = vec!["N:1 -:1 U:1 -:1"; 4].join(" ");
    let run = vec!["N:1! N:1 N:1 N:1"; 4].join(" ");
    let gallop = vec!["N:1! -:1 N:1 U:1"; 4].join(" ");
    let big = if r.yes(0.65) { run } else { gallop };
    let low = |bar: &str, n: usize| repeat(&rooted(&h, &vec![bar; n]).split(" | ").map(|s| s.to_string()).collect::<Vec<_>>());
    let wheel: &[usize] = r.pick(&[(&[0usize, 1, 2, 3, 2, 1, 2, 3][..], 2.0), (&[0, 2, 1, 3], 1.5), (&[3, 2, 1, 0], 1.0), (&[0, 1, 2, 3, 4, 3, 2, 1], 1.5)]);
    // 베이스가 8분이면 16분, 베이스가 16분이면 8분.
    let arp = |n: usize, long: usize| {
        let bars: Vec<String> = (0..n)
            .map(|b| {
                let s = h.slot(b as u32 * 16);
                let mut keys = s.keys.clone();
                keys.push(s.keys[0] + 12);
                keys.push(s.keys[1 % s.keys.len()] + 12);
                (0..16 / long).map(|k| format!("{}:{long}", pitch_name(keys[wheel[k % wheel.len()].min(keys.len() - 1)]))).collect::<Vec<_>>().join(" ")
            })
            .collect();
        repeat(&bars)
    };

    let s = &mut Dice::new(seed("sound"), 4);
    let form = &mut Dice::new(seed("form"), 5);
    let plan = form.pick(if fast { DRIVES } else { NIGHTS });
    let e = &mut Dice::new(seed("melody"), 12 + 1000 * salt);
    // 벌스에서 종소리가 가락의 조각을 먼저 들려주고, 후렴에서는 리드의 쉼에 답한다.
    let hint: Vec<Tone> = tune.iter().filter(|t| t.at % 64 < 32).copied().collect();
    let reply = answer(e, &h, &tune, 72);
    let shred = hook::hook(e, &SHRED, &h);
    // 마지막 후렴의 앞 네 마디: 같은 가락이되 긴 음의 끝을 화음을 타고 올려 다음 음으로 넘긴다.
    let bold: Vec<Tone> = tune.iter().filter(|t| t.at < 64).flat_map(|t| {
        let s = h.slot(t.at);
        let up = |p: i32| (p + 3..=p + 9).find(|q| s.chord.has(*q));
        match (t.len >= 6, up(t.pitch)) {
            (true, Some(a)) if a <= 86 => vec![Tone { len: t.len - 4, ..*t }, Tone { at: t.at + t.len - 4, len: 2, pitch: a }, Tone { at: t.at + t.len - 2, len: 2, pitch: up(a).filter(|b| *b <= 86).unwrap_or(t.pitch) }],
            _ => vec![*t],
        }
    }).collect();
    // 마지막 후렴에서 리드 아래를 나란히 따라가는 둘째 목소리. 화음 안의 음만 짚는다.
    let full: Vec<Tone> = bold.iter().filter(|t| t.at < 64).chain(shred.iter().filter(|t| t.at >= 64)).copied().collect();
    let twin: Vec<Tone> = full.iter().map(|t| {
        let s = h.slot(t.at);
        let p = (3..=9).map(|d| t.pitch - d).find(|p| s.chord.has(*p)).unwrap_or(t.pitch - 12);
        Tone { pitch: p, ..*t }
    }).collect();
    let lead = s.pick(&[("aurora uni=6 det=12 spread=0.8 a=0.012 r=0.18 glide=0.05 vib=20 vibd=0.35 cut=3400 duck=0.12 plt=0.36 del=0.32", 2.0), ("glow uni=5 det=11 cut=3000 drive=0.3 sub=0.1", 1.5), ("ember uni=5 det=11 spread=0.75 cut=2100 duck=0.12 plt=0.36 del=0.32", 1.5)]);
    let insts = vec![
        inst("kick", "bang live=0 drive=0.35".to_string(), -13.8),
        inst("snare", "snap live=0.2 tune=-3 gat=1 plt=0.15 pres=2 drive=0.3".to_string(), -14.4),
        inst("tom", "tom live=0.3 rev=0 gat=0.8 drive=0.2".to_string(), -16.8),
        inst("bass", format!("coil drive=0.3 duck=0.45 cut={} sub=0.28", s.between(320.0, 500.0) as u32), -15.8),
        layer("bass", "growl", "roll uni=4 det=14 spread=0.9 sub=0 a=0.001 d=0.16 s=0.3 r=0.03 gate=0.8 cut=900 env=1.6 envd=0.1 hp=260 drive=0.3 duck=0.45", -22.0),
        inst("lead", format!("{lead} front=1"), -17.4),
        layer("lead", "halo", "super oct=1 det=16 hp=900 cut=5500 duck=0.2 plt=0.45", -29.5),
        layer("lead", "chest", "lead uni=3 det=9 spread=0.6 oct=-1 a=0.01 r=0.15 glide=0.06 rev=0 dly=0 cut=1900 hp=150 plt=0.25 duck=0.3", -20.5),
        inst("twin", "aurora uni=5 det=12 spread=1 a=0.015 r=0.15 glide=0.05 vib=16 vibd=0.35 cut=2800 duck=0.15 plt=0.35 del=0.25 give=0.3".to_string(), -21.5),
        inst("bell", "chime rev=0 plt=0.4 del=0.45 pan=-0.2 give=0.4".to_string(), -22.5),
        inst("arp", "dusk uni=4 det=12 spread=1 d=0.26 s=0.12 r=0.14 cut=1100 env=2.2 envd=0.16 duck=0.3 give=0.5 del=0.4 delt=3 plt=0.25".to_string(), -21.5),
        inst("pad", "aurora a=0.18 r=0.7 cut=2400 env=0.5 envd=1.2 cho=0.5 plt=0.5 del=0 duck=0.3 give=0.7 mud=-2".to_string(), -20.0),
        inst("stab", "brass uni=5 det=12 spread=1 rev=0 plt=0.3 duck=0.3 give=0.6 mud=-2".to_string(), -21.5),
        inst("hat", "hat live=0.2".to_string(), -26.5),
        inst("ohat", "ohat live=0.2 rev=0 plt=0.08".to_string(), -26.5),
        inst("crash", "crash plt=0.4".to_string(), -23.5),
        inst("fall", "boom".to_string(), -23.0),
        inst("riser", "riser".to_string(), -28.0),
        inst("swell", "swell".to_string(), -25.0),
    ];
    let title = title(s, ROAD_A, ROAD_B);
    let bpm = if fast { s.between(118.0, 130.0) } else { s.between(88.0, 108.0) } as u32;
    let head = format!("title {title}\ntempo {bpm}\nloudness -9\nspace 2.4\nplate 2.8\npump 0.25\ndip 2.4\ndrums 0.4\nclip 2.5\nmulti 0.2\nmono 120\nwide 0.6\n");
    let moves = format!("lfo   arp: cut 500 {} tri 384\nlfo   pad: cut 1500 3600 tri 512\n", s.between(2400.0, 3600.0) as u32);
    let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
    let hit = r.pick(&[("*:3! -:3 *:2 -:8", 1.5), ("*:6! -:10", 1.0), ("*:3! *:3 *:2 -:8", 1.0)]);
    let stab = |n: usize| filled(&times(hit, n), &h.slots, |s| &s.wall);
    let hats = "X.o.x.o.X.o.x.o.";
    let snare_turn = r.pick(&[("....X.......X.X.", 1.0), ("....X.....X.X...", 1.0), (snare, 1.0)]);
    let fill = r.pick(&[("........X.x.X.x.", 1.0), ("........X..x..X.", 1.5), ("....X..x..X.x.X.", 1.0), ("............X.X.", 1.0), ("....X.X.X.X.X.X.", 0.7)]);
    let open = "X...............";
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        let m = n as u32;
        sheet.open(name, n);
        sheet.put("chords", Harmony::text(&h.bars[..n]));
        for word in words.split_whitespace() {
            let (part, text) = match word {
                "kick" => ("kick", times(kick, n)),
                "one" => ("kick", only(n, 0, open)),
                "pulse" => ("kick", phrase(n, "X...X...X...X...", "X...X...X...X...", "X...X...X.......")),
                "snare" => ("snare", phrase(n, snare, snare_turn, snare)),
                "snarelate" => ("snare", later(n, n / 2, snare)),
                "hat" => ("hat", times(hats, n)),
                "hatfull" => ("hat", times("xoxoxoxoxoxoxoxo", n)),
                "off" => ("ohat", times("..x...x...x...x.", n)),
                "bass" => ("bass", low(&eight, n)),
                "bass3" => ("bass", low(&eight, n - 1) + " | -"),
                "big" => ("bass", low(&big, n)),
                "arp" => ("arp", arp(n, 1)),
                "arplate" => ("arp", vec!["-"; n / 2].join(" | ") + " | " + &arp(n, 1).split(" | ").skip(n / 2).collect::<Vec<_>>().join(" | ")),
                // 네 마디는 낮은 옥타브에서 느리게, 다음 네 마디는 제자리에서 빠르게.
                "climb" => ("arp", arp(4, 2) + " | " + &arp(n, 1).split(" | ").skip(4).collect::<Vec<_>>().join(" | ")),
                "basslate" => ("bass", vec!["-"; n / 2].join(" | ") + " | " + &low(&eight, n).split(" | ").skip(n / 2).collect::<Vec<_>>().join(" | ")),
                "pulselate" => ("kick", later(n, n / 2, "X...X...X...X...")),
                "hatlate" => ("hat", later(n, n / 2, hats)),
                "drums4" => ("kick", (0..n).map(|b| if b < 4 { kick } else if b == 4 { open } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "snare4" => ("snare", (0..n).map(|b| if b < 4 { snare } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "twin" => ("twin", written(&twin, m, "", true)),
                "arp8" => ("arp", arp(n, 2)),
                "pad" => ("pad", pads(n)),
                "stab" => ("stab", stab(n)),
                "lead" => ("lead", written(&tune, m, "v", true)),
                // 마지막 후렴은 앞 네 마디만 같고, 뒤는 독주로 터뜨린다.
                "burst" => ("lead", written(&bold, 4, "v", true) + " | " + &written(&shred, 8, "v", true).split(" | ").skip(4).collect::<Vec<_>>().join(" | ")),
                "shred" => ("lead", written(&shred, m, "v", true)),
                "hint" => ("bell", written(&hint, m, "", false)),
                "reply" => ("bell", written(&reply, m, "", false)),
                "tom" => ("tom", only(n, n - 1, fill)),
                "toms" => ("tom", (0..n).map(|b| if b % 4 == 3 { fill } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "hatrun" => ("hat", times("XoxxXoxoXoxxXoxo", n)),
                "crash" => ("crash", (0..n).map(|b| if b % 8 == 0 { open } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "crash2" => ("crash", (0..n).map(|b| if b % 4 == 0 { open } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "fall" => ("fall", only(n, 0, open)),
                "rise" => ("riser", only(n, n - 1, open)),
                "swell" => ("swell", only(n, n - 1, open)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
        }
    }
    Song { head, insts, moves, body: sheet.done(), aim: Some(color::WAVE), tone: [0.0; 5] }
}

/// 기타처럼 몰아치는 독주. 여덟분음표로 달리다 길게 끈다.
const SHRED: Voice = Voice {
    say: &[("x-x-x-x-x---x-x-", 2.0), ("x---x-x-x-x-x---", 2.0), ("x-xxx-x-x-x-x---", 1.0), ("x--x--x-x-x-x-x-", 1.5)],
    breathe: &[("x-----------....", 2.0), ("x-x-x-------....", 2.0), ("x--x--x-----....", 1.5)],
    close: &[("x---x-----------", 2.0), ("x-x-x-----------", 1.0)],
    low: 65,
    high: 82,
    jump: &[(3, 2.0), (4, 3.0), (5, 1.5)],
    stay: 1.0,
    fresh: 0.5,
};

/// 느린 밤길의 뼈대들. 아르페지오가 쌓이며 열리고, 마지막은 네 마디 더 달린 뒤에 어두워진다.
const NIGHTS: &[(Plan, f32)] = &[
    (&[
        ("in", 8, "climb pad basslate pulselate hatlate fall rise tom swell"),
        ("verse", 8, "kick snare hat bass climb pad hint crash rise tom"),
        ("chorus", 8, "kick snare hat off big lead reply arp8 pad crash fall tom"),
        ("night", 4, "hint pad arp8 fall rise tom swell"),
        ("last", 8, "kick snare hatrun off big burst twin reply stab arp pad crash2 fall toms"),
        ("out", 8, "drums4 snare4 hat bass3 arp pad crash"),
    ], 2.0),
    (&[
        ("call", 4, "lead pad arp8 swell tom"),
        ("verse", 8, "kick snare hat bass climb pad hint crash fall rise tom"),
        ("chorus", 8, "kick snare hat off big lead reply arp8 pad crash fall"),
        ("night", 4, "hint pad arp fall rise tom swell"),
        ("last", 8, "kick snare hatrun off big burst twin stab arp pad crash2 fall toms"),
        ("out", 8, "drums4 snare4 hat bass3 arp pad hint crash"),
    ], 1.5),
];

/// 달리는 쪽의 뼈대들.
const DRIVES: &[(Plan, f32)] = &[
    (&[
        ("in", 8, "climb pad basslate pulselate hatlate fall rise tom swell"),
        ("verse", 8, "kick snare hat bass climb pad hint crash fall rise tom"),
        ("chorus", 8, "kick snare hatfull off big lead reply arp8 pad crash fall tom"),
        ("solo", 8, "kick snare hatfull off big shred stab pad crash fall swell"),
        ("night", 4, "hint pad arp8 fall rise tom swell"),
        ("last", 8, "kick snare hatrun off big burst twin reply stab arp pad crash2 fall toms"),
        ("out", 8, "drums4 snare4 hat bass3 arp pad crash"),
    ], 2.0),
    (&[
        ("call", 4, "lead pad arp8 rise swell"),
        ("run", 4, "pulse bass arp8 hat crash fall tom"),
        ("verse", 8, "kick snare hat off bass climb pad hint crash tom rise"),
        ("chorus", 8, "kick snare hatfull off big lead reply arp8 pad crash fall"),
        ("night", 4, "hint pad arp8 fall rise swell tom"),
        ("last", 8, "kick snare hatrun off big burst twin reply stab arp pad crash2 fall toms"),
        ("out", 8, "drums4 snare4 hat bass3 arp pad crash"),
    ], 1.5),
];
