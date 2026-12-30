//! 빠르고 밝은 네 박: 유로비트와 해피 하드코어. 둘 다 엇박 베이스 위에서 신스가 외친다.

use super::color;
use super::hook::Voice;
use super::idol::{below, cut, dash, grown, later, moved, patched, piece, rests, section, strummed, thread, turn, up, walked};
use super::more::{POP, layer, rooted, spelled, times};
use super::*;

const RACE_A: &[&str] = &["Midnight", "Burning", "Red", "Full Speed", "Mountain", "Last", "Lightning", "Hyper"];
const RACE_B: &[&str] = &["Corner", "Engine", "Overtake", "Heart", "Spark", "Downhill", "Dash", "Flame"];
const GLEE_A: &[&str] = &["Rainbow", "Candy", "Sky-High", "Sparkling", "Nonstop", "Smiling", "Star Candy", "Hundredth"];
const GLEE_B: &[&str] = &["Rocket", "Jump", "Festival", "Promise", "Super Ball", "Firecracker", "Clap", "Morning"];

/// 노래보다 화려한 리프. 옥타브로 뛰고 16분 엇박을 섞는다.
const BLAZE: Voice = Voice {
    say: &[("x--x--x-x-x-x-x-", 2.0), ("x-xx-xx-x--x--x-", 2.0), ("x--x--x--x--x-x-", 2.0), ("x-x-xx-x-xx-x-..", 1.5)],
    breathe: &[("x--x--x---......", 2.0), ("x-xx-x----......", 2.0), ("x--x--x-x---....", 1.5)],
    close: &[("x--x--x-x-----..", 1.5), ("x-x-x-x-x---....", 1.5)],
    low: 69,
    high: 88,
    jump: &[(4, 2.0), (5, 1.5), (7, 2.5)],
    stay: 1.6,
    fresh: 0.0,
    early: 0.3,
};

/// 유로비트의 후렴: 긴 음으로 시원하게 내지른다.
const CRY: Voice = Voice {
    say: &[("x-----x-----x---", 2.0), ("x---x---x-x-x---", 2.0), ("..x-x-x-x-----x-", 1.5), ("x-----x-x---x-x-", 1.5)],
    breathe: &[("x-------x---....", 2.0), ("x-----x-----....", 2.0), ("x-----------....", 1.0)],
    close: &[("x---x---x-----..", 1.5), ("x-----------....", 1.5)],
    low: 66,
    high: 83,
    jump: &[(3, 1.5), (4, 3.0), (5, 1.5)],
    stay: 1.6,
    fresh: 0.3,
    early: 0.45,
};

/// 다 같이 외치는 짧은 말. 8분보다 잘게 쓰지 않는다.
const SHOUT: Voice = Voice {
    say: &[("x---x-x---x-x---", 2.0), ("x-----x---x-x-x-", 2.0), ("x---x---x-x-x---", 2.0), ("x-x-x---x---x---", 1.5)],
    breathe: &[("x---x---x---....", 2.0), ("x-----x-----....", 2.0), ("x-x-x-------....", 1.5)],
    close: &[("x---x-x-----....", 1.5), ("x-----x---x---..", 1.5)],
    low: 67,
    high: 84,
    jump: &[(3, 1.5), (4, 3.0), (5, 2.0)],
    stay: 2.2,
    fresh: 0.0,
    early: 0.3,
};

const KICK: &str = "X...X...X...X...";
const CLAP: &str = "....X.......X...";
const OFF: &str = "..X...X...X...X.";
const FIRST: &str = "X............... | - | - | - | X............... | - | - | -";

/// 리프의 정한 칸에서 음을 둘로 쪼개 옥타브로 튕긴다. 같은 칸이라 되풀이가 살아 있다.
fn flicked(m: &[Tone], h: &Harmony, cells: &[u32]) -> Vec<Tone> {
    let mut out = Vec::new();
    for t in m {
        let far = if t.pitch <= 78 { t.pitch + 12 } else { t.pitch - 12 };
        if t.len >= 2 && t.len <= 3 && cells.contains(&(t.at % 16)) && h.rough(t.at + 1, far) < 9 {
            out.push(Tone { len: t.len - 1, ..*t });
            out.push(Tone { at: t.at + t.len - 1, len: 1, pitch: far });
        } else {
            out.push(*t);
        }
    }
    out
}

/// 가락의 끝 쉼을 16분 질주로 메워 다음 마디로 넘긴다.
fn run_into(m: &[Tone], h: &Harmony, bar: u32, to: i32) -> Vec<Tone> {
    let mut out: Vec<Tone> = m.iter().filter(|t| t.at < bar * 16 + 10).copied().collect();
    if let Some(t) = out.last_mut() {
        t.len = t.len.min(bar * 16 + 10 - t.at);
    }
    out.extend(dash(h, bar * 16 + 10, 6, to, true));
    out
}

pub fn eurobeat(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.below(12) as i32;
    // 6도에서 시작하는 고리. 마이너로 달리다 밝게 풀린다.
    let hot = g.pick(&[([5usize, 3, 4, 0, 5, 3, 4, 4], 2.0), ([5, 4, 3, 4, 5, 4, 3, 4], 2.0), ([3, 4, 5, 5, 3, 4, 0, 0], 2.0), ([5, 3, 0, 4, 5, 3, 4, 5], 1.5)]);
    let calm = g.pick(&[([5usize, 5, 3, 3, 4, 4, 5, 5], 2.0), ([5, 4, 3, 2, 5, 4, 3, 4], 1.5), ([3, 3, 4, 4, 2, 2, 5, 5], 1.5)]);
    let bridge = g.pick(&[([3usize, 4, 2, 5, 3, 4, 8, 8], 2.0), ([1, 4, 2, 5, 3, 3, 4, 4], 1.5), ([3, 2, 1, 4, 3, 2, 4, 8], 1.0)]);
    let a = spelled(g, &calm, &POP, tonic);
    let h = spelled(g, &hot, &POP, tonic);
    let b = spelled(g, &bridge, &POP, tonic);
    let rise = g.pick(&[(1, 2.0), (2, 2.0)]);
    let top = moved(&h, rise);

    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let plain = hook::hook(d, &BLAZE, &h);
    let cells = d.pick(&[(&[3u32, 6][..], 1.5), (&[6, 12], 1.5), (&[8, 14], 1.0), (&[2, 10], 1.0)]);
    let riff = run_into(&flicked(&plain, &h, cells), &h, 7, plain[0].pitch.max(77));
    let verse = hook::hook(d, &hook::TALK, &a);
    let long = hook::hook(d, &hook::RISE, &b);
    let cry = hook::hook(d, &CRY, &h);
    let cry2 = grown(d, &cry, &h, 85);
    let reply = answer(d, &h, &plain, 81);
    let line = thread(&h, 76, 72, 86);

    let r = &mut Dice::new(seed("rhythm"), 3);
    // 위쪽 음이 엇박에서 세다.
    let bass = r.pick(&[(["N:2? U:2! N:2? U:2!", "N:2? U:2! N:2? U:2!"], 2.5), (["N:2? U:1! U:1 N:2? U:2!", "N:2? U:2! N:1? N:1? U:2!"], 1.5), (["N:2? U:2! N:2? U:2!", "F:2? U:2! N:2? U:2!"], 1.5), (["N:1? N:1? U:2! N:1? N:1? U:2!", "N:1? N:1? U:2! N:1? N:1? U:2!"], 1.5)]);
    let hats = r.pick(&[("xoxoxoxoxoxoxoxo", 2.0), ("Xoo.Xoo.Xoo.Xoo.", 1.0)]);
    let fill = r.pick(&[("........x.x.xxx.", 1.0), ("..........x.x.x.", 1.5), ("........x..x..x.", 1.0)]);
    let chop = r.pick(&[("-:2 *:1 -:1 -:2 *:1 -:1 -:2 *:1 -:1 -:2 *:1 -:1", 2.0), ("-:2 *:1 *:1? -:2 *:1 -:1 -:2 *:1 *:1? -:2 *:1 -:1", 1.5), ("*:1! -:1 *:1 *:1? -:2 *:1 -:1 *:1! -:1 *:1 -:1 -:2 *:1 *:1?", 1.0)]);
    let stamp = r.pick(&[("....X.......X..x", 1.0), ("....X.......X...", 1.5), ("....X..o....X...", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let bpm = s.between(148.0, 158.0) as u32;
    // 앞에 서는 소리는 씨앗마다 다르고, 두께는 늘 겹톱니가 맡는다.
    let face = turn(seed("sound"), &["brass a=0.005 cut=2000 env=2.2 rev=0 plt=0.2 del=0.22", "scream sync=3 idxd=0.2 uni=3 det=10 cut=7000 rev=0 dly=0 plt=0.2 del=0.22", "spark uni=7 det=14 rev=0 plt=0.25 del=0.25", "hoover rev=0 cho=0.3 penv=-2 pdec=0.05 cut=6000 sub=0 hp=200 plt=0.18 del=0.18"]);
    let sung = s.pick(&[("neon uni=5 det=11 delt=3", 2.0), ("velvet uni=4 rev=0 plt=0.35 del=0.3 cut=3000", 1.0), ("diva cut=6000 plt=0.35 del=0.3", 1.0)]);
    let guitar = if bpm >= 152 { -21.5 } else { -25.0 };
    let insts = vec![
        inst("kick", "bang live=0.2 tune=1".to_string(), -14.6),
        inst("bass", s.pick(&[("mew", 2.0), ("slap duck=0.4", 1.0), ("coil cut=700 duck=0.4", 1.0)]).to_string(), -17.0),
        layer("bass", "floor", "sub gate=0.8 drive=0.4 duck=0.35 cut=300", -19.5),
        inst("riff", format!("{face} front=1"), -18.2),
        layer("riff", "body", "super det=16 uni=7 cut=7500 hp=240 plt=0.25 del=0.2 duck=0.25", -18.0),
        layer("riff", "blaze", "super oct=1 det=20 hp=900 cut=12000 duck=0.2", -24.5),
        layer("riff", "core", "lead uni=3 det=7 spread=0.4 a=0.002 d=0.3 s=0.7 r=0.06 vib=0 rev=0 dly=0 cut=3200 hp=200 drive=0.4 plt=0.1", -20.5),
        inst("twin", "super det=12 cut=5200 hp=260 pan=-0.35 plt=0.25 duck=0.3".to_string(), -22.5),
        inst("bells", "bell rev=0 plt=0.3 dly=0 del=0.3 pan=0.35".to_string(), -22.5),
        inst("song", format!("{sung} front=1"), -16.6),
        layer("song", "halo", "super det=15 cut=5000 hp=350 a=0.012 plt=0.4 del=0.25 duck=0.25", -23.0),
        inst("chop", "super det=12 cut=5200 a=0.001 d=0.12 s=0.2 r=0.05 plt=0.15 del=0 duck=0.4 give=0.6 mud=-2".to_string(), -20.5),
        inst("strings", "strings rev=0 plt=0.45 cut=5000 duck=0.4 give=0.7 mud=-3".to_string(), -22.5),
        inst("line", "strings uni=5 rev=0 plt=0.45 cut=6500 a=0.05 hp=350 duck=0.3 give=0.4 pan=0.25".to_string(), -24.0),
        inst("piano", "grand plt=0.3 give=0.5 mud=-2".to_string(), -19.5),
        inst("gtl", "crunchy pan=-0.7 give=0.7 mud=-3".to_string(), guitar),
        layer("gtl", "gtr", "crunchy pan=0.7 det=13 cut=4200 late=9 give=0.7 mud=-3", guitar),
        inst("clap", "clap live=0.6 rev=0 plt=0.15".to_string(), -18.8),
        inst("snare", "snap live=0.5 tune=1 plt=0.12".to_string(), -18.2),
        inst("hat", "metal live=0.8 pan=0.2".to_string(), -28.0),
        inst("ohat", "metalo live=0.5".to_string(), -23.5),
        inst("tom", "tom live=0.6 plt=0.15".to_string(), -20.5),
        inst("crash", "crash plt=0.25".to_string(), -23.5),
        inst("fall", "boom".to_string(), -25.0),
        inst("swell", "swell".to_string(), -25.0),
        inst("climb", "climb".to_string(), -25.0),
    ];
    let title = title(s, RACE_A, RACE_B);
    let head = format!("title {title}\ntempo {bpm}\nloudness -8.5\nspace 1.4\nplate 1.8\npump 0.2\ndip 1.8\ndrums 0.3\nclip 3\nmulti 0.35\nmono 130\nwide 0.45\n");
    // 네 마디마다 드럼이 한 번씩 말을 바꾼다.
    let beat = |n: usize| {
        let turned = |x: &str, four: &str, eight: &str| {
            let mut all = vec![x.to_string(); n];
            for b in (3..n).step_by(4) {
                all[b] = if b + 1 == n { eight.to_string() } else { four.to_string() };
            }
            repeat(&all)
        };
        vec![
            ("kick", turned(KICK, "X...X...X...X.x.", "X...X...X.......")),
            ("clap", turned(CLAP, CLAP, "....X.......X.X.")),
            ("snare", turned(stamp, "....X.......X.xx", "....X...X.X.XXXX")),
            ("hat", times(hats, n)),
            ("ohat", times(OFF, n)),
            ("tom", format!("{} | {fill}", rests(n - 1))),
        ]
    };
    let chops = |h: &Harmony| filled(&times(chop, 8), &h.slots, |s| &s.keys);
    let pads = |h: &Harmony| filled(&times("*:16", 8), &h.slots, |s| &s.pad);
    let power = r.pick(&[(["*:2 *:1 *:1 *:2 *:2", "*:2 *:1 *:1 *:2 *:2"], 2.0), (["*:3! *:3! *:2", "*:3! *:3! *:2"], 1.5), (["*:1 *:1 *:2! *:1 *:1 *:2!", "*:1 *:1 *:2! *:1 *:1 *:2!"], 1.0)]);
    let all = Harmony::text(&h.bars);

    let mut lines = vec![("chords", cut(&all, 0, 4)), ("chop", cut(&chops(&h), 0, 4)), ("bass", format!("- | - | {}", cut(&walked(&h, bass), 2, 2))), ("gtl", cut(&strummed(&h, power), 0, 4)), ("bells", written(&piece(&plain, 0, 2), 4, "?", false)), ("crash", format!("X............... | {}", rests(3))), ("swell", "- | - | - | X...............".to_string()), ("riff", written(&dash(&h, 58, 6, riff[0].pitch, true), 4, "", false))];
    lines.extend(beat(4));
    let mut body = section("in", 4, &lines);
    // 후렴의 앞머리를 건반으로 먼저 들려주고 리프로 뛰어든다.
    body += &section("hush", 4, &[("chords", cut(&all, 0, 4)), ("piano", filled(&times("*:4! *:4? *:4 *:4?", 4), &h.slots, |s| &s.keys)), ("song", written(&piece(&cry, 0, 4).iter().filter(|t| t.at < 56).copied().collect::<Vec<_>>(), 4, "v", true)), ("strings", format!("- | - | {}", cut(&pads(&h), 2, 2))), ("riff", written(&dash(&h, 58, 6, riff[0].pitch, true), 4, "", false)), ("tom", "- | - | - | ........x.x.xxx.".to_string()), ("swell", "- | - | - | X...............".to_string())]);
    let riffs = |n: &str, h: &Harmony, by: i32, full: bool| {
        let m = up(&riff, by);
        let mut l = vec![("chords", Harmony::text(&h.bars)), ("riff", written(&m, 8, "", false)), ("bells", written(&up(&reply, by), 8, "?", false)), ("bass", walked(h, bass)), ("chop", chops(h)), ("gtl", strummed(h, power)), ("crash", FIRST.to_string()), ("fall", format!("X............... | {}", rests(7)))];
        if full {
            l.push(("twin", written(&below(&m, h), 8, "", false)));
            l.push(("line", written(&up(&line, by), 8, "", false)));
            l.push(("strings", pads(h)));
        }
        l.extend(beat(8));
        section(n, 8, &l)
    };
    body += &riffs("riff", &h, 0, false);
    // A멜로: 기타와 엇박 신스를 걷는다.
    let mut lines = vec![("chords", Harmony::text(&a.bars)), ("song", written(&verse, 8, "v", true)), ("strings", format!("{} | {}", rests(4), cut(&pads(&a), 4, 4))), ("bass", walked(&a, bass)), ("bells", written(&answer(&mut Dice::new(seed("melody"), 9), &a, &verse, 79), 8, "?", false))];
    lines.extend(beat(8).into_iter().filter(|l| l.0 != "ohat" && l.0 != "snare"));
    lines.push(("ohat", format!("{} | {}", rests(4), times(OFF, 4))));
    body += &section("a", 8, &lines);
    // B멜로: 박이 반으로 줄었다가 차오르고, 마지막 반 마디는 숨을 참는다.
    let long: Vec<Tone> = long.into_iter().filter(|t| t.at + t.len <= 120).collect();
    let (keys_b, pads_b) = (filled(&times("*:4 *:4? *:4 *:4?", 8), &b.slots, |s| &s.keys), pads(&b));
    body += &section("b", 8, &[
        ("chords", Harmony::text(&b.bars)),
        ("song", written(&long, 8, "v", true)),
        ("piano", patched(&keys_b, &[(7, &filled("*:4! -:12", &later(&b, 7), |s| &s.keys))])),
        ("strings", patched(&pads_b, &[(7, &filled("*:8 -:8", &later(&b, 7), |s| &s.pad))])),
        ("bass", rooted(&b, &["N:12 N:4", "N:12 N:4", "N:12 N:4", "N:8 N:8", "N:4 N:4 N:4 N:4", "N:4 N:4 N:4 N:4", "N:2 N:2 N:2 N:2 N:2 N:2 N:2 N:2", "N:4 -:12"])),
        ("kick", "X............... | X.........x..... | X............... | X.........x..... | X...X...X...X... | % | X.X.X.X.X.X.X.X. | X...............".to_string()),
        ("clap", "........X....... | % | % | % | ....X.......X... | ..x...x...x...x. | x.x.x.x.x.x.x.x. | X...............".to_string()),
        ("climb", format!("{} | {}", rests(4), rooted(&b, &["-", "-", "-", "-", "U:16~", "U:16~", "U:16~", "U:8 -:8"]).split(" | ").skip(4).collect::<Vec<_>>().join(" | "))),
        ("tom", format!("{} | ........x..x..x.", rests(7))),
        ("swell", format!("{} | X...............", rests(7))),
        ("crash", format!("X............... | {}", rests(7))),
    ]);
    for (n, m, full) in [("cry", &cry, false), ("shout", &cry2, true)] {
        let mut l = vec![("chords", all.clone()), ("song", written(m, 8, "v", true)), ("strings", pads(&h)), ("chop", chops(&h)), ("bass", walked(&h, bass)), ("gtl", strummed(&h, power)), ("line", if full { written(&line, 8, "", false) } else { String::new() }), ("twin", if full { written(&below(m, &h), 8, "?", false) } else { String::new() }), ("crash", FIRST.to_string()), ("fall", format!("X............... | {}", rests(7)))];
        l.extend(beat(8));
        body += &section(n, 8, &l);
    }
    // 달리기를 멈추고 리프를 벨과 건반으로 떠올린다. 다시 차올라 마지막 리프로.
    body += &section("brk", 8, &[
        ("chords", all.clone()),
        ("bells", written(&piece(&plain, 0, 4), 8, "", false)),
        ("song", written(&cry.iter().filter(|t| t.at >= 64 && t.at + t.len <= 120).copied().collect::<Vec<_>>(), 8, "v", true)),
        ("piano", patched(&filled(&times("*:3! *:3 *:2? *:3 *:3 *:2?", 8), &h.slots, |s| &s.keys), &[(7, &filled("*:4! -:12", &later(&h, 7), |s| &s.keys))])),
        ("strings", patched(&pads(&h), &[(7, &filled("*:8 -:8", &later(&h, 7), |s| &s.pad))])),
        ("kick", format!("X............... | {} | X...X...X...X... | % | X.X.X.X.X.X.X.X. | -", rests(3))),
        ("clap", format!("{} | ....x.......x... | ..x...x...x...x. | x.x.x.x.x.x.x.x. | -", rests(4))),
        ("climb", format!("{} | {}", rests(4), rooted(&h, &["-", "-", "-", "-", "U:16~", "U:16~", "U:16~", "U:8 -:8"]).split(" | ").skip(4).collect::<Vec<_>>().join(" | "))),
        ("riff", written(&dash(&h, 122, 6, riff[0].pitch + rise, true), 8, "", false)),
        ("fall", format!("X............... | {}", rests(7))),
        ("swell", format!("{} | X...............", rests(7))),
    ]);
    body += &riffs("high", &top, rise, true);
    body += &section("out", 4, &[
        ("chords", Harmony::text(&top.bars[..4])),
        ("riff", format!("{} | {}:2! -:14", cut(&written(&up(&riff, rise), 8, "", false), 0, 3), pitch_name(top.slot(48).keys.last().copied().unwrap_or(72) + 12))),
        ("bass", format!("{} | {}:2 -:14", cut(&walked(&top, bass), 0, 3), pitch_name(top.slot(48).bass))),
        ("chop", format!("{} | {}", cut(&chops(&top), 0, 3), filled("*:1! -:15", &later(&top, 3), |s| &s.keys))),
        ("gtl", format!("{} | -", cut(&strummed(&top, power), 0, 3))),
        ("kick", format!("{} | X...............", times(KICK, 3))),
        ("clap", format!("{} | X...............", times(CLAP, 3))),
        ("snare", format!("{} | X...............", times(stamp, 3))),
        ("hat", format!("{} | -", times(hats, 3))),
        ("ohat", format!("{} | -", times(OFF, 3))),
        ("crash", "X............... | - | - | X...............".to_string()),
    ]);
    body += turn(seed("form"), &["\nplay in riff a b cry high out\n", "\nplay hush riff a b cry shout high out\n", "\nplay in a b cry riff brk high out\n", "\nplay riff a b cry brk shout high out\n"]);
    Song { head, insts, moves: "lfo   climb: cut 350 7500 up 64\n".to_string(), body, aim: Some(color::JCORE), tone: [0.0; 5] }
}

pub fn hardcore(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.below(12) as i32;
    let row = g.pick(&[([0usize, 4, 5, 3, 0, 4, 3, 4], 2.0), ([3, 4, 0, 5, 3, 4, 0, 0], 2.0), ([0, 5, 3, 4, 0, 5, 3, 4], 1.5), ([5, 3, 0, 4, 5, 3, 4, 0], 2.0), ([3, 0, 4, 5, 3, 0, 4, 4], 1.0)]);
    let h = spelled(g, &row, &POP, tonic);
    let rise = g.pick(&[(2, 2.0), (1, 1.0), (3, 1.0)]);
    let top = moved(&h, rise);
    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let tune = hook::hook(d, &SHOUT, &h);
    let tune2 = grown(d, &tune, &h, 86);
    let reply = answer(d, &h, &tune, 81);
    let line = thread(&h, 76, 72, 86);

    let r = &mut Dice::new(seed("rhythm"), 3);
    let donk = r.pick(&[(["-:2 N:2 -:2 N:2", "-:2 N:2 -:2 N:2"], 1.5), (["-:2 N:2 -:2 N:2", "-:2 N:2 -:2 U:1 N:1"], 2.0), (["-:2 N:1 U:1 -:2 N:2", "-:2 N:1 U:1 -:2 F:2"], 1.5), (["-:2 N:2 -:1 U:1 N:2", "-:2 N:2 -:2 F:1 U:1"], 1.0)]);
    // 1·4·7·11·14칸의 피아노가 엇박 베이스와 맞물린다.
    let comp = r.pick(&[("*:3! *:3 *:4! *:3 *:3", 2.0), ("*:3! *:3 *:2 *:3! *:3 *:2", 2.0), ("*:2! -:1 *:2 -:1 *:2! -:2 *:2 -:1 *:2 -:1", 1.0)]);
    let snare = r.pick(&[("....X..o.o..X..o", 2.0), ("....X.......X..o", 1.5), ("....X.o..o..X...", 1.0)]);
    let amen = r.pick(&[(("X.X.......X.....", "....X..o.X..X..o"), 1.5), (("X..X......XX....", "....X..o.o..X.x."), 1.5), (("X.....X...X..X..", "....X..x.o..X..o"), 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    // 드롭에서 앞에 서는 소리: 겹톱니, 빨려 올라가는 레이브 신스, 건반.
    let face = turn(seed("sound"), &["super uni=8 det=24 cut=7500 vib=12 vibd=0.2 penv=-0.7 pdec=0.035 glide=0.05 plt=0.42 del=0.3 duck=0.35", "prism pos=0.46 uni=6 det=15 cut=6000 vib=14 vibd=0.2 penv=-0.7 pdec=0.035 rev=0 plt=0.4 del=0.3 duck=0.35", "grand oct=1 d=1.1 damp=0.18 cut=9000 plt=0.4 del=0.25 duck=0.35"]);
    let insts = vec![
        inst("kick", "bang live=0.1 tune=1".to_string(), -12.6),
        layer("kick", "grime", "crunch live=0.2 tune=2", -18.0),
        // 앞머리의 '툭'. 두꺼운 신스 사이로 박이 뚫고 나온다.
        layer("kick", "front", "knock live=0.2 tune=2 hp=90", -18.0),
        inst("donk", "donk drive=0.5 cut=6000".to_string(), -16.0),
        layer("donk", "floor", "sub gate=0.85 drive=0.6 duck=0.6 cut=360", -17.5),
        inst("lead", format!("{face} front=1"), -19.0),
// 겹톱니 둘을 양옆에 벌려 두께와 폭을 함께 얻는다.
        layer("lead", "left", &format!("aurora det={} spread=0.6 pan=-0.75 cut=7200 hp=200 vib=10 vibd=0.22 glide=0.05 plt=0.35 del=0.25 duck=0.5 mud=-2", s.between(15.0, 20.0) as u32), -18.0),
        layer("lead", "right", "aurora det=21 spread=0.6 pan=0.75 late=11 cut=6600 hp=200 vib=13 vibd=0.26 glide=0.05 plt=0.35 del=0.25 duck=0.5 mud=-2", -18.0),
        layer("lead", "octave", "super oct=1 det=22 hp=1200 cut=11000 plt=0.4 duck=0.4", -24.0),
        layer("lead", "low", "aurora oct=-1 det=11 spread=0.6 cut=2400 hp=170 plt=0.12 del=0 duck=0.6 mud=-2", -20.5),
        inst("twin", "super det=13 cut=4500 hp=260 pan=-0.3 plt=0.3 duck=0.6".to_string(), -23.0),
        inst("song", s.pick(&[("diva front=1 cut=6500 plt=0.45 del=0.35", 2.0), ("velvet front=1 uni=4 rev=0 plt=0.45 del=0.35 cut=3000", 1.0)]).to_string(), -16.8),
        layer("song", "halo", "super det=14 a=0.015 cut=4500 hp=350 plt=0.5 del=0.3", -23.0),
        inst("piano", "grand duck=0.35 give=0.5 mud=-2 pres=1 plt=0.25".to_string(), -17.4),
        layer("piano", "shiny", "super uni=5 det=12 a=0.002 d=0.35 s=0.25 r=0.12 cut=5000 hp=300 plt=0.35 duck=0.35 give=0.6", -23.0),
        inst("tap", "grand oct=1 d=1.1 damp=0.18 cut=9000 plt=0.35 del=0.25 duck=0.2 front=1".to_string(), -18.0),
        layer("tap", "tapped", "super det=14 cut=5000 s=0.4 plt=0.35 duck=0.4", -20.5),
        inst("hand", "grand duck=0.35 drive=0.15 plt=0.12".to_string(), -20.0),
        inst("wall", "aurora det=17 plt=0.2 del=0 duck=0.6 give=0.8 mud=-3".to_string(), -20.5),
        inst("stab", "super det=18 cut=4200 s=0.4 plt=0.25 del=0.2 duck=0.5 give=0.6 mud=-2".to_string(), -20.0),
        inst("pad", "strings rev=0 plt=0.6 cut=4200 hp=260 duck=0.6 give=0.6 mud=-3".to_string(), -21.5),
        inst("line", "strings uni=5 rev=0 plt=0.5 cut=6500 a=0.04 hp=350 duck=0.4 give=0.4 pan=0.25".to_string(), -23.0),
        inst("bells", "bell rev=0 plt=0.35 dly=0 del=0.3 pan=0.3".to_string(), -22.5),
        inst("clap", "clap live=0.6 rev=0 plt=0.12".to_string(), -19.8),
        layer("clap", "burst", "fat live=0.4 tune=2 plt=0.1", -21.5),
        inst("snare", "snap live=0.8 tune=3 plt=0.08".to_string(), -20.0),
        inst("ohat", "metalo live=0.5".to_string(), -23.0),
        inst("hat", "metal live=0.8 pan=0.2".to_string(), -30.0),
        inst("shaker", "shaker live=0.8 pan=-0.35".to_string(), -30.0),
        inst("tom", "tom live=0.6 plt=0.15".to_string(), -21.0),
        inst("crash", "crash plt=0.3".to_string(), -23.5),
        inst("fall", "boom".to_string(), -24.0),
        inst("swell", "swell".to_string(), -24.0),
        inst("climb", "climb".to_string(), -23.0),
    ];
    let title = title(s, GLEE_A, GLEE_B);
    let head = format!("title {title}\ntempo {}\nloudness -9.5\nspace 1.6\nplate 2.2\npump 0.45\ndip 2\ndrums 0.35\nclip 4\nmulti 0.3\nmono 130\nwide 0.5\n", s.between(168.0, 176.0) as u32);
    let keys = |h: &Harmony| filled(&times(comp, 8), &h.slots, |s| &s.keys);
    let hand = |h: &Harmony| rooted(h, &["U:6! U:2 U:4 U:4"; 8]);
    let long = |h: &Harmony| filled(&times("*:16", 8), &h.slots, |s| &s.pad);
    let wall = |h: &Harmony| filled(&times("-:2 *:2 -:2 *:2 -:2 *:2 -:2 *:2", 8), &h.slots, |s| &s.wall);
    let beat = |n: usize| {
        vec![
            ("kick", patched(&times(KICK, n), &[(3, "X...X...X...X.x."), (n - 1, if n > 4 { "X...X...X.X.X..." } else { KICK })])),
            ("clap", times(CLAP, n)),
            ("snare", patched(&times(snare, n), &[(3, "....X..o.o..X.xx"), (n - 1, "....X..o.o.xooxX")])),
            ("ohat", times(OFF, n)),
            ("hat", times("x.xox.xox.xox.xo", n)),
        ]
    };
    let all = Harmony::text(&h.bars);
    let sung = written(&tune, 8, "v", true);
    let boom = |n: usize| format!("X............... | {}", rests(n - 1));
    let rush = |h: &Harmony| rooted(h, &["-", "-", "-", "-", "U:16~", "U:16~", "U:16~", "U:8 -:8"]).split(" | ").skip(4).collect::<Vec<_>>().join(" | ");
    // 마지막 두 박에서 가락의 첫 음으로 뛰어 오르는 외침.
    let pickup = |h: &Harmony, bar: u32, bars: u32, to: i32| written(&dash(h, bar * 16 + 8, 4, to, true).iter().enumerate().map(|(k, t)| Tone { at: bar * 16 + 8 + 2 * k as u32, len: 2, ..*t }).collect::<Vec<_>>(), bars, "", false);

    let mut lines = vec![("chords", cut(&all, 0, 4)), ("wall", cut(&wall(&h), 0, 4)), ("bells", written(&piece(&tune, 0, 2), 4, "?", false)), ("donk", format!("- | - | {}", cut(&walked(&h, donk), 2, 2))), ("crash", boom(4)), ("fall", boom(4)), ("swell", "- | - | - | X...............".to_string())];
    lines.extend(beat(4).into_iter().filter(|l| l.0 != "snare" && l.0 != "hat"));
    let mut body = section("in", 4, &lines);
    // 젖고 넓게. 드롭이 마르고 짧게 들리도록.
    body += &section("piano", 8, &[
        ("chords", all.clone()),
        ("song", sung.clone()),
        ("piano", keys(&h)),
        ("hand", hand(&h)),
        ("pad", format!("{} | {}", rests(4), cut(&long(&h), 4, 4))),
        ("bells", format!("{} | {}", rests(4), cut(&written(&reply, 8, "?", false), 4, 4))),
        ("shaker", format!("{} | {}", rests(4), times("o.o.o.o.o.o.o.o.", 4))),
        ("fall", boom(8)),
        ("swell", format!("{} | X...............", rests(7))),
    ]);
    // 앞 네 마디는 박수만, 뒤 네 마디는 킥이 두 배로 잦아지다 뚝 멎는다.
    body += &section("build", 8, &[
        ("chords", all.clone()),
        ("piano", patched(&keys(&h), &[(7, &filled("*:4! -:12", &later(&h, 7), |s| &s.keys))])),
        ("hand", patched(&hand(&h), &[(7, "-")])),
        ("pad", patched(&long(&h), &[(7, &filled("*:8 -:8", &later(&h, 7), |s| &s.pad))])),
        ("song", patched(&sung, &[(7, &cut(&pickup(&h, 0, 1, tune[0].pitch), 0, 1))])),
        ("line", format!("{} | -", cut(&written(&line, 8, "", false), 0, 7))),
        ("clap", format!("{} | % | % | % | o...o...o...o... | x...x...x...x... | o.o.x.x.x.x.X.X. | X...............", CLAP)),
        ("kick", format!("{} | {KICK} | % | x.x.x.x.ooxxxxXX | X...............", rests(4))),
        ("climb", format!("{} | {}", rests(4), rush(&h))),
        ("swell", format!("{} | X...............", rests(7))),
        ("crash", boom(8)),
    ]);
    let drop = |n: &str, h: &Harmony, m: &[Tone], by: i32, full: bool| {
        let mut l = vec![("chords", Harmony::text(&h.bars)), ("lead", written(m, 8, "v", true)), ("donk", walked(h, donk)), ("wall", wall(h)), ("bells", if full { String::new() } else { written(&up(&reply, by), 8, "?", false) }), ("crash", FIRST.to_string()), ("fall", boom(8)), ("tom", format!("{} | ..........x.x.x.", rests(7)))];
        if full {
            // 가락을 가리지 않게 건반은 마디 머리만 짚고, 아래로 나란한 성부 하나만 더한다.
            l.push(("piano", filled(&times("*:4! -:4 *:4? -:4", 8), &h.slots, |s| &s.keys)));
            l.push(("pad", long(h)));
            l.push(("twin", written(&below(m, h), 8, "", false)));
            l.push(("shaker", times("oooooooooooooooo", 8)));
        }
        l.extend(beat(8));
        section(n, 8, &l)
    };
    body += &drop("drop", &h, &tune, 0, false);
    body += &drop("more", &h, &tune2, 0, true);
    // 네 박을 걷고 잘게 썬 드럼 위에서 건반이 같은 가락을 친다. 끝은 차오르는 바람으로 다음에 넘긴다.
    body += &section("amen", 8, &[
        ("chords", all.clone()),
        ("tap", written(&tune, 8, "", false)),
        ("stab", filled(&times("*:3! *:3! *:2 -:8", 8), &h.slots, |s| &s.wall)),
        ("pad", format!("{} | {}", rests(4), cut(&long(&h), 4, 4))),
        ("line", format!("{} | {}", rests(4), cut(&written(&line, 8, "", false), 4, 4))),
        ("donk", rooted(&h, &["N:6! -:2 N:2 -:2 U:2 N:2"; 8])),
        ("kick", patched(&times(amen.0, 8), &[(3, "X.X...X...X...X."), (7, "X...X...X.X.X...")])),
        ("snare", patched(&times(amen.1, 8), &[(3, "....X..x..x.X.xx"), (7, "....X..o.o.xooxX")])),
        ("hat", times("x.x.x.x.x.x.x.x.", 8)),
        ("shaker", times("oooooooooooooooo", 8)),
        ("climb", format!("{} | {}", rests(4), rush(&h))),
        ("swell", format!("{} | X...............", rests(7))),
        ("crash", FIRST.to_string()),
        ("fall", boom(8)),
    ]);
    body += &section("calm", 8, &[
        ("chords", all.clone()),
        ("piano", filled(&times("*:8 *:8?", 8), &h.slots, |s| &s.keys)),
        ("hand", rooted(&h, &["U:16"; 8])),
        ("pad", long(&h)),
        ("song", format!("{} | {}", cut(&sung, 0, 4), rests(4))),
        ("bells", format!("{} | {}", rests(4), cut(&written(&tune, 8, "", false), 4, 4))),
        ("line", format!("{} | {}", rests(4), cut(&written(&line, 8, "", false), 4, 4))),
        ("fall", boom(8)),
        ("shaker", format!("{} | {}", rests(4), times("o.o.o.o.o.o.o.o.", 4))),
    ]);
    body += &section("lift", 4, &[
        ("chords", cut(&all, 4, 4)),
        ("piano", format!("{} | {}", cut(&keys(&h), 4, 3), filled("*:4! -:12", &later(&h, 7), |s| &s.keys))),
        ("pad", format!("{} | -", cut(&long(&h), 4, 3))),
        ("song", format!("{} | {}", cut(&sung, 4, 3), pickup(&h, 0, 1, tune[0].pitch + rise))),
        ("kick", format!("{KICK} | % | x.x.x.x.ooxxxxXX | X...............")),
        ("clap", "o...o...x...x... | x...x...X...X... | o.o.x.x.x.x.X.X. | X...............".to_string()),
        ("climb", rush(&h)),
        ("swell", "- | - | - | X...............".to_string()),
    ]);
    body += &drop("sky", &top, &up(&tune2, rise), rise, true);
    body += &section("out", 4, &[
        ("chords", Harmony::text(&top.bars[..4])),
        ("piano", format!("{} | {}", cut(&keys(&top), 0, 3), filled("*:4! -:12", &later(&top, 3), |s| &s.keys))),
        ("lead", written(&up(&piece(&tune, 0, 3), rise), 4, "", false)),
        ("kick", format!("{} | X...............", times(KICK, 3))),
        ("clap", format!("{} | X...............", times(CLAP, 3))),
        ("ohat", format!("{} | -", times(OFF, 3))),
        ("donk", format!("{} | -", cut(&walked(&top, donk), 0, 3))),
        ("crash", "X............... | - | - | X...............".to_string()),
    ]);
    body += turn(seed("form"), &["\nplay in piano build drop more calm lift sky out\n", "\nplay in drop amen piano build more sky out\n", "\nplay piano build drop more amen lift sky out\n", "\nplay in amen piano build drop more lift sky out\n"]);
    Song { head, insts, moves: "lfo   climb: cut 350 8000 up 64\n".to_string(), body, aim: Some(color::JCORE), tone: [0.0; 5] }
}
