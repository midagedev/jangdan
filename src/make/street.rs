//! 트랩과 드럼 앤 베이스. 하나는 비우고 하나는 구른다.

use super::color;
use super::more::{hits, layer, rooted, times};
use super::*;

const COOL_A: &[&str] = &["Neon", "Cold", "Black", "Twisted", "Late Night", "Silver", "Hollow", "Wet"];
const COOL_B: &[&str] = &["Parking Lot", "Shadow", "Chain", "Fog", "Traffic Light", "Subway", "Glass", "Chessboard"];
const AIR_A: &[&str] = &["Dawn", "Glass", "After Rain", "Blue", "Silent", "Last", "Flowing", "Faraway"];
const AIR_B: &[&str] = &["Expressway", "Riverside", "Runway", "Bus Stop", "Sea", "Ridge", "Stairway", "Train"];

/// 네댓 음만 도는 두 마디 고리. 네 마디째와 여덟 마디째만 끝이 다르다.
fn riff(d: &mut Dice, h: &Harmony, set: &[i32], low: i32) -> Vec<Tone> {
    let base = low + (h.tonic - low).rem_euclid(12);
    let mut keys: Vec<i32> = Vec::new();
    for o in [-12, 0, 12] {
        keys.extend(set.iter().map(|s| base + o + s).filter(|p| (low..low + 17).contains(p)));
    }
    let one = d.pick(&[("x..x..x.....x...", 2.0), ("x...x.x...x.....", 2.0), ("..x.x...x..x....", 1.0), ("x..x....x.x.....", 1.5), ("x.x.x...x.......", 1.5)]);
    let two = d.pick(&[("x..x..x.........", 2.0), ("x.....x...x.....", 1.5), ("..x.x...x.......", 1.0), ("x..x..x.x.x.....", 1.0)]);
    let tail = d.pick(&[("x..x..x.x.x.x...", 1.0), ("x...x...x..x..x.", 1.0), ("x.x.x.x.x.......", 1.0)]);
    // 음의 차례도 고리다. 붙은 두 음을 오가다가 한 번 뛴다.
    let mid = keys.len() / 2;
    let mut walk = Vec::new();
    let mut k = mid as i32;
    for i in 0..16 {
        walk.push(k);
        k += d.pick(&[(1, 3.0), (-1, 3.0), (2, 0.8), (-2, 0.8), (0, if i % 4 == 0 { 0.2 } else { 1.0 })]);
        if k < 0 || k >= keys.len() as i32 {
            k = mid as i32;
        }
    }
    let mut out: Vec<Tone> = Vec::new();
    for b in 0..8u32 {
        let cells = if b % 2 == 0 { one } else if b % 4 == 3 { tail } else { two };
        let from = if b % 2 == 0 { 0 } else { one.matches('x').count() };
        let on: Vec<u32> = cells.chars().enumerate().filter(|c| c.1 == 'x').map(|c| c.0 as u32).collect();
        for (i, at) in on.iter().enumerate() {
            let here = b * 16 + at;
            let len = (on.get(i + 1).copied().unwrap_or(16) - at).min(4);
            let want = keys[walk[(from + i) % 16] as usize];
            // 화음과 반음으로 부딪치면 고리 안의 다른 음으로.
            let fits = |p: i32| (0..len).all(|c| h.rough(here + c, p) < 9);
            let pitch = if fits(want) { want } else { keys.iter().copied().filter(|p| fits(*p)).min_by_key(|p| (p - want).abs()).unwrap_or(want) };
            if fits(pitch) {
                out.push(Tone { at: here, len, pitch });
            }
        }
    }
    out
}

pub fn trap(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.pick(&[(4, 1.0), (5, 2.0), (6, 1.0), (7, 2.0), (8, 1.0), (9, 1.0), (2, 1.0)]);
    // 화음은 거의 서 있다. 두 마디에 한 번 움직인다.
    let line: [(i32, &str); 4] = g.pick(&[
        ([(0, "m"), (0, "m"), (8, "maj7"), (8, "")], 2.5),
        ([(0, "m"), (0, "m"), (5, "m"), (3, "")], 1.5),
        ([(0, "m"), (8, ""), (5, "m"), (7, "m")], 1.5),
        ([(0, "m"), (0, "m"), (1, "maj7"), (1, "")], 1.5),
        ([(0, "m"), (0, "m"), (0, "m"), (10, "")], 1.0),
    ]);
    let bars: Vec<Bar> = line.iter().chain(&line).map(|(r, k)| vec![(name(tonic + r, k), 16)]).collect();
    let h = Harmony { slots: voice(&bars, [67, 57, 62], false, 29), tonic, minor: true, bars };
    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let set: &[i32] = d.pick(&[(&[0, 3, 7, 8][..], 2.0), (&[0, 2, 3, 7], 2.0), (&[0, 3, 5, 7, 10], 1.5), (&[0, 1, 3, 7], if line[2].0 == 1 { 2.0 } else { 0.3 })]);
    let tune = riff(d, &h, set, 67);
    let reply: Vec<Tone> = riff(d, &h, set, 79).into_iter().filter(|t| t.at / 16 % 2 == 1 && !tune.iter().any(|x| x.at == t.at)).collect();

    let r = &mut Dice::new(seed("rhythm"), 3);
    let low: &[((&str, &[usize]), f32)] = &[
        (("N:7 -:3 N:6", &[0, 10]), 3.0),
        (("N:6 N:2 -:2 N:6", &[0, 6, 10]), 3.0),
        (("N:3 N:4 -:3 N:6", &[0, 3, 10]), 2.0),
        (("N:7 -:3 N:4 N:2", &[0, 10, 14]), 1.5),
        (("N:7 -:4 N:3 N:2", &[0, 11, 14]), 1.5),
    ];
    let bend: &[((&str, &[usize]), f32)] = &[(("N:6 N:2 -:2 N:4~ U:2", &[0, 6, 10]), 2.0), (("N:7 -:3 N:2 N:2~ U:2", &[0, 10, 12]), 2.0)];
    let (a, b, c) = (r.pick(low), r.pick(low), r.pick(bend));
    // 미끄러짐은 여덟 마디에 한 번.
    let busy = [a, b, a, r.pick(low), a, b, a, c];
    let wild = [b, a, r.pick(low), c, b, a, b, r.pick(bend)];
    let slow = [a; 8].map(|x| if x.1.len() > 2 { ("N:7 -:3 N:6", &[0usize, 10][..]) } else { x });
    let deep = |of: &[(&str, &[usize]); 8]| (rooted(&h, &of.map(|x| x.0)), repeat(&of.map(|x| hits(x.1))));
    let ((low_a, kick_a), (low_b, kick_b), (low_c, kick_c)) = (deep(&busy), deep(&slow), deep(&wild));
    // 열여섯 칸을 여린 손과 센 손이 나눠 채운다. 두 마디가 서로 다르고 넷째 마디는 숨을 쉰다.
    let (plain, other) = r.pick(&[(("X.o.x.ooX.o.x.oo", "X.oox.o.X.ooxoo."), 2.0), (("X.oxo.xoX.oxo.x.", "X.oxo.x.X.xo.oxo"), 1.5), (("X.oox.o.x.oox.oo", "X.o.xoo.X.o.xoxo"), 1.5)]);
    let dense = r.pick(&[("XoxoXoxoXoxoXoxo", 1.0), ("X.oox.ooX.ooxoxo", 1.5), ("XooxooXoXooxooXo", 1.0)]);
    let hat = repeat(&[plain, other, plain, dense, plain, other, dense, plain].map(|x| x.to_string()));
    let thick = repeat(&[dense, other, dense, plain, dense, other, dense, other].map(|x| x.to_string()));
    // 쪼개기는 다른 높이의 하이햇이 맡는다. 네 마디에 한 번.
    let roll = r.pick(&[("..............33", 2.0), ("......33........", 1.5), ("............2244", 1.5), ("......4.......3.", 1.0)]);
    let last = r.pick(&[("............3344", 1.0), ("..........2.44..", 1.0), ("............6.3.", 0.7)]);
    let near = r.pick(&[("......3.........", 1.0), ("..........3.....", 1.0), ("..............4.", 1.0)]);
    let rolls = format!("- | {roll} | {near} | {last} | - | {roll} | {near} | {last}");
    let click = r.pick(&[("......o........o", 1.0), ("...o..........o.", 1.0), ("o......o......o.", 1.0), ("-", 1.0)]);

    // 넷째 마디의 끝을 채우는 손북. 스네어는 늘 셋째 박 하나다.
    let hand = r.pick(&[("..........x.xx.x", 1.0), ("............xxox", 1.5), ("........x..x..x.", 1.0)]);
    let skin = r.pick(&[("...o......o.....", 1.0), (".......o.....o..", 1.0), ("..o.........o..o", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    // 앞의 음색 뒤에 흐린 그림자를 겹쳐 한 겹짜리 건반처럼 들리지 않게 한다.
    let (lead, shade) = s.pick(&[
        (("phonk plt=0.2", "ember oct=-1 cut=1300 del=0"), 1.2),
        (("lantern", "choir a=0.03 r=0.3 cut=2400 plt=0.7"), 2.5),
        (("ember del=0.35 plt=0.4", "lantern oct=1 cut=3000"), 1.5),
        (("chime rev=0 plt=0.45 dly=0 del=0.35 loose=6", "ember a=0.02 cut=1100 del=0 plt=0.4"), 1.5),
        (("grand cut=2800 plt=0.45 del=0.25 loose=8", "choir a=0.03 r=0.3 cut=1900 plt=0.7"), 1.5),
    ]);
    let other = s.pick(&[("neon cut=2600 plt=0.4 del=0.3 vib=12 drive=0.3", 1.5), ("chops oct=-1 plt=0.45 del=0.35 cut=4000", 1.5), ("rhodes a=0.004 cut=3400 rev=0 plt=0.4 del=0.3 drive=0.3", 1.5)]);
    let cow = lead.starts_with("phonk");
    let insts = vec![
        inst("lead", format!("{lead} front=1 pres=-3 drive=0.15 cho=0.2 duck=0"), if cow { -20.0 } else { -20.2 }),
        layer("lead", "shade", &format!("{shade} duck=0"), -24.0),
        inst("flip", format!("{other} front=1 pres=-2 duck=0"), -20.5),
        inst("top", "glass rev=0 plt=0.6 cut=4500 pres=-3".to_string(), -29.0),
        inst("reply", if cow { "choir a=0.02 r=0.2 duck=0" } else { "glass rev=0 plt=0.5 del=0.4" }.to_string(), -25.5),
        inst("bed", s.pick(&[("grand cut=1800 plt=0.4 give=0.6 mud=-3", 1.0), ("gem cut=500 plt=0.4 del=0.3 give=0.6 duck=0", 1.0), ("harp rev=0 plt=0.5 cut=2600 give=0.6 mud=-3", 1.0)]).to_string(), -28.5),
        inst("dark", "choir cut=1700 plt=0.7 give=0.7 mud=-3 duck=0".to_string(), -26.0),
        layer("dark", "warm", "aurora a=0.25 r=0.8 cut=1300 env=0 plt=0.6 mud=-3 duck=0", -27.5),
        inst("bell", "lantern d=0.7 cut=3000 plt=0.55 del=0.4 give=0.6 mud=-3 duck=0".to_string(), -25.0),
        inst("low", format!("b808 duck=0.55 drive={}", if cow { 0.95 } else { 0.75 }), -12.4),
        inst("kick", "bang live=0.3 hp=38 pres=3".to_string(), -15.8),
        inst("snare", "snap live=0.5 tune=1 plt=0.1 pres=2".to_string(), -18.8),
        layer("snare", "clap", "clap live=0.6 rev=0 plt=0.16 cho=0.4", -18.5),
        inst("hat", "metal live=1 pan=0.15".to_string(), -26.0),
        inst("rolls", "metal live=0.5 tune=-4 pan=-0.35".to_string(), -28.0),
        inst("ohat", "metalo pan=0.25".to_string(), -28.0),
        inst("click", "rim live=0.6 late=0 pan=0.4 plt=0.25".to_string(), -29.0),
        inst("skin", "conga live=1 tune=-2 pan=-0.3 plt=0.2".to_string(), -27.0),
        inst("tom", "tom live=0.7 plt=0.2".to_string(), -24.0),
        inst("hey", "chops oct=-1 plt=0.4 duck=0".to_string(), -28.0),
        inst("crash", "crash rev=0 plt=0.3 cho=0.4".to_string(), -27.0),
        inst("back", "swell".to_string(), -27.0),
        inst("fall", "boom".to_string(), -25.0),
    ];
    let title = title(s, COOL_A, COOL_B);
    let head = format!("title {title}\ntempo {}\nloudness -8.5\nswing {}\nspace 1.4\nplate 2.1\npump 0\ndip 1.2\ndrums 0.35\nclip 2\nmulti 0.4\nmono 140\nwide 0.5\n", s.between(130.0, 148.0) as u32, s.between(51.0, 55.0) as u32);
    let mut moves = format!("lfo   low: drive 0.4 {} sine 128\nlfo   bed: cut 700 3200 tri 256\n", if cow { 1.0 } else { 0.85 });
    moves += &format!("arp   bed: {} 2 2 {}\n", s.pick(&[("updown", 2.0), ("up", 1.0), ("down", 1.0)]), s.pick(&[("x", 1.0), ("xx.xx.x.", 1.5), ("x.xx", 1.0)]));
    // 종이 화음을 타고 구른다. 곡의 문을 열고 마지막 훅에서 돌아온다.
    moves += &format!("arp   bell: {} 2 1 {}\n", s.pick(&[("updown", 2.0), ("up", 1.5)]), s.pick(&[("x", 1.0), ("x.xx.xx.", 1.5), ("xx.x", 1.0)]));
    moves += "lfo   bell: cut 1500 4200 tri 256\n";
    let (first, all) = (Harmony::text(&h.bars[..4]), Harmony::text(&h.bars));
    let snare = "........X.......";
    let hey = |n: usize| {
        let bars: Vec<String> = (0..n as u32)
            .map(|b| {
                // 그 화음에서 으뜸음에 가장 가까운 음으로 외친다.
                let want = 60 + h.tonic.rem_euclid(12);
                let clean = |p: &i32| (0..2).all(|c| h.rough(b * 16 + 4 + c, p - 12) == 0) && !h.slot(b * 16).pad.iter().any(|q| (q - p).rem_euclid(12) == 1 || (p - q).rem_euclid(12) == 1);
                match (want - 6..want + 7).filter(clean).min_by_key(|p| (p - want).abs()) {
                    Some(p) if b % 2 == 1 => format!("-:4 {}:2 -:10", pitch_name(p)),
                    _ => "-".to_string(),
                }
            })
            .collect();
        repeat(&bars)
    };
    let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
    let half: Vec<Tone> = tune.iter().filter(|t| t.at / 16 % 4 < 2).copied().collect();
    let rest: Vec<Tone> = tune.iter().filter(|t| t.at / 16 % 4 >= 2).copied().collect();
    let head4: Vec<Tone> = tune.iter().filter(|t| t.at < 64).copied().collect();
    let high: Vec<Tone> = tune.iter().map(|t| Tone { pitch: t.pitch + 12, ..*t }).collect();
    let turned = riff(d, &h, set, 65);
    // 구간의 마지막 마디: 뒤 반을 비우고 거꾸로 감기는 심벌 하나만 둔다.
    let cut = |p: &str| {
        let mut bars: Vec<String> = Vec::new();
        for b in p.split(" | ") {
            bars.push(if b == "%" { bars[bars.len() - 1].clone() } else { b.to_string() });
        }
        let last = bars.len() - 1;
        bars[last] = format!("{}........", &bars[last][..8]);
        repeat(&bars)
    };
    let open = "X............... | - | - | - | - | - | - | -";
    let bells = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.wall);
    let mut body = format!("\n[in 4]\nchords: {first}\nbell: {}\ndark: {}\nrolls: - | - | - | {last}\nback: - | - | - | x...............\n", bells(4), pads(4));
    body += &format!("\n[in_slow 8]\nchords: {all}\nbell: {}\ndark: {}\nlead: - | - | - | - | {}\nclick: {}\nskin: - | - | - | - | {}\nback: - | - | - | - | - | - | - | x...............\n", bells(8), pads(8), written(&tune, 8, "v", false).split(" | ").skip(4).collect::<Vec<_>>().join(" | "), times(click, 8), times(skin, 4));
    // 훅의 앞 여덟 마디는 비어 있고, 뒤로 갈수록 대답과 손북이 는다.
    let hook = |n: &str, step: usize| {
        let (low, kick) = if step == 2 { (&low_c, &kick_c) } else { (&low_a, &kick_a) };
        let hat = if step > 0 { &thick } else { &hat };
        let mut out = format!(
            "\n[{n} 8]\nchords: {all}\nlead: {}\nlow: {low}\nkick: {kick}\nsnare: {}\nhat: {}\nrolls: {rolls}\nohat: - | ......x......... | - | - | - | ......x......... | - | -\nclick: {}\nhey: {}\ntom: - | - | - | {} | - | - | - | {}\ncrash: {open}\nfall: {open}\n",
            written(&tune, 8, "v", false), times(snare, 8), cut(hat), times(click, 8), hey(8), if step > 0 { hand } else { "-" }, hand
        );
        // 드롭에도 뒤에 넓은 화음이 서 있다.
        out += &format!("dark: {}\n", pads(8));
        if step > 0 {
            out += &format!("reply: {}\nskin: {}\n", written(&reply, 8, "", false), times(skin, 8));
        }
        if step == 2 {
            // 마지막 훅에서만 가락이 한 옥타브 위로도 울린다.
            out += &format!("top: {}\n", written(&high, 8, "?", false));
            out += &format!("bell: {}\n", bells(8));
        }
        out
    };
    body += &hook("drop", 0);
    body += &hook("drop_more", 1);
    body += &format!(
        "\n[verse 8]\nchords: {all}\nlead: {}\nreply: {}\nbed: {}\nlow: {low_b}\nkick: {kick_b}\nsnare: {}\nhat: {}\nclick: {}\nskin: {}\nback: - | - | - | - | - | - | - | x...............\n",
        written(&half, 8, "?", false), written(&rest, 8, "", false), filled(&times("*:16", 8), &h.slots, |s| &s.keys), times(snare, 8), cut(&times(plain, 8)), times(click, 8), times(skin, 8)
    );
    // 판이 바뀐다: 다른 목소리, 다른 가락, 가장 많이 미끄러지는 808.
    body += &format!(
        "\n[drop_turn 8]\nchords: {all}\nflip: {}\nlow: {low_c}\nkick: {kick_c}\nsnare: {}\nhat: {}\nrolls: {rolls}\nskin: {}\ntom: - | - | - | {hand} | - | - | - | {hand}\ncrash: {open}\nfall: {open}\n",
        written(&turned, 8, "v", false), times(snare, 8), cut(&times(plain, 8)), times(skin, 8)
    );
    body += &format!("\n[break 4]\nchords: {first}\nbell: {}\ndark: {}\nhey: {}\nhat: {} | -\nrolls: - | - | - | {last}\nback: - | - | - | x...............\nfall: X............... | - | - | -\n", bells(4), pads(4), hey(4), times(plain, 3));
    let peak = hook("peak", 2);
    // 마지막 여덟 마디: 앞 넷은 종 가락, 뒤 넷은 다른 목소리가 이어받는다.
    let answer: Vec<Tone> = turned.iter().filter(|t| t.at >= 64).copied().collect();
    let front: Vec<Tone> = tune.iter().filter(|t| t.at < 64).copied().collect();
    let over: Vec<Tone> = high.iter().filter(|t| t.at < 64).copied().collect();
    let last_hook: Vec<String> = peak
        .trim_start()
        .lines()
        .filter(|l| !l.starts_with("reply:"))
        .map(|l| {
            if l.starts_with('[') {
                "[peak_last 8]".to_string()
            } else if l.starts_with("lead:") {
                format!("lead: {}\nflip: {}", written(&front, 8, "v", false), written(&answer, 8, "v", false))
            } else if l.starts_with("top:") {
                format!("top: {}", written(&over, 8, "?", false))
            } else {
                l.to_string()
            }
        })
        .collect();
    body += &peak;
    body += &format!("\n{}\n", last_hook.join("\n"));
    body += &format!("\n[out 4]\nchords: {first}\nlead: {}\ndark: {}\nlow: {} | - | - | -\nkick: X............... | - | - | -\n", written(&head4, 4, "?", false), pads(4), rooted(&h, &["N:16"]));
    body += Dice::new(seed("form"), 5).pick(&[
        ("\nplay in drop drop_more verse break peak peak_last out\n", 2.0),
        ("\nplay in_slow drop verse drop_turn break peak peak_last out\n", 2.0),
        ("\nplay in verse drop break drop_turn peak peak_last out\n", 1.5),
        ("\nplay in_slow drop drop_more break drop_turn peak peak_last out\n", 1.5),
        ("\nplay in drop_turn verse drop break peak peak_last out\n", 1.0),
    ]);
    Song { head, insts, moves, body, aim: Some(color::TRAP), tone: [0.0; 5] }
}

/// 브레이크 한 벌: 킥, 스네어, 두 마디에 걸쳐 바뀌는 여린 손.
struct Break {
    kick: &'static str,
    snare: &'static str,
    soft: [&'static str; 2],
}

const BREAKS: &[(Break, f32)] = &[
    (Break { kick: "X.........x.....", snare: "....X.......X...", soft: ["o......x.x.....x", "..o....x.x....ox"] }, 3.0),
    (Break { kick: "X.x.......xx....", snare: "....X.......X...", soft: [".......x.o.....x", "......ox.x.....o"] }, 2.0),
    (Break { kick: "X.x.......x.....", snare: "....X.......X...", soft: [".......x.xo...x.", "...o...x.xo...xo"] }, 1.5),
    (Break { kick: "X......x..x.....", snare: "....X.......X...", soft: ["......x..x.....x", "..o...x..x....ox"] }, 1.0),
    // 뒤의 큰 스네어가 반 박 밀린다. 넷째 박은 여린 손이 지킨다.
    (Break { kick: "X.x.......x.....", snare: "....X.........X.", soft: [".......x.x..x...", ".......x.x.ox..x"] }, 1.0),
];

/// 네 칸짜리 덩어리의 차례를 바꾼다.
fn chopped(bar: &str, order: [usize; 4]) -> String {
    order.iter().map(|k| &bar[k * 4..k * 4 + 4]).collect()
}

pub fn dnb(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.pick(&[(4, 1.0), (5, 1.5), (7, 1.5), (9, 1.0), (10, 1.0), (0, 1.0), (2, 1.0)]);
    // 재즈 화음이 두 마디에 한 번. 드럼이 뛰므로 화음은 걷는다.
    let line: [(i32, &str, &str); 4] = g.pick(&[
        ([(0, "m9", "m7"), (8, "maj9", "maj7"), (5, "m9", "m7"), (10, "add9", "7")], 2.0),
        ([(8, "maj9", "maj7"), (7, "m7", "m7"), (0, "m9", "m7"), (3, "maj7", "maj7")], 2.0),
        ([(0, "m9", "m7"), (5, "m9", "m7"), (8, "maj9", "maj7"), (7, "m7", "7")], 1.5),
        ([(5, "m9", "m7"), (10, "7", "add9"), (3, "maj9", "maj7"), (0, "m7", "m9")], 1.5),
    ]);
    let bars: Vec<Bar> = line.iter().flat_map(|(r, a, b)| [vec![(name(tonic + r, a), 16)], vec![(name(tonic + r, b), 16)]]).collect();
    let h = Harmony { slots: voice(&bars, [64, 60, 0], true, 27), tonic, minor: true, bars };
    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let tune = hook::hook(d, &hook::FLOAT, &h);

    let r = &mut Dice::new(seed("rhythm"), 3);
    let k = r.below(BREAKS.len());
    let b = &BREAKS[if r.yes(0.4) { 0 } else { k }].0;
    let order = r.pick(&[([0usize, 1, 0, 3], 1.0), ([0, 1, 1, 3], 1.0), ([2, 1, 2, 3], 1.0), ([0, 3, 2, 3], 1.0)]);
    // 여덟 마디에 한 번 크게 섞고, 넷째 마디는 킥만 비운다.
    let kicks = |n: usize| repeat(&(0..n).map(|i| if i % 8 == 7 { chopped(b.kick, order) } else if i % 4 == 3 { "X...............".to_string() } else { b.kick.to_string() }).collect::<Vec<_>>());
    let snares = |n: usize| repeat(&(0..n).map(|i| if i % 8 == 7 { chopped(b.snare, order) } else { b.snare.to_string() }).collect::<Vec<_>>());
    let softs = |n: usize| repeat(&(0..n).map(|i| if i % 8 == 7 { chopped(b.soft[1], order) } else { b.soft[i % 2].to_string() }).collect::<Vec<_>>());
    let ride = r.pick(&[("X.x.X.x.X.x.X.x.", 2.0), ("X.xoX.xoX.xoX.xo", 1.5), ("..X...X...X...X.", 1.0)]);
    let shake = "xoxoxoxoxoxoxoxo";
    let comp = r.pick(&[("*:3 -:3 *:2? -:4 *:4", 2.0), ("-:2 *:4 -:4 *:2? -:4", 1.5), ("*:6 -:4 *:3? -:3", 1.5), ("*:2 -:4 *:4 -:2 *:4?", 1.0)]);
    let walk = r.pick(&[(["N:10 -:2 N:4", "N:12 -:2 U:2?"], 2.0), (["N:14 -:2", "N:10 N:4 -:2"], 2.0), (["N:6 -:4 N:6", "N:10 -:2 F:4"], 1.5)]);
    let deep = |n: usize| {
        let bars: Vec<String> = (0..n as u32)
            .map(|i| {
                let s = h.slot(i * 16);
                let five = if s.chord.has(s.bass + 7) { s.bass + 7 } else { s.bass };
                walk[(i % 2) as usize].replace('F', &pitch_name(five)).replace('N', &pitch_name(s.bass)).replace('U', &pitch_name(s.bass + 12))
            })
            .collect();
        repeat(&bars)
    };
    // 리스는 두 마디에 걸쳐 묻고 답한다. 느리게 열리는 음과 빨리 떠는 음이 번갈아 온다.
    let ask = r.pick(&[("N:10@1 -:6", 2.0), ("N:6@1 -:4 N:6@2", 2.0), ("N:3@1! -:3 N:3@1! -:1 N:6@2", 1.5)]);
    let tell = r.pick(&[("N:4@2 -:2 N:8@4 -:2", 2.0), ("-:4 N:6@3! U:2~! N:4@2", 1.5), ("N:10@4! -:6", 1.0)]);
    let close = r.pick(&[("N:4@2 -:2 N:4@4 -:2 N:4@4", 2.0), ("N:6@3! -:2 U:4~! N:4@4", 1.0)]);
    let growl = rooted(&h, &[ask, tell, ask, close, ask, tell, ask, close]);
    let fill = r.pick(&[("........x..x..xx", 1.0), ("..........x.x.xx", 1.0), ("......x..x..x.x.", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let (song, shade) = s.pick(&[
        (("diva cut=2800 plt=0.6 del=0.4 a=0.04 vib=12", "choir a=0.06 r=0.3 cut=2200"), 2.0),
        (("neon cut=1500 drive=0.25 plt=0.5 del=0.4 vib=10 a=0.03", "strings a=0.06 cut=1500 rev=0 plt=0.6"), 1.5),
        (("rhodes a=0.004 cut=3000 rev=0 plt=0.45 del=0.4 drive=0.25", "choir a=0.06 r=0.3 cut=1800"), 2.0),
        (("ember plt=0.45 del=0.4", "choir a=0.06 r=0.3 cut=2000"), 2.5),
    ]);
    let insts = vec![
        inst("song", format!("{song} front=1 pres=-2 duck=0"), -19.0),
        layer("song", "shade", &format!("{shade} duck=0"), -26.0),
        inst("keys", s.pick(&[("rhodes a=0.006 cut=2600 rev=0 plt=0.3 give=0.6 mud=-3", 2.5), ("epiano rev=0 plt=0.35 cut=3600 give=0.6 mud=-3", 1.5), ("vibes rev=0 plt=0.4 give=0.6 mud=-2", 1.0), ("lantern give=0.6 mud=-3", 2.5)]).to_string(), -21.0),
        inst("drops", "glass rev=0 plt=0.6 del=0.45 cut=5000 give=0.5".to_string(), -28.0),
        inst("roll", "felt a=0.003 cut=4200 rev=0 plt=0.3 del=0.25 give=0.6 mud=-4 spread=1 hp=200".to_string(), -23.5),
        inst("pad", "strings rev=0 plt=0.6 cut=1400 duck=0.1 give=0.8 mud=-5 spread=1 hp=280".to_string(), -25.0),
        inst("sub", "round late=0 loose=0 duck=0.35 drive=0.6".to_string(), -13.4),
        inst("growl", "reese r=0.03 cut=1900 ott=0.6 wdep=2.2 spread=1 duck=0.35".to_string(), -20.5),
        inst("kick", "bang live=0.4 tune=1 pres=2".to_string(), -16.0),
        inst("snare", "snap live=0.6 tune=2 plt=0.1 pres=3 shine=2".to_string(), -15.8),
        layer("snare", "crack", "snare live=0.5 rev=0 gat=0.03 cho=0.3", -21.0),
        inst("soft", "snap live=1 tune=3 cut=6000 plt=0.05 pan=0.1".to_string(), -21.5),
        inst("ride", "ride live=0.8 pan=-0.3 cho=0.3".to_string(), -23.0),
        inst("hat", "metal live=1 pan=0.25".to_string(), -23.0),
        inst("shaker", "shaker live=1 pan=-0.4".to_string(), -27.0),
        inst("conga", "conga live=1 tune=3 pan=0.35".to_string(), -27.5),
        inst("tom", "tom live=0.8 plt=0.2".to_string(), -23.0),
        inst("crash", "crash plt=0.3 cho=0.4".to_string(), -25.0),
        inst("back", "swell".to_string(), -25.0),
        inst("fall", "boom".to_string(), -25.0),
    ];
    let title = title(s, AIR_A, AIR_B);
    // 뒤쪽 16분음표를 조금 늦추면 치는 때도 손처럼 흩어진다.
    let head = format!("title {title}\ntempo {}\nloudness -8.5\nswing {}\nspace 2.2\nplate 2.6\npump 0.1\ndip 1.4\ndrums 0.5\nclip 2\nmulti 0.55\nmono 130\nwide 0.6\n", s.between(171.0, 176.0) as u32, s.between(54.0, 58.0) as u32);
    let mut moves = "lfo   keys: cut 1200 4200 tri 512\nlfo   growl: cut 800 3200 sine 256\n".to_string();
    moves += &format!("arp   drops: {} 2 2 {}\n", s.pick(&[("updown", 1.0), ("rand", 1.0), ("down", 1.0)]), s.pick(&[("x..x..x.", 1.0), ("x.x..x..", 1.0), ("..x..x.x", 1.0)]));
    let all = Harmony::text(&h.bars);
    let first = Harmony::text(&h.bars[..4]);
    let keys = |n: usize| filled(&times(comp, n), &h.slots, |s| &s.keys);
    let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
    let tail = |p: String| p.split(" | ").map(|b| b.to_string()).collect::<Vec<_>>();
    let late = |p: String| {
        let mut bars: Vec<String> = Vec::new();
        for b in tail(p) {
            bars.push(if b == "%" { bars[bars.len() - 1].clone() } else { b });
        }
        format!("- | - | - | - | {}", repeat(&bars[4..]))
    };
    // 구르는 피아노: 화음의 음을 셋씩 묶어 돌면 열여섯 칸과 어긋나며 앞으로 굴러간다.
    let wave = r.pick(&[([0usize, 2, 1, 3, 2, 1, 3, 2], 2.0), ([3, 1, 2, 0, 2, 1, 3, 2], 1.5), ([0, 1, 3, 2, 0, 3, 1, 2], 1.0)]);
    let when = r.pick(&[("x-x-.xx-x-.xx-x-", 2.0), ("x-.xx-.xx-x-.xx-", 1.5), ("xx-x-xx-x-xx-x-x", 1.0)]);
    let roll = |n: usize| {
        let bars: Vec<String> = (0..n as u32)
            .map(|b| {
                let cells: Vec<char> = when.chars().collect();
                let (mut out, mut i, mut k) = (Vec::new(), 0usize, 0usize);
                while i < 16 {
                    let mut len = 1;
                    while i + len < 16 && cells[i + len] == '-' {
                        len += 1;
                    }
                    if cells[i] == '.' {
                        out.push(format!("-:{len}"));
                    } else {
                        let p = &h.slot(b * 16 + i as u32).keys;
                        let w = wave[(k + 3 * (b as usize % 2)) % 8];
                        let up = if b % 4 == 3 && i >= 8 { 12 } else { 0 };
                        out.push(format!("{}:{len}{}", pitch_name(p[w % p.len()] + 12 * (w / p.len()) as i32 + up), if i % 8 == 0 { "" } else { "?" }));
                        k += 1;
                    }
                    i += len;
                }
                out.join(" ")
            })
            .collect();
        repeat(&bars)
    };
    let glint = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.keys);
    let hand = r.pick(&[("..o..x....o.x...", 1.0), ("o..x..o...x..o..", 1.0), ("...x..x.o....x..", 1.0)]);
    let open = "X............... | - | - | - | - | - | - | -";
    let lead = |p: &[Tone], n: u32| written(p, n, "v", true);
    let mut body = format!(
        "\n[in 8]\nchords: {all}\nkeys: {}\npad: {}\nride: - | - | - | - | {}\nshaker: {}\nconga: - | - | - | - | {}\nkick: - | - | - | - | - | - | - | X.........x.x...\nback: - | - | - | - | - | - | - | x...............\n",
        keys(8), late(pads(8)), times(ride, 4), times(shake, 8), times(hand, 4)
    );
    // 안개 같은 도입: 화음과 물방울뿐이고 박은 끝에서야 온다.
    body += &format!(
        "\n[in_mist 8]\nchords: {all}\npad: {}\ndrops: {}\nsong: {}\nshaker: - | - | - | - | {}\nback: - | - | - | - | - | - | - | x...............\nfall: {open}\n",
        pads(8), glint(8), late(lead(&tune, 8)), times(shake, 4)
    );
    let drums = |n: usize, full: bool| {
        let mut out = format!("kick: {}\nsnare: {}\nsoft: {}\nhat: {}\nshaker: {}\ntom: {}{fill}\n", kicks(n), snares(n), softs(n), times(ride, n), times(shake, n), "- | ".repeat(n - 1));
        if full {
            out += &format!("ride: {}\nconga: {}\n", times("X.x.X.x.X.x.X.x.", n), times(hand, n));
        }
        out
    };
    body += &format!("\n[drop 8]\nchords: {all}\nroll: {}\nkeys: {}\nsub: {}\n{}crash: {open}\nfall: {open}\n", roll(8), keys(8), deep(8), drums(8, false));
    body += &format!("\n[drop_song 8]\nchords: {all}\nsong: {}\nkeys: {}\npad: {}\nsub: {}\n{}crash: {open}\n", lead(&tune, 8), keys(8), pads(8), deep(8), drums(8, true));
    // 드럼이 쉬고 노래만 남는다. 끝의 반 마디는 비운다.
    let calm: Vec<Tone> = tune.iter().filter(|t| t.at < 56).copied().collect();
    let hush: Vec<Tone> = tune.iter().filter(|t| (64..120).contains(&t.at)).copied().collect();
    body += &format!("\n[break 8]\nchords: {all}\nsong: - | - | - | - | {}\npad: {}\ndrops: {}\nkeys: {}\nshaker: - | - | - | - | {} | xoxoxoxo........\nkick: - | - | - | - | - | - | X...X...X...X... | X.X.X.X.........\nback: - | - | - | - | - | - | - | x...............\nfall: {open}\n", lead(&hush, 8).split(" | ").skip(4).collect::<Vec<_>>().join(" | "), pads(8), glint(8), filled(&times("*:16", 8), &h.slots, |s| &s.keys), times(shake, 3));
    body += &format!("\n[break_short 4]\nchords: {first}\nsong: {}\npad: {}\nkeys: {}\nshaker: - | - | {} | xoxoxoxo........\nback: - | - | - | x...............\nfall: X............... | - | - | -\n", lead(&calm, 4), pads(4), filled(&times("*:16", 4), &h.slots, |s| &s.keys), shake);
    // 둘째 드롭은 리스가 이끈다. 노래는 뒤쪽 네 마디에만 얹힌다.
    let answer: Vec<Tone> = tune.iter().filter(|t| t.at >= 64).copied().collect();
    // 리스가 말하는 동안에도 건반은 걷고, 네 마디의 끝마다 노래 한 조각이 대답한다.
    let echo: Vec<Tone> = tune.iter().filter(|t| t.at / 16 % 4 >= 2).copied().collect();
    body += &format!("\n[drop_deep 8]\nchords: {all}\nkeys: {}\nsong: {}\npad: {}\nsub: {}\ngrowl: {growl}\n{}crash: {open}\nfall: {open}\n", keys(8), lead(&echo, 8), pads(8), deep(8), drums(8, false));
    body += &format!("\n[peak 8]\nchords: {all}\nroll: {}\nsong: {}\nkeys: {}\npad: {}\nsub: {}\ngrowl: {growl}\n{}crash: {open}\n", roll(8), lead(&answer, 8), keys(8), pads(8), deep(8), drums(8, true));
    // 마지막 정점: 노래가 처음부터 끝까지 나오고 물방울이 그 위에서 반짝인다.
    body += &format!("\n[peak_last 8]\nchords: {all}\nroll: {}\nsong: {}\ndrops: {}\nkeys: {}\npad: {}\nsub: {}\ngrowl: {growl}\n{}crash: {open}\nfall: {open}\n", roll(8), lead(&tune, 8), glint(8), keys(8), pads(8), deep(8), drums(8, true));
    // 반 박자로 걷는 여덟 마디. 하이햇만 본래 빠르기로 달린다.
    body += &format!("\n[drop_half 8]\nchords: {all}\nkeys: {}\nsong: {}\npad: {}\ndrops: {}\nsub: {}\ngrowl: {growl}\nkick: {}\nsnare: {}\nsoft: {}\nhat: {}\nshaker: {}\ntom: - | - | - | - | - | - | - | {fill}\ncrash: {open}\nfall: {open}\n", keys(8), lead(&echo, 8), pads(8), glint(8), deep(8), times("X.........x.....", 8), times("........X.......", 8), times("...o.......x..o.", 8), times("X.xoX.xoX.xoX.xo", 8), times(shake, 8));
    body += &format!("\n[out 4]\nchords: {first}\nkeys: {}\npad: {}\nride: {} | X...............\nshaker: {} | -\nsub: {}\nkick: X............... | - | - | -\n", keys(4), pads(4), times(ride, 3), times(shake, 3), rooted(&h, &["N:16", "-:16", "N:16", "-:16"]));
    body += Dice::new(seed("form"), 5).pick(&[
        ("\nplay in drop drop_song drop_deep break drop peak peak_last out\n", 2.0),
        ("\nplay in_mist drop_song drop drop_half break drop_deep peak peak_last out\n", 2.0),
        ("\nplay in drop_deep drop_song drop break drop_half peak peak_last out\n", 1.5),
        ("\nplay in_mist drop drop_song drop_deep break drop_half peak peak_last out\n", 1.5),
    ]);
    Song { head, insts, moves, body, aim: Some(color::DNB), tone: [0.0; 5] }
}
