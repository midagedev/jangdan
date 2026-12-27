//! 덥스텝. 베이스 넷이 서로 부르고 받는다. 첫 박의 킥과 셋째 박의 스네어는 무엇이 와도 그대로다.
//! 드롭은 네 가지(말, 되풀이, 화음 찌르기, 노래)이고 한 곡에는 늘 센 드롭과 노래하는 드롭이 함께 있다.

use super::color;
use super::more::{layer, times};
use super::*;

const FALL_A: &[&str] = &["Collapsing", "Sunken", "Blue", "Final", "Reversing", "Frozen", "Nameless", "Red"];
const FALL_B: &[&str] = &["Orbit", "Signal", "Constellation", "Descent", "Abyss", "Circuit", "Forecast", "Fragment"];

/// 반 마디의 말: 무늬와 어느 베이스가 하는가. N은 근음, M은 그 위의 어두운 음, H는 옥타브.
type Word = (&'static str, usize);
/// 네 마디마다 되풀이하거나 바꾸는 여덟 마디의 말.
type Speech = Vec<[Word; 2]>;

const CALLS: &[(&str, f32)] = &[
    ("N:3@1! -:1 N:2@1! -:2", 3.0),
    ("N:2! -:1 N:2! -:1 N:2@1!", 2.0),
    ("N:3@1! -:1 N:4@4!", 2.5),
    ("N:6@2! -:2", 1.5),
    ("N:4@2! N:4@4!", 1.0),
    ("N:2@1! N:2@1! M:4@4!", 1.5),
    ("N:3@1! -:1 M:2@1! N:2@1!", 1.5),
    ("H:2~! N:4@2! -:2", 2.0),
    ("N:3@1! N:3@1! -:2", 2.0),
];
/// 스네어를 먼저 듣고 받는다. 그 틈이 있어야 스네어가 크다.
const REPLIES: &[(&str, f32)] = &[
    ("-:2 N:6@3!", 2.0),
    ("-:2 N:4@2! -:2", 2.0),
    ("N:4@6! M:4@2!", 1.2),
    ("-:2 N:2! H:2! -:2", 1.5),
    ("-:1 N:3! N:2! M:2!", 1.5),
    ("-:2 H:2~! N:4@2!", 2.0),
    ("N:6@2! -:2", 1.0),
    ("-:4 N:2@1! H:2@1!", 1.2),
];
/// 드르르. 넷째 박에서만 구른다.
const ROLLS: &[(&str, f32)] = &[("N:4@4! N:4x8@1!", 3.0), ("-:2 N:2! N:4x6@1!", 2.0), ("-:4 N:4x8@1!", 1.5), ("N:2@1! N:2@1! N:4x8@1!", 1.5), ("M:4@2! N:4x4@1!", 1.0)];
/// 되풀이 드롭의 한 마디. 같은 말을 고집하고 넷째 마디만 셋잇단으로 넘어진다.
const LOOPS: &[((&str, &str), f32)] = &[
    (("N:3@1! -:1 N:3@1! -:1", "-:2 N:5@2! -:1"), 2.0),
    (("N:3@1! -:1 N:2! -:2", "-:2 N:2! N:2! -:2"), 2.0),
    (("N:5@1! -:1 N:2@1!", "-:2 N:3@1! -:3"), 1.5),
    (("N:2! -:1 N:2! -:1 N:2!", "-:2 N:4@3! -:2"), 1.5),
];
const STUMBLE: &str = "N:8/3@1! N:8/3@1! N:8/3@1!";
/// 화음이 찌르고(앞) 베이스가 받는다(뒤).
const STABS: &[(&str, f32)] = &[("*:2! -:1 *:2! -:3", 2.0), ("*:3! -:1 *:2! -:2", 2.0), ("*:2! -:2 *:1! -:1 *:2!", 1.5), ("*:5! -:3", 1.0)];

#[derive(Clone, Copy, PartialEq)]
enum Drop {
    Talk,
    Loop,
    Stab,
    Sing,
}

/// 음 하나의 길이를 적은 글자들(`4x8@1!`에서 `4`).
fn span(len: &str) -> &str {
    &len[..len.find(|c: char| !c.is_ascii_digit() && c != '/').unwrap_or(len.len())]
}

/// 서브는 베이스와 함께 치고 함께 쉰다. 구르는 곳은 한 음으로 편다.
fn under(word: &str, root: &str) -> String {
    let notes: Vec<String> = word
        .split_whitespace()
        .map(|w| {
            let (body, len) = w.split_once(':').unwrap();
            format!("{}:{}", if body == "-" { "-" } else { root }, span(len))
        })
        .collect();
    notes.join(" ")
}

pub fn dubstep(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let h = dark(&mut Dice::new(seed("harmony"), 1));
    // 베이스가 말하는 동안 화음은 으뜸에 선다. 넷째 마디만 움직인다.
    let g = &mut Dice::new(seed("harmony"), 9);
    let turn = g.pick(&[([8, 10], 2.0), ([1, 1], 1.0), ([5, 8], 1.0), ([10, 1], 1.0)]);
    let still = |r: i32| vec![(name(h.tonic + r, if r == 0 || r == 5 { "m" } else { "" }), 16)];
    let bars: Vec<Bar> = [0, 0, 0, turn[0], 0, 0, 0, turn[1]].iter().map(|r| still(*r)).collect();
    let floor = Harmony { slots: voice(&bars, [67, 62, 62], false, 29), tonic: h.tonic, minor: true, bars };
    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let tune: Vec<Tone> = hook::hook(d, &hook::DROP, &h).into_iter().filter(|t| t.at + t.len <= 124).collect();

    // 곡의 뼈대.
    let f = &mut Dice::new(seed("form"), 5);
    let heavy = f.pick(&[(Drop::Talk, 3.0), (Drop::Loop, 1.8), (Drop::Stab, 2.0)]);
    // 센 드롭의 다음 여덟 마디는 다른 목소리가 다른 말을 한다.
    let after = match heavy {
        Drop::Talk => f.pick(&[(Drop::Loop, 1.0), (Drop::Stab, 1.0)]),
        _ => Drop::Talk,
    };
    // 하나는 늘 세고 하나는 늘 노래한다.
    let hard = [heavy, after];
    let (one, two) = if f.yes(0.78) { (hard, [Drop::Sing; 2]) } else { ([Drop::Sing; 2], hard) };

    let r = &mut Dice::new(seed("rhythm"), 3);
    let first_voice = r.pick(&[(0usize, 3.0), (1, 2.0), (3, 1.5)]);
    // 네 마디 말: 부르고, 받고, 다시 부르고, 구르며 맺는다.
    let phrase = |r: &mut Dice, lead: usize| -> Speech {
        let others: Vec<usize> = (0..4).filter(|v| *v != lead).collect();
        let one = (r.pick(CALLS), lead);
        let back = others[r.below(3)];
        let far = others.iter().copied().find(|v| *v != back).unwrap();
        let (x, y) = ((r.pick(REPLIES), back), (r.pick(REPLIES), far));
        vec![[one, x], [(r.pick(CALLS), lead), y], [one, x], [(r.pick(CALLS), back), (r.pick(ROLLS), lead)]]
    };
    let speech = |r: &mut Dice, kind: Drop, lead: usize| -> Speech {
        let next = (lead + 1 + r.below(3)) % 4;
        match kind {
            Drop::Loop => {
                let (a, b) = r.pick(LOOPS);
                let c = r.pick(REPLIES);
                vec![[(a, lead), (b, lead)], [(a, lead), (c, next)], [(a, lead), (b, lead)], [(STUMBLE, next), (r.pick(ROLLS), lead)]]
            }
            Drop::Stab => {
                let (x, y) = (r.pick(REPLIES), r.pick(REPLIES));
                vec![[("-:8", lead), (x, lead)], [("-:8", lead), (y, next)], [("-:8", lead), (x, lead)], [(r.pick(CALLS), next), (r.pick(ROLLS), lead)]]
            }
            Drop::Sing => {
                let fill = r.pick(ROLLS);
                vec![[("-:8", lead), ("-:8", lead)], [("-:8", lead), ("-:8", lead)], [("-:8", lead), ("-:8", lead)], [("-:8", lead), (fill, lead)]]
            }
            Drop::Talk => phrase(r, lead),
        }
    };
    // 뒤의 네 마디는 앞을 되풀이하되 받는 말과 맺는 말을 바꾼다. 마지막 두 박은 비운다.
    let whole = |r: &mut Dice, kind: Drop, lead: usize, last: bool| -> Speech {
        let a = speech(r, kind, lead);
        let mut b = a.clone();
        if kind != Drop::Sing {
            b[1][1] = (r.pick(REPLIES), (a[1][1].1 + 1) % 4);
            b[3] = [(r.pick(CALLS), lead), if last { ("N:3@1! -:5", lead) } else { (r.pick(ROLLS), (lead + 1) % 4) }];
        } else {
            b[3][1] = ("-:8", lead);
        }
        [a, b].concat()
    };
    let lines = |say: &Speech, of: &Harmony| -> String {
        let root = |i: usize| of.slot(i as u32 * 16).bass;
        let mut out = String::new();
        for (v, who) in ["grr", "talk", "zap", "bite"].iter().enumerate() {
            let bars: Vec<String> = say
                .iter()
                .enumerate()
                .map(|(i, halves)| {
                    if halves.iter().all(|w| w.1 != v || w.0 == "-:8") {
                        return "-".to_string();
                    }
                    let n = root(i);
                    let up = if n.rem_euclid(12) == of.tonic.rem_euclid(12) { 3 } else { 0 };
                    let text = |w: &Word| if w.1 != v { "-:8".to_string() } else { w.0.replace('N', &pitch_name(n)).replace('M', &pitch_name(n + 12 + up)).replace('H', &pitch_name(n + 12)) };
                    format!("{} {}", text(&halves[0]), text(&halves[1]))
                })
                .collect();
            if bars.iter().any(|b| b != "-") {
                out += &format!("{who}: {}\n", repeat(&bars));
            }
        }
        out
    };
    let low = |say: &Speech, kind: Drop, stab: &str, of: &Harmony| -> String {
        let bars: Vec<String> = say
            .iter()
            .enumerate()
            .map(|(i, halves)| {
                let n = pitch_name(of.slot(i as u32 * 16).bass);
                match kind {
                    Drop::Sing if i == 7 => format!("{n}:7 -:1 {n}:4 -:4"),
                    Drop::Sing => format!("{n}:7 -:1 {n}:8"),
                    _ => format!("{} {}", under(if halves[0].0 == "-:8" { stab } else { halves[0].0 }, &n), under(halves[1].0, &n)),
                }
            })
            .collect();
        repeat(&bars)
    };

    // 무거운 것은 절반 속도, 가벼운 것은 본래 속도로.
    let push = r.pick(&[(("X...............", "X.........x....."), 3.0), (("X.....x.........", "X.........x....."), 2.0), (("X...............", "X.............x."), 1.5), (("X..x............", "X.........x....."), 1.0)]);
    // 넷째 박이 구르는 마디에는 거기서 킥이 베이스를 끊지 않게 한다.
    let kick = |full: bool| repeat(&(0..8).map(|b| if b % 4 == 3 { "X.........x....." } else if b % 2 == 1 { push.1 } else if full { push.0 } else { "X..............." }.to_string()).collect::<Vec<_>>());
    // 둘째 박과 넷째 박은 짧은 쇳소리가 짚는다. 그래서 네 박이 늘 들린다.
    let hat = r.pick(&[(("..o.x.o...o.x.oo", "o.ooxoo...ooxooo"), 2.0), (("..o.x.o...o.x.o.", "..ooxo.o..ooxo.o"), 2.0), (("..o.x..o..o.x..o", "o.o.x.oo..o.x.oo"), 1.5)]);
    let open = r.pick(&[("..x...x.....x...", 1.0), ("..x...x...x...x.", 2.0), ("......x.......x.", 1.5)]);
    let fill = r.pick(&[("..........x.x.x.", 1.5), ("............x.xx", 1.5), ("..........x..x..", 1.0)]);
    let stab = r.pick(STABS);
    let wall = r.pick(&[("*:6! *:2 *:6! *:2 | *:6! *:2 *:4! *:4!", 2.0), ("*:3! *:3! *:2 *:8! | *:3! *:3! *:2 *:3! *:3! *:2", 2.0), ("*:4! *:4! *:6! *:2 | *:4! *:4! *:4! *:4!", 1.0), ("*:2! -:1 *:2! -:1 *:2! *:4! -:2 *:2! | *:2! -:1 *:2! -:1 *:2! *:4! *:4!", 1.5)]);
    let (w1, w2) = wall.split_once(" | ").unwrap();
    let shout = r.pick(&[("-:4 N:1! -:1 N:2! -:4 N:2! -:2", 1.0), ("-:12 N:1! -:1 N:2!", 2.0), ("-:6 N:2! -:8", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let grr = s.pick(&[("growl r=0.02 cho=0.25", 2.5), ("folded r=0.02 wdep=3.5 ott=0.8 grit=0.6 cho=0.4", 1.0), ("wobble r=0.02 grit=0.6 ott=0.8 spread=1", 1.5), ("tear", 2.0)]);
    let talk = s.pick(&[("talker pres=1.5 shine=1.5 spread=1", 1.0), ("gargle pres=1 shine=0.5", 2.0)]);
    let zap = s.pick(&[("zap pres=1.5 shine=1.5 spread=1", 2.0), ("clank pres=1 shine=0.5", 2.0)]);
    let old = s.pick(&[("grand cut=3200 plt=0.4", 2.0), ("harp rev=0 plt=0.5", 1.0), ("keyspace r=0.25 d=1.1 rev=0 plt=0.4", 1.5)]);
    let pluck = s.pick(&[("gem plt=0.4 del=0.4", 2.0), ("glass rev=0 plt=0.5 del=0.4 d=0.5 r=0.2", 1.0), ("harp rev=0 plt=0.5 del=0.3 cut=5000", 1.0)]);
    let insts = vec![
        inst("lead", format!("anthem front=1 cut={} det={} rev=0 plt=0.2 dly=0 del={:.2} spread=1 pres=-2 drive=0.15 duck=0.4", s.between(4400.0, 5600.0) as u32, s.between(11.0, 15.0) as u32, s.between(0.25, 0.4)), -18.0),
        layer("lead", "core", "core drive=0.2 duck=0.4", -21.0),
        layer("lead", "sheen", "sheen rev=0 plt=0.25 del=0.25", -27.0),
        inst("twin", "anthem rev=0 plt=0.25 dly=0 cut=3800 spread=1 det=16 give=0.5".to_string(), -23.5),
        inst("song", s.pick(&[("diva plt=0.5 del=0.3 cut=6500", 2.0), ("neon cut=3000 plt=0.5 del=0.35 vib=14", 1.5)]).to_string(), -21.5),
        layer("song", "shade", "choir a=0.05 r=0.25 cut=2400 plt=0.6", -27.0),
        inst("keys", old.to_string(), -24.0),
        inst("pick", pluck.to_string(), -23.5),
        inst("strings", "strings rev=0 plt=0.6 cut=2600 duck=0 give=0.6".to_string(), -26.5),
        inst("wall", "wall r=0.03 d=0.3 s=0.5 give=0.8 mud=-3 shine=1 duck=0.75".to_string(), -17.2),
        inst("grr", format!("{grr} duck=0.7"), -15.6),
        inst("talk", format!("{talk} duck=0.7"), -15.6),
        inst("zap", format!("{zap} duck=0.7"), -16.6),
        inst("bite", "bite pres=1 shine=1 cho=0.3 duck=0.7".to_string(), -16.2),
        inst("sub", "sub r=0.03 drive=0.4 duck=0.75".to_string(), -14.8),
        inst("kick", "stomp mud=-3 pres=3 shine=2".to_string(), -13.6),
        inst("snare", "smack live=0.25 rev=0 plt=0.06 pres=2.5 shine=2".to_string(), -13.2),
        layer("snare", "crack", "clap live=0.5 rev=0 gat=0.07 cho=0.4", -20.0),
        layer("snare", "body", "snap live=0.3 tune=1", -19.0),
        inst("hat", "metal live=0.8 pan=0.2".to_string(), -25.0),
        inst("open", "metalo live=0.5 pan=-0.25 cho=0.3".to_string(), -26.5),
        inst("crash", "crash rev=0 plt=0.25 cho=0.4".to_string(), -22.5),
        inst("shout", "chops plt=0.2 del=0.2 pres=2".to_string(), -21.0),
        inst("climb", "wall r=0.03 d=0.3 s=0.5".to_string(), -24.0),
        layer("climb", "haze", "supersaw rev=0 dly=0 plt=0.3 r=0.05 hp=400", -26.0),
        inst("rise", "gust".to_string(), -25.0),
        inst("tap", "stomp hp=200".to_string(), -25.0),
        inst("tom", "tom live=0.6 plt=0.15".to_string(), -19.5),
        inst("riser", "riser".to_string(), -25.0),
        inst("back", "swell".to_string(), -25.0),
        inst("fall", "boom".to_string(), -21.0),
    ];
    let title = title(s, FALL_A, FALL_B);
    let head = format!("title {title}\ntempo {}\nloudness -7\nspace 1\nplate 1.6\npump 0.7\ndip 1.6\ndrums 0.55\nclip 2\nmulti 0.6\nmono 130\nwide 0.6\n", s.between(139.0, 146.0) as u32);
    let mut moves = "lfo   climb: cut 450 9000 up 64\nlfo   haze: cut 300 12000 up 64\nlfo   rise: cut 250 9000 up 64\nlfo   rise: gain -34 -12 up 64\nlfo   pick: cut 600 3600 tri 256\n".to_string();
    moves += &format!("arp   pick: {} {} 2 {}\n", s.pick(&[("updown", 2.0), ("up", 1.0), ("rand", 1.0)]), s.pick(&[(1, 1.5), (2, 1.0)]), s.pick(&[("x", 1.0), ("x.xx", 1.0), ("xxx.xx.x", 1.0)]));
    moves += &format!("lfo   bite: index {:.1} {:.1} tri {}\n", s.between(2.0, 3.0), s.between(5.0, 7.0), s.pick(&[(24, 1.0), (32, 1.0), (48, 1.0)]));
    if zap.starts_with("clank") {
        moves += "lfo   zap: pos 0.55 0.98 tri 24\n";
    }

    let (all, first, sunk) = (Harmony::text(&h.bars), Harmony::text(&h.bars[..4]), Harmony::text(&floor.bars));
    let head4: Vec<Tone> = tune.iter().filter(|t| t.at < 60).copied().collect();
    let played = |of: &Harmony, p: &str| filled(p, &of.slots, |s| &s.keys);
    let pads = |p: &str| filled(p, &h.slots, |s| &s.pad);
    let cry = pitch_name(60 + h.tonic.rem_euclid(12));
    let hum = |n: usize| written(&tune, 8, "v", true).split(" | ").skip(8 - n).collect::<Vec<_>>().join(" | ");
    let boom = |n: usize| format!("fall: X...............{}\n", " | -".repeat(n - 1));

    // 도입은 셋: 건반과 노래, 구르는 아르페지오, 멀리서 들리는 드롭의 베이스.
    let calm = |kind: usize, n: usize| -> String {
        let chords = if n == 8 { &all } else { &first };
        let half = "- | - | - | - | ";
        match (kind, n) {
            (0, 8) => format!("chords: {chords}\nkeys: {}\nsong: {half}{}\nstrings: {}\n", played(&h, &times("*:8 *:8?", 8)), hum(4), pads(&times("*:16", 8))),
            (0, _) => format!("chords: {chords}\nkeys: {}\nsong: {}\nstrings: {}\n", played(&h, &times("*:8 *:8?", 4)), written(&head4, 4, "v", true), pads(&times("*:16", 4))),
            (1, _) => format!("chords: {chords}\npick: {}\nstrings: {}\n{}", filled(&times("*:16", n), &h.slots, |s| &s.wall), pads(&times("*:16", n)), if n == 8 { format!("song: {half}{}\n", hum(4)) } else { String::new() }),
            _ => format!("chords: {chords}\npick: {}\nkeys: {}\ntap: {}\nopen: {}\n", filled(&times("*:16", n), &h.slots, |s| &s.wall), played(&h, &times("*:3! -:3 *:2? -:8", n)), times("x.........x.....", n), times("........x.......", n)),
        }
    };
    let pulse = "*:2? -:2 *:2? -:2 *:2? -:2 *:2? -:2";
    let gap = f.pick(&[(0usize, 2.0), (1, 2.0), (2, 1.0)]);
    // 빌드의 끝 반 마디는 비운다. 저음은 드롭의 첫 박에서만 돌아온다.
    let build = |n: &str, lead: &str, gap: usize| {
        // 바람은 화음이 비켜 앉은 근음 위에, 외침은 넷째 마디의 근음에 둔다.
        let at = |b: u32| pitch_name(h.slot(b * 16).bass + 12);
        let call = pitch_name(60 + h.slot(48).bass.rem_euclid(12));
        format!(
            "\n[{n} 4]\nchords: {first}\nclimb: {}\nrise: {}:16~ | {}:16~ | {}:16~ | {}:8 -:8\n{lead}: {}\ntap: x...x...x...x... | % | x.x.x.x.x.x.x.x. | xxxxxxxx........\nriser: - | - | X............... | -\n{}{}",
            filled(&format!("{pulse} | % | *:2 -:2 *:2 -:2 *:1 -:1 *:1 -:1 *:1 -:1 *:1 -:1 | *:1! -:1 *:1! -:1 *:1! -:1 *:1! -:1 -:8"), &h.slots, |s| &s.wall),
            at(0), at(1), at(2), at(3),
            written(&head4.iter().filter(|t| t.at < 56).copied().collect::<Vec<_>>(), 4, "", false),
            if lead == "lead" { format!("tom: x.....x...x..... | % | x..x..x.x..x..x. | x..x..x.........\nstrings: {}\n", pads("*:16 | % | % | *:8 -:8")) } else { String::new() },
            match gap {
                1 => format!("shout: - | - | - | -:10 {call}:2! {call}:1! -:1 {call}:2!\n"),
                2 => "back: - | - | - | ........o.......\n".to_string(),
                _ => String::new(),
            }
        )
    };
    // 노래 드롭의 뒤쪽 여덟 마디에서만 리드 아래에 화음 음 하나를 겹친다.
    let twin: Vec<Tone> = tune
        .iter()
        .filter(|t| t.len >= 2)
        .filter_map(|t| (3..10).map(|k| t.pitch - k).find(|p| (0..t.len).all(|c| h.rough(t.at + c, *p) == 0)).map(|pitch| Tone { pitch, ..*t }))
        .collect();
    let drop = |r: &mut Dice, n: &str, kind: Drop, lead: usize, full: bool| -> String {
        let of = if kind == Drop::Sing { &h } else { &floor };
        let say = whole(r, kind, lead, full);
        let mut out = format!("\n[{n} 8]\nchords: {}\n{}sub: {}\n", if kind == Drop::Sing { &all } else { &sunk }, lines(&say, of), low(&say, kind, stab, of));
        out += &format!("kick: {}\nsnare: {}\nhat: {} | {}\n", kick(full), times("........X.......", 8), times(if full { hat.1 } else { hat.0 }, 7), "..o.x.o...o.....");
        if full {
            out += &format!("open: {} | -\n", times(open, 7));
        }
        out += &format!("tom: - | - | - | {} | - | - | - | {}\n", if full { fill } else { "-" }, if full { "............x.x." } else { fill });
        out += &format!("crash: X............... | - | - | - | X............... | - | - | -\n{}", boom(8));
        match kind {
            Drop::Sing => {
                let wall = [w1, w2, w1, w2, w1, w2, w1, "*:6! *:2 *:4! -:4"].join(" | ");
                out += &format!("lead: {}\nwall: {}\n", written(&tune, 8, "", false), filled(&wall, &h.slots, |s| &s.wall));
                if full {
                    out += &format!("pick: {}\ntwin: {}\n", filled(&times("*:16", 8), &h.slots, |s| &s.wall), written(&twin, 8, "", false));
                }
            }
            Drop::Stab => {
                let bar = format!("{stab} -:8");
                out += &format!("wall: {}\n", filled(&[&bar, &bar, &bar, "-", &bar, &bar, &bar, "-"].join(" | "), &floor.slots, |s| &s.wall));
                let yell = shout.replace('N', &cry);
                out += &format!("shout: - | {yell} | - | - | - | {yell} | - | -\n");
            }
            // 베이스 위에 화음을 한 번씩 얹어 첫 박을 넓게 연다.
            _ => {
                out += &format!("wall: {}\n", filled("*:2! -:14 | - | - | - | *:2! -:14 | - | - | -", &floor.slots, |s| &s.wall));
                if full {
                    out += &format!("shout: - | {0} | - | - | - | {0} | - | -\n", "-:14 N:2!".replace('N', &cry));
                }
            }
        }
        out
    };
    let (open_with, rest_with) = f.pick(&[((0usize, 1usize), 2.0), ((1, 0), 2.0), ((2, 0), 1.5)]);
    let mut body = format!("\n[in 8]\n{}{}", calm(open_with, 8), boom(8));
    body += &format!("\n[in_short 4]\n{}{}", calm(open_with, 4), boom(4));
    // 빌드 앞에서 낮은 북이 먼저 다가온다.
    body += &format!(
        "\n[build_lift 4]\nchords: {first}\npick: {}\nstrings: {}\ntap: x............... | x.......x....... | x.......x....... | x...x...x...x...\nhat: - | - | ..o...o...o...o. | ..o...o...o...o.\nback: - | - | - | x...............\n",
        filled(&times("*:16", 4), &h.slots, |s| &s.wall), pads(&times("*:16", 4))
    );
    body += &build("build", if open_with == 2 { "lead" } else { "song" }, gap);
    let other = (first_voice + 1) % 2;
    body += &drop(r, "drop", one[0], first_voice, false);
    body += &drop(r, "drop_more", one[1], if one == hard { other } else { first_voice }, true);
    body += &format!("\n[break 8]\n{}{}", calm(rest_with, 8), boom(8));
    body += &build("build_again", if open_with == 2 { "song" } else { "lead" }, (gap + 1) % 3);
    body += &drop(r, "peak", two[0], other, false);
    body += &drop(r, "peak_more", two[1], if two == hard { first_voice } else { other }, true);
    let mut close: Vec<Bar> = h.bars[..3].to_vec();
    close.push(vec![(name(h.tonic, "m7"), 16)]);
    let end = voice(&close, [67, 62, 0], false, 29);
    body += &format!("\n[out 4]\nchords: {}\nkeys: {}\nstrings: {}\ncrash: X............... | - | - | -\n", Harmony::text(&close), filled("*:8 *:8? | % | % | *:16?", &end, |s| &s.keys), filled("*:16 | % | % | %", &end, |s| &s.pad));
    body += f.pick(&[
        ("\nplay in build_lift build drop drop_more break build_again peak peak_more out\n", 2.0),
        ("\nplay in_short build_lift build drop drop_more break build_again peak peak_more out\n", 2.0),
        ("\nplay in build_lift build drop break build_again peak peak_more drop_more out\n", 2.5),
        ("\nplay in_short build_lift build drop drop_more peak break build_again peak_more out\n", 1.5),
    ]);
    Song { head, insts, moves, body, aim: Some(color::DUB), tone: [0.0; 5] }
}
