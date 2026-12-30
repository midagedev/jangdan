//! 바다. 바이올린이 짧은 활로 묻고 여럿이 대답한다. 돛이 오르면 같은 바이올린이 긴 활로 노래한다.
//!
//! 네 박 킥이 없다. 큰북이 8분음표 여덟을 3+3+2로 묶어 밀고, 손북이 그 사이를 잘게 채운다.
//! 묻는 말과 대답은 자리마다 음까지 그대로 돌아온다. 뱃노래는 되풀이라서 따라 부를 수 있다.

use super::aria::{bowing, rungs, under};
use super::club::{Plan, Sheet, later, only, phrase};
use super::color;
use super::more::{Kinds, led, spelled, times};
use super::*;

/// 장르의 이름. 바꾸려면 여기만 고친다(이미 지은 곡의 첫 줄은 옛 이름을 부른다).
pub(super) const NAME: &str = "shanty";
pub(super) const ABOUT: &str = "뱃노래: 큰북과 손북이 미는 바다. 바이올린이 짧은 활로 묻고 여럿이 대답하다, 긴 활로 노래한다";

const FIRST: &[&str] = &["Open", "Northern", "Salt", "Seven", "Rolling", "Harbor", "Windward", "Copper"];
const SECOND: &[&str] = &["Shanty", "Sails", "Tide", "Compass", "Crossing", "Mariner", "Landfall", "Anchor"];

/// 짧은 활. 앞 마디는 홀로 묻고, 뒤 마디는 여럿이 대답한다.
const CALL: hook::Voice = hook::Voice {
    say: &[
        ("x--x--x-x-x-x---", 2.0), ("x-x-x--xx-x-x---", 1.5), ("x---x-x-x--xx---", 1.5), ("x--xx-x-x---x---", 2.0),
        ("x-x-x---x-x-x---", 1.5), ("x--x--x-x---x-x-", 1.0),
    ],
    breathe: &[
        ("x--x--x-----....", 2.5), ("x-x-x---x---....", 2.0), ("x---x-x-x---....", 1.5), ("x---x---x---....", 1.0),
    ],
    close: &[("x--x--x-----....", 2.0), ("x-x-x-------....", 1.5), ("x---x---x---....", 1.0)],
    low: 64,
    // 짧은 음은 높은 줄에 올리지 않는다.
    high: 81,
    jump: &[(3, 2.0), (4, 2.5), (2, 1.0)],
    stay: 1.6,
    fresh: 1.0,
    early: 0.6,
};

/// 긴 활. 돛이 오른 뒤의 노래.
const HAUL: hook::Voice = hook::Voice {
    say: &[
        ("x-----------x---", 2.0), ("x-------x---x---", 2.0), ("x-----x---------", 2.0), ("x-----x-----x---", 1.5), ("x-------x-------", 1.0),
    ],
    breathe: &[
        ("x---------------", 1.5), ("x-----------....", 2.5), ("x-----x-----....", 2.0), ("x---x-------....", 1.5),
    ],
    close: &[("x-----------....", 2.5), ("x-----x---------", 1.5), ("x---x-----------", 1.0)],
    low: 69,
    high: 86,
    jump: &[(3, 2.0), (4, 2.5), (5, 1.5)],
    stay: 0.8,
    fresh: 0.6,
    early: 0.7,
};

const PLANS: &[(Plan, f32)] = &[
    (&[
        ("in", 4, "wave hand?2 drone"),
        ("call", 8, "wave hand drum? strum? bass? ask answer swell"),
        ("haul", 8, "drum big hand shake strum bass pad song low fall"),
        ("crew", 8, "drum big? hand strum bass stamp ask answer2"),
        ("break", 8, "wave cello song? strum?2 roll rise swell"),
        ("peak", 16, "drum big hand shake strum bass pad chop stamp song12 low fall"),
        ("out", 4, "wave hand?1 ask? last cello1"),
    ], 2.0),
    // 반주 없이 바이올린이 먼저 묻는다.
    (&[
        ("in", 4, "wave ask? drone"),
        ("call", 8, "hand drum? strum? bass? ask answer swell"),
        ("haul", 8, "drum big hand shake strum bass pad song low fall"),
        ("crew", 8, "drum big? hand strum bass stamp ask answer2"),
        ("break", 8, "wave cello drone song? hand?2 roll rise swell"),
        ("peak", 16, "drum big hand shake strum bass pad chop stamp song12 low fall"),
        ("out", 4, "wave hand?1 last cello1"),
    ], 1.5),
];

const CLEAR: Kinds = [
    &[("", 3.0), ("add9", 1.0)],
    &[("m7", 1.0), ("m", 1.0)],
    &[("m", 1.0), ("m7", 1.0)],
    &[("", 2.0), ("add9", 1.5)],
    &[("", 3.0)],
    &[("m", 2.0), ("m7", 1.0)],
    &[("maj7", 1.0)],
    &[("", 2.0), ("add9", 1.0)],
    &[("7", 1.0)],
];

/// 짧은 활의 글. 음마다 활을 바꾸고 긴 음은 끝을 조금 비운다. 한 칸짜리만 다음 음에 이어 켠다.
fn strokes(m: &[Tone], bars: u32, mark: &str) -> String {
    (0..bars)
        .map(|b| {
            let (mut words, mut now) = (Vec::new(), 0);
            for t in m.iter().filter(|t| t.at / 16 == b) {
                let at = t.at % 16;
                if at > now {
                    words.push(format!("-:{}", at - now));
                }
                let next = m.iter().find(|n| n.at == t.at + t.len);
                let len = if t.len >= 4 { t.len - 1 } else { t.len };
                let join = t.len == 1 && next.is_some_and(|n| n.pitch != t.pitch);
                words.push(format!("{}:{len}{mark}{}", pitch_name(t.pitch), if join { "~" } else { "" }));
                now = at + len;
            }
            if words.is_empty() {
                return "-".to_string();
            }
            if now < 16 {
                words.push(format!("-:{}", 16 - now));
            }
            words.join(" ")
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// 홀로 묻는 음인가. 대답 끝에서 다음 말로 미리 들어가는 음도 묻는 쪽이다.
fn asks(t: &Tone) -> bool {
    t.at % 32 < 16 || t.at % 32 >= 28
}

fn moved(m: &[Tone], by: i32) -> Vec<Tone> {
    m.iter().map(|t| Tone { pitch: t.pitch + by, ..*t }).collect()
}

/// 현이 화음의 위 두 음을 짧게 끊는다.
fn chopped(h: &Harmony, n: usize, beat: &str) -> String {
    repeat(&(0..n as u32).map(|b| {
        let set = rungs(h, b * 16, 60, 74);
        beat.chars().enumerate().map(|(k, c)| {
            if c == '.' || set.is_empty() {
                return "-:1".to_string();
            }
            let p = set[set.len() - 1 - (k / 8 % 2).min(set.len() - 1)];
            format!("{}:1{}", pitch_name(p), if c == 'X' { "" } else { "?" })
        }).collect::<Vec<_>>().join(" ")
    }).collect::<Vec<_>>())
}

pub fn shanty(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    // 바이올린의 빈 줄이 울리는 조.
    let tonic = g.pick(&[(2, 3.0), (7, 2.5), (9, 1.5), (0, 1.0), (5, 0.7)]);
    // 0=I 1=ii 2=iii 3=IV 4=V 5=vi 7=♭VII. 묻는 두 마디와 대답이 같은 화음으로 돌아온다.
    let line = g.pick(&[
        ([0usize, 3, 0, 4, 0, 3, 4, 0], 2.0),
        ([0, 4, 5, 3, 0, 4, 3, 0], 2.0),
        ([0, 7, 3, 0, 0, 7, 4, 0], 1.5),
        ([5, 3, 0, 4, 5, 3, 4, 0], 1.5),
        ([0, 5, 3, 4, 0, 5, 4, 0], 1.0),
    ]);
    // 긴 노래는 으뜸화음 밖에서 떠난다.
    let far = g.pick(&[
        ([3usize, 4, 0, 5, 3, 4, 0, 0], 2.0),
        ([3, 0, 4, 5, 3, 0, 4, 0], 2.0),
        ([5, 3, 0, 4, 5, 3, 4, 0], 1.5),
        ([3, 4, 5, 0, 3, 4, 7, 4], 1.0),
        ([0, 2, 3, 4, 5, 3, 4, 0], 1.0),
    ]);
    let near = spelled(g, &line, &CLEAR, tonic);
    let open = spelled(g, &far, &CLEAR, tonic);
    let call = hook::hook(&mut Dice::new(seed("melody"), 2 + 1000 * salt), &CALL, &near);
    let [one, two] = hook::pair(&mut Dice::new(seed("melody"), 12 + 1000 * salt), &HAUL, &open);
    let (ask, answer): (Vec<Tone>, Vec<Tone>) = call.iter().copied().partition(asks);

    let r = &mut Dice::new(seed("rhythm"), 3);
    // 3+3+2. 넷째 마디는 자리를 하나 채우고, 구간의 끝은 다음 대목으로 굴러 들어간다.
    let step: [&str; 3] = r.pick(&[
        (["X.....x.....x...", "X.....x.....x.x.", "X.....x...x.x.x."], 2.0),
        (["X.....x...x.....", "X.....x...x...x.", "X.....x.x...x.x."], 1.5),
        (["X.....X.....x.x.", "X.....X.....x.xx", "X.....X...x.xxx."], 1.0),
    ]);
    let big: [&str; 3] = r.pick(&[
        (["......x.....X...", "......x.....X.xx", "......x.x.x.XxXx"], 2.0),
        (["......X.......x.", "......X.....x.x.", "......X.xxx.XxXx"], 1.5),
        (["............X.x.", "......x.....X.x.", "....x.x.x.xxXxXx"], 1.0),
    ]);
    let hand: [&str; 2] = r.pick(&[
        (["X.oxo.Xoo.xoX.xo", "X.oxo.Xoo.xoXoxx"], 2.0),
        (["X.xoo.X.xoo.Xoxo", "X.xoo.X.xooxXoxx"], 1.5),
        (["XoxooxXoxooxXoxo", "XoxooxXoxooxXxxx"], 1.5),
    ]);
    let strum: [&str; 2] = r.pick(&[
        (["*:3 *:3? *:2? *:3 *:3? *:2?", "*:3 *:3? *:2? *:4 *:2? *:2"], 2.0),
        (["*:6 *:2? *:4 *:2? *:2?", "*:6 *:2? *:4 *:4"], 1.5),
        (["*:3 *:3? *:6 *:2? *:2?", "*:3 *:3? *:4 *:3? *:3"], 1.0),
    ]);
    let low: [&str; 3] = r.pick(&[
        (["N:6 N:6 U:4", "N:6 N:6 U:2 N:2", "N:6 N:4 U:2 T:4"], 2.0),
        (["N:6 N:4 U:2 N:4", "N:6 N:4 U:2 U:4", "N:6 N:6 T:4"], 1.5),
    ]);
    let chop = r.pick(&[("X..x..x.X..x..x.", 2.0), ("X..x..X..x..X.x.", 1.5), ("X.xx..x.X.xx..x.", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let plan = Dice::new(seed("form"), 5).pick(PLANS);
    let insts = vec![
        inst("kick", "stomp plt=0.1 rev=0".to_string(), -16.5),
        inst("big", "tom live=0.7 rev=0 plt=0.3 tune=-6 pan=-0.12".to_string(), -20.5),
        inst("hand", s.pick(&[("conga live=1 rev=0 plt=0.12 loose=4 tune=-1 pan=0.22", 2.0), ("conga live=1 rev=0 plt=0.12 loose=4 tune=-4 pan=0.22", 1.5)]).to_string(), -23.0),
        inst("shaker", "shaker live=1 loose=6 pan=-0.45 cut=12000".to_string(), -29.0),
        inst("stamp", "clap live=1 loose=6 plt=0.25 rev=0 cut=5000".to_string(), -26.0),
        inst("bass", s.pick(&[("finger duck=0.2", 2.0), ("round late=0 duck=0.2 drive=0.35 sub=0.35", 1.0)]).to_string(), -18.5),
        inst("violin", "violin front=1".to_string(), -16.0),
        inst("second", "violins pan=-0.35 spread=1 give=0.3".to_string(), -23.0),
        // 대답도 앞에 서는 목소리다. 연출이 첫 대목에서 빼지 않는다.
        inst("crew", "violins front=1 pan=0.3 spread=1".to_string(), -19.5),
        inst("deck", "cello pan=-0.35".to_string(), -20.5),
        inst("strum", s.pick(&[("jangle give=0.3 spread=0.9 cut=6000 pan=0.35", 2.0), ("jangle give=0.3 spread=0.9 cut=5000 pan=0.35 damp=0.2", 1.0)]).to_string(), -23.5),
        inst("chop", "violins body=0.3 a=0.01 r=0.09 gate=0.6 vib=0 give=0.5 pan=-0.3 plt=0.2".to_string(), -25.5),
        inst("strings", "violins a=0.25 r=0.7 spread=1 give=0.5 mud=-2 plt=0.5".to_string(), -22.5),
        inst("cello", "cello pan=-0.12".to_string(), -21.5),
        inst("wave", "breeze a=1.3 r=1.6 cut=1100".to_string(), -36.0),
        inst("fall", "boom rev=0 plt=0.4 cut=2200".to_string(), -24.0),
        inst("riser", "riser cut=4500".to_string(), -36.0),
        inst("swell", "swell cut=6000 plt=0.3".to_string(), -31.0),
    ];
    let title = title(s, FIRST, SECOND);
    let head = format!(
        "title {title}\ntempo {}\nloudness -13\nspace 2.4\nplate 2\nroom 0.35\npump 0.1\ndrums 0.35\nclip 1\nmono 110\nwide 0.9\n",
        s.between(134.0, 143.0) as u32
    );
    let hit = "X...............";
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        // 부르는 대목과 노래하는 대목은 화음이 다르다.
        let h = if words.contains("song") { &open } else { &near };
        // 끝은 묻는 말의 첫 두 마디를 떠올린 뒤 으뜸화음에 머문다.
        let bar = |b: usize| if *name == "out" && b >= 2 { 7 } else { b % 8 };
        let of = |f: &dyn Fn(usize) -> String| if n > 8 { format!("{} | {}", f(8), f(8)) } else { f(n) };
        let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
        let deep = |n: usize| (0..n as u32).map(|b| format!("{}:16", pitch_name(h.slot(b * 16).bass + 12))).collect::<Vec<_>>().join(" | ");
        let both = |a: &[Tone], b: &[Tone]| format!("{} | {}", bowing(a, 8, ""), bowing(b, 8, ""));
        let strums = |n: usize, mark: &str| {
            let beat = (0..n).map(|b| strum[(b % 4 == 3) as usize]).collect::<Vec<_>>().join(" | ");
            let beat = if mark.is_empty() { beat } else { beat.split(' ').map(|w| if w.starts_with('*') && !w.ends_with('?') { format!("{w}?") } else { w.to_string() }).collect::<Vec<_>>().join(" ") };
            filled(&beat, &h.slots, |s| &s.keys)
        };
        sheet.open(name, n);
        sheet.put("chords", Harmony::text(&(0..n).map(|b| h.bars[bar(b)].clone()).collect::<Vec<Bar>>()));
        for word in words.split_whitespace() {
            let mut also = None;
            let (part, text) = match word {
                "drum" => ("kick", phrase(n, step[0], step[1], step[2])),
                "drum?" => ("kick", phrase(n, "x...............", "x...........o...", step[2])),
                "big" => ("big", phrase(n, big[0], big[1], big[2])),
                "big?" => ("big", phrase(n, "-", big[0], big[2])),
                "roll" => ("big", (0..n).map(|b| if b + 2 == n { "o.....o.....o.o." } else if b + 1 == n { "o.ooo.ooxoxxxxXx" } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "hand" => ("hand", phrase(n, hand[0], hand[1], hand[1])),
                "hand?2" => ("hand", later(n, n / 2, "x.....o.....o.oo")),
                "hand?1" => ("hand", only(n, 0, "x.....o.....o...")),
                "shake" => ("shaker", times("o.x.o.x.o.x.o.xo", n)),
                "stamp" => ("stamp", times("....x.......x...", n)),
                "bass" => ("bass", of(&|n| led(h, &(0..n).map(|b| match b % 8 { 3 => low[1], 7 => low[2], _ => low[0] }).collect::<Vec<_>>()))),
                "bass?" => ("bass", led(h, &vec!["N:12 -:4"; n])),
                "strum" => ("strum", of(&|n| strums(n, ""))),
                "strum?" => ("strum", strums(n, "?")),
                "strum?2" => ("strum", vec!["-"; n / 2].join(" | ") + " | " + &super::aria::unrolled(&strums(n, "?")).split(" | ").skip(n / 2).collect::<Vec<_>>().join(" | ")),
                "ask" => ("violin", strokes(&ask, 8, "")),
                // 첫 물음만, 멀리서.
                "ask?" => ("violin", strokes(&ask.iter().filter(|t| t.at < 28).copied().collect::<Vec<_>>(), n as u32, "?")),
                // 여럿이 한 옥타브로 대답한다. 둘째 대목에는 홀로 묻던 바이올린도 함께 외친다.
                "answer" | "answer2" => {
                    also = Some(("deck", strokes(&moved(&answer, -12), 8, "")));
                    if word == "answer2" {
                        sheet.put("second", strokes(&under(&answer, h), 8, ""));
                    }
                    ("crew", strokes(&answer, 8, ""))
                }
                "song" => ("violin", bowing(&one, 8, "")),
                "song?" => ("violin", bowing(&moved(&one, -12), 8, "?")),
                "song12" => ("violin", both(&one, &two)),
                "low" => ("second", if n > 8 { both(&under(&one, h), &under(&two, h)) } else { bowing(&under(&one, h), 8, "") }),
                "chop" => ("chop", of(&|n| chopped(h, n, chop))),
                "pad" => ("strings", of(&pads)),
                "last" => ("strings", (0..n).map(|b| if b == 2 { format!("[{}]:16", near.slot(112).pad.iter().map(|p| pitch_name(*p)).collect::<Vec<_>>().join(" ")) } else { "-".to_string() }).collect::<Vec<_>>().join(" | ")),
                "cello" => ("cello", deep(n)),
                "cello1" => ("cello", only(n, 2, &format!("{}:16", pitch_name(near.slot(112).bass + 12)))),
                // 으뜸음을 길게 깔되, 부딪치는 화음에서는 그 근음으로 비킨다.
                "drone" => ("strings", (0..n as u32).map(|b| {
                    let (root, home) = (h.slot(b * 16).bass + 24, near.slot(112).bass + 24);
                    format!("{}:16?", pitch_name(if h.rough(b * 16, home) == 0 { home } else { root }))
                }).collect::<Vec<_>>().join(" | ")),
                // 두 마디에 한 번 밀려왔다 물러난다.
                "wave" => ("wave", (0..n).map(|b| if b % 2 == 0 { format!("{}:14 -:2", pitch_name(h.slot(bar(b) as u32 * 16).pad[0])) } else { "-".to_string() }).collect::<Vec<_>>().join(" | ")),
                "fall" => ("fall", only(n, 0, hit)),
                "rise" => ("riser", only(n, n - 1, hit)),
                "swell" => ("swell", only(n, n - 1, hit)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
            if let Some((part, text)) = also {
                sheet.put(part, text);
            }
        }
    }
    Song { head, insts, moves: String::new(), body: sheet.done(), aim: Some(color::SEA), tone: [0.0; 5] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_asks_and_the_crew_answers_and_the_words_come_back() {
        let mut back = 0;
        for seed in 0..24 {
            let score = Score::parse(&shanty(&|_| seed, 0).text()).unwrap();
            let bar = 3840;
            let start = |name: &str| score.sections.iter().find(|x| x.name.contains(name)).unwrap().start as u32 * bar;
            let part = |name: &str| &score.parts.iter().find(|p| p.name == name).unwrap().notes;
            let from = start("call");
            let inside = |name: &str| part(name).iter().filter(|n| n.start >= from && n.start < from + 8 * bar).collect::<Vec<_>>();
            let (ask, crew) = (inside("violin"), inside("crew"));
            assert!(!ask.is_empty() && !crew.is_empty());
            // 두 쪽이 겹쳐 말하지 않는다.
            assert!(ask.iter().all(|a| crew.iter().all(|c| a.start + a.dur <= c.start || c.start + c.dur <= a.start)), "seed {seed}");
            let word = |b: u32| ask.iter().filter(|n| n.start - from >= b * bar && n.start - from < (b + 1) * bar).map(|n| (n.start % bar, n.pitch)).collect::<Vec<_>>();
            back += [2, 4, 6].iter().any(|b| word(*b) == word(0)) as u32;
            // 짧은 활은 높은 줄에 오르지 않고, 긴 노래도 D6에서 멈춘다.
            assert!(ask.iter().all(|n| n.pitch <= CALL.high));
            assert!(part("violin").iter().all(|n| n.pitch <= HAUL.high));
        }
        assert!(back >= 18, "{back}/24");
    }

    /// 연출이 층을 늦게 들일 때 대답을 빼면 묻는 말만 남는다.
    #[test]
    fn no_question_is_left_without_an_answer() {
        for seed in 0..4 {
            let score = Score::parse(&song(NAME, seed, &[]).unwrap()).unwrap();
            let crew = &score.parts.iter().find(|p| p.name == "crew").unwrap().notes;
            for x in score.sections.iter().filter(|x| x.name.contains("call") || x.name.contains("crew")) {
                let (from, to) = (x.start as u32 * 3840, (x.start + x.bars) as u32 * 3840);
                assert!(crew.iter().any(|n| n.start >= from && n.start < to), "seed {seed} {}", x.name);
            }
        }
    }

    #[test]
    fn the_long_bow_is_much_longer_than_the_short_one() {
        for seed in 0..12 {
            let h = spelled(&mut Dice::new(seed, 1), &[0, 3, 0, 4, 0, 3, 4, 0], &CLEAR, 2);
            let mean = |m: Vec<Tone>| m.iter().map(|t| t.len).sum::<u32>() as f32 / m.len() as f32;
            let (short, long) = (mean(hook::hook(&mut Dice::new(seed, 2), &CALL, &h)), mean(hook::hook(&mut Dice::new(seed, 3), &HAUL, &h)));
            assert!(long > 1.7 * short, "seed {seed}: {short} {long}");
        }
    }
}
