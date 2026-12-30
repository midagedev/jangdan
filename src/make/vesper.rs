//! 밤하늘. 하프가 열고, 가사 없는 소프라노가 길게 노래한다. 합창과 현이 겹치고, 마지막에 조가 장2도 위로 오른다.
//!
//! 목소리를 아낀다. 첫 절정 뒤에는 현이 가락을 받고, 쉼에서 목소리만 남았다가 모두 함께 돌아온다.
//! 북은 네 박으로 달리지 않는다. 느린 큰북과 잔걸음의 작은북이 빠른 하프 아래에서 크게 걷는다.

use super::aria::{bowing, rungs, running, under, unrolled};
use super::club::{Plan, Sheet, only, phrase};
use super::color;
use super::more::{Kinds, led, spelled, times};
use super::*;

const FIRST: &[&str] = &["Quiet", "Silver", "Falling", "Hidden", "Winter", "Paper", "Distant", "Seventh"];
const SECOND: &[&str] = &["Vesper", "Constellation", "Observatory", "Starfield", "Orbit", "Nightfall", "Comet", "Lullaby"];

/// 소프라노의 노래. 두 마디에 한 번은 숨을 쉰다.
const SONG: hook::Voice = hook::Voice {
    say: &[
        ("x-------x-------", 2.0), ("x-----------x---", 2.0), ("x-------x---x---", 2.0), ("x-----x---------", 1.5),
        ("x---x---x-------", 1.0), ("....x---x-------", 1.0), ("x-----x-x-------", 1.0),
    ],
    breathe: &[
        ("x-----------....", 2.5), ("x---x-------....", 2.0), ("x-------x---....", 2.0), ("x-----x-----....", 1.5), ("x---x---x---....", 0.8),
    ],
    close: &[("x-----------....", 2.5), ("x---x-------....", 1.5), ("x-----x-----....", 1.0)],
    low: 69,
    // 마지막에 장2도 오르면 C#6이다. 그 위는 소리가 가늘어진다.
    high: 83,
    jump: &[(3, 2.0), (4, 2.5), (5, 1.2)],
    stay: 0.8,
    fresh: 0.6,
    early: 0.5,
};

/// 마지막 절정이 오르는 만큼.
const LIFT: i32 = 2;

const PLANS: &[(Plan, f32)] = &[
    (&[
        ("in", 4, "harp air"),
        ("verse", 8, "harp? song? cello pad?2 air rise swell"),
        ("lift", 8, "drum snare bass gallop harp2 song2 choir pad star fall"),
        // 목소리를 아낀다. 현이 같은 노래를 받는다.
        ("bows", 8, "drum snare? bass gallop harp2 bows pad shake"),
        ("break", 8, "harp? cello song? air choir?2 roll rise swell"),
        ("peak", 16, "+ drum snare bass gallop harp2 song12 low choir pad bows12 star shake fall"),
        ("out", 4, "+ harp? last cello1 air"),
    ], 2.0),
    // 합창이 멀리서 먼저 열고, 쉼에서는 반주 없이 노래한다.
    (&[
        ("in", 4, "choir? air harp?"),
        ("verse", 8, "harp? song? cello air rise swell"),
        ("lift", 8, "drum snare bass gallop harp2 song2 choir pad star fall"),
        ("bows", 8, "drum? bass gallop harp2 bows choir shake"),
        ("break", 8, "song? cello pad?2 air roll rise swell"),
        ("peak", 16, "+ drum snare bass gallop harp2 song12 low choir pad bows12 star shake fall"),
        ("out", 4, "+ harp? last cello1 air"),
    ], 1.5),
];

const CLEAR: Kinds = [
    &[("add9", 2.0), ("", 2.0)],
    &[("m7", 1.0)],
    &[("m7", 1.0), ("m", 0.7)],
    &[("maj7", 1.5), ("add9", 2.0), ("", 1.0)],
    &[("", 2.0), ("add9", 1.0)],
    &[("m", 1.5), ("m7", 1.5)],
    &[("maj7", 1.0)],
    &[("add9", 1.0)],
    &[("7", 1.0)],
];

/// 하프의 물결. 한 마디에 한 번 올랐다가 내려온다.
fn harping(h: &Harmony, n: usize, order: &[usize; 8], mark: &str) -> String {
    let bars: Vec<String> = (0..n as u32)
        .map(|b| {
            let bass = h.slot(b * 16).bass + 12;
            let set = rungs(h, b * 16, bass + 5, bass + 36);
            (0..8).map(|k| {
                let p = if k == 0 || set.is_empty() { bass } else { set[order[k].min(set.len() - 1)] };
                format!("{}:2{}", pitch_name(p), if k == 0 { "" } else { mark })
            }).collect::<Vec<_>>().join(" ")
        })
        .collect();
    repeat(&bars)
}

/// 낮은 현의 말달리기. 근음과 5음이나 옥타브를 짧게 끊는다.
fn gallop(h: &Harmony, n: usize, beat: &str) -> String {
    let bars: Vec<String> = (0..n as u32)
        .map(|b| {
            let bass = h.slot(b * 16).bass + 12;
            let set = rungs(h, b * 16, bass + 5, bass + 13);
            let up = set.last().copied().unwrap_or(bass);
            beat.chars().map(|c| match c {
                'X' => format!("{}:1", pitch_name(bass)),
                'x' => format!("{}:1?", pitch_name(bass)),
                'u' => format!("{}:1", pitch_name(up)),
                _ => "-:1".to_string(),
            }).collect::<Vec<_>>().join(" ")
        })
        .collect();
    repeat(&bars)
}

pub fn vesper(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let tonic = Dice::new(seed("harmony"), 6).pick(&[(2, 3.0), (0, 2.0), (10, 1.0), (3, 1.5), (5, 1.0), (7, 1.0)]);
    let line = Dice::new(seed("harmony"), 7).pick(&[
        ([3usize, 4, 2, 5, 3, 4, 0, 0], 2.0),
        ([5, 3, 0, 4, 5, 3, 4, 0], 2.0),
        ([3, 0, 4, 5, 3, 0, 1, 4], 1.5),
        ([0, 2, 5, 3, 0, 2, 3, 4], 1.5),
        ([5, 2, 3, 0, 1, 5, 3, 4], 1.0),
        // 셋째 화음이 단조 쪽으로 한 번 기운다.
        ([3, 4, 8, 5, 1, 4, 0, 0], 1.5),
    ]);
    // 두 조가 같은 주사위로 같은 화음을 고른다.
    let at = |up: i32| spelled(&mut Dice::new(seed("harmony"), 1), &line, &CLEAR, (tonic + up) % 12);
    let (home, high) = (at(0), at(LIFT));
    let tunes = hook::pair(&mut Dice::new(seed("melody"), 2 + 1000 * salt), &SONG, &home);
    let risen = tunes.clone().map(|m| m.iter().map(|t| Tone { pitch: t.pitch + LIFT, ..*t }).collect::<Vec<_>>());

    let r = &mut Dice::new(seed("rhythm"), 3);
    let order: &[usize; 8] = r.pick(&[(&[0, 1, 2, 4, 6, 5, 3, 2], 2.0), (&[0, 2, 3, 5, 7, 5, 4, 2], 1.5), (&[0, 1, 3, 5, 6, 4, 3, 1], 1.5)]);
    let spin: &[usize] = r.pick(&[(&[0, 2, 4][..], 2.0), (&[4, 2, 0, 3, 1], 1.5), (&[0, 3, 1, 4], 1.0)]);
    let step: [&str; 3] = r.pick(&[
        (["X.........x.....", "X.....x...x.....", "X.......X.x.x.x."], 2.0),
        (["X.....x.........", "X.....x.....x...", "X.....x.X...x.x."], 1.5),
        (["X..x......x.....", "X..x......x..x..", "X..x....X.x.x.x."], 1.0),
    ]);
    // 셋째 박이 크고 사이는 여리게 굴린다.
    let snare: [&str; 2] = r.pick(&[
        (["....o..oX..o..o.", "....o..oX..oo.xx"], 2.0),
        (["..o...o.X..o..oo", "..o...o.X.ooxxxX"], 1.5),
        (["....o...X.o..o..", "....o...X.ooxoxx"], 1.0),
    ]);
    let run = r.pick(&[("X.xuX.xuX.xuX.xu", 2.0), ("X.xxu.xxX.xxu.xx", 2.0), ("X..xu..xX..xu.xx", 1.0)]);
    let low: [&str; 3] = r.pick(&[
        (["N:10 N:6", "N:10 U:6", "N:8 N:4 T:4"], 2.0),
        (["N:6 N:10", "N:6 N:6 U:4", "N:6 N:6 T:4"], 1.5),
    ]);
    let open = "X...............";

    let s = &mut Dice::new(seed("sound"), 4);
    let plan = Dice::new(seed("form"), 5).pick(PLANS);
    let insts = vec![
        inst("kick", "stomp plt=0.15 rev=0".to_string(), -17.5),
        inst("snare", "skin live=1 rev=0 plt=0.35 pan=0.08".to_string(), -23.0),
        inst("tom", "tom live=0.8 rev=0 plt=0.3 tune=-3 pan=-0.2".to_string(), -25.0),
        inst("shaker", "shaker live=1 loose=6 pan=-0.3".to_string(), -33.0),
        inst("bass", "sub duck=0.25 sub=0.2 drive=0.35 a=0.012 r=0.12".to_string(), -19.0),
        inst("voice", "soprano front=1".to_string(), -16.5),
        inst("second", "sopranos uni=3 pan=0.2 give=0.3".to_string(), -24.5),
        inst("choir", "sopranos give=0.55 duck=0.1 mud=-2".to_string(), -22.5),
        inst("harp", s.pick(&[("harp cut=4800 give=0.35 plt=0.2 pan=0.12", 2.0), ("harp cut=4800 give=0.35 plt=0.2 pan=0.12 damp=0.15", 1.0)]).to_string(), -21.0),
        inst("star", s.pick(&[("glass give=0.5 plt=0.35 del=0.3 cut=5200", 1.5), ("musicbox give=0.5 rev=0 plt=0.4 del=0.3 dly=0", 1.5), ("harp give=0.5 plt=0.4 del=0.3", 1.0)]).to_string(), -28.0),
        inst("bows", "violins pan=-0.18 give=0.25".to_string(), -20.0),
        inst("gallop", "violins body=0.3 a=0.008 r=0.08 gate=0.5 vib=0 give=0.5 pan=-0.25 plt=0.2".to_string(), -25.5),
        inst("strings", "violins a=0.3 r=0.8 give=0.55 mud=-2 plt=0.4".to_string(), -25.0),
        inst("cello", "cello pan=-0.12".to_string(), -21.5),
        inst("air", "breeze a=1.5 r=1.8".to_string(), -45.0),
        inst("fall", "boom rev=0 plt=0.45 cut=2200".to_string(), -24.0),
        inst("riser", "riser cut=4500".to_string(), -36.0),
        inst("swell", "swell cut=6000 plt=0.35".to_string(), -30.0),
    ];
    let title = title(s, FIRST, SECOND);
    let head = format!(
        "title {title}\ntempo {}\nloudness -14\nspace 3.2\nplate 2.8\nroom 0.25\npump 0.1\ndrums 0.25\nclip 0.8\nmono 110\nwide 0.5\n",
        s.between(134.0, 143.0) as u32
    );
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        let up = words.starts_with('+');
        let (h, [one, two]) = if up { (&high, &risen) } else { (&home, &tunes) };
        // 여덟 마디 화음을 도는 겹. 열여섯 마디면 두 번 돈다.
        let of = |f: &dyn Fn(usize) -> String| if n > 8 { format!("{} | {}", f(8), f(8)) } else { f(n) };
        let half = |x: String| vec!["-"; n / 2].join(" | ") + " | " + &unrolled(&x).split(" | ").skip(n / 2).collect::<Vec<_>>().join(" | ");
        let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
        let deep = |n: usize| (0..n as u32).map(|b| format!("{}:16", pitch_name(h.slot(b * 16).bass + 12))).collect::<Vec<_>>().join(" | ");
        let both = |a: &[Tone], b: &[Tone]| format!("{} | {}", bowing(a, 8, ""), bowing(b, 8, ""));
        sheet.open(name, n);
        sheet.put("chords", Harmony::text(&(0..n).map(|b| h.bars[b % 8].clone()).collect::<Vec<Bar>>()));
        for word in words.trim_start_matches('+').split_whitespace() {
            let (part, text) = match word {
                "drum" => ("kick", phrase(n, step[0], step[1], step[2])),
                "drum?" => ("kick", phrase(n, open, step[1], step[2])),
                "snare" => ("snare", phrase(n, snare[0], snare[0], snare[1])),
                "snare?" => ("snare", phrase(n, "........x.......", "........x.....oo", snare[1])),
                // 쉼의 끝에서 멀리서 굴러오는 북.
                "roll" => ("tom", (0..n).map(|b| if b + 2 == n { "........o.o.o.oo" } else if b + 1 == n { "o.ooo.ooxoxxxxXx" } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "shake" => ("shaker", times("o.x.o.x.o.x.o.xo", n)),
                "bass" => ("bass", of(&|n| led(h, &(0..n).map(|b| match b % 8 { 3 => low[1], 7 => low[2], _ => low[0] }).collect::<Vec<_>>()))),
                "gallop" => ("gallop", of(&|n| gallop(h, n, run))),
                "harp" => ("harp", of(&|n| harping(h, n, order, ""))),
                "harp?" => ("harp", of(&|n| harping(h, n, order, "?"))),
                "harp2" => ("harp", of(&|n| running(h, n, spin, 62))),
                "last" => ("strings", only(n, 0, &pads(1))),
                "star" => ("star", of(&|n| (0..n as u32).map(|b| {
                    // 노래와 반음으로 부딪칠 음은 쓰지 않는다.
                    let sung = |p: i32| [one, two].into_iter().flatten().any(|t| t.at < b * 16 + 16 && t.at + t.len > b * 16 && matches!((t.pitch - p).rem_euclid(12), 1 | 11));
                    let set: Vec<i32> = rungs(h, b * 16, 84, 97).into_iter().filter(|p| !sung(*p)).collect();
                    let k = b as usize;
                    if set.len() < 2 { "-".to_string() } else { format!("-:4 {}:4? -:2 {}:2? -:4", pitch_name(set[k % set.len()]), pitch_name(set[(k + 1) % set.len()])) }
                }).collect::<Vec<_>>().join(" | "))),
                                // 여리게. 절정과 견줘 한 걸음 물러선다.
                "song?" => ("voice", bowing(one, 8, "?")),
                "song2" => ("voice", bowing(two, 8, "")),
                "song12" => ("voice", both(one, two)),
                "low" => ("second", both(&under(one, h), &under(two, h))),
                "bows" => ("bows", bowing(one, 8, "")),
                // 절정에서는 목소리의 한 옥타브 아래를 켠다.
                "bows12" => ("bows", both(&down(one), &down(two))),
                "choir" => ("choir", of(&pads)),
                "choir?" => ("choir", of(&|n| filled(&times("*:16?", n), &h.slots, |s| &s.pad))),
                "choir?2" => ("choir", half(pads(n))),
                "pad" => ("strings", of(&pads)),
                "pad?2" => ("strings", half(pads(n))),
                "cello" => ("cello", deep(n)),
                "cello1" => ("cello", only(n, 0, &deep(1))),
                "air" => ("air", (0..n).map(|b| format!("{}:16", pitch_name(h.slot(b as u32 * 16).pad[0]))).collect::<Vec<_>>().join(" | ")),
                "fall" => ("fall", only(n, 0, open)),
                "rise" => ("riser", only(n, n - 1, open)),
                "swell" => ("swell", only(n, n - 1, open)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
        }
    }
    Song { head, insts, moves: String::new(), body: sheet.done(), aim: Some(color::STAR), tone: [0.0; 5] }
}

fn down(m: &[Tone]) -> Vec<Tone> {
    m.iter().map(|t| Tone { pitch: t.pitch - 12, ..*t }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_peak_is_the_same_song_two_steps_up_and_she_can_breathe() {
        for seed in 0..12 {
            let score = Score::parse(&vesper(&|_| seed, 0).text()).unwrap();
            let start = |name: &str| score.sections.iter().find(|x| x.name.contains(name)).unwrap().start as u32 * 3840;
            let voice = score.parts.iter().find(|p| p.name == "voice").unwrap();
            let words = |from: u32, bars: u32| voice.notes.iter().filter(|n| n.start >= from && n.start < from + bars * 3840).map(|n| (n.start - from, n.pitch)).collect::<Vec<_>>();
            let (verse, peak) = (words(start("verse"), 5), words(start("peak"), 5));
            assert_eq!(verse.iter().map(|(t, p)| (*t, p + LIFT)).collect::<Vec<_>>(), peak);
            assert!(voice.notes.iter().all(|n| n.pitch <= 85));
            // 네 마디를 넘겨 쉬지 않고 부르는 일이 없다.
            let mut from = voice.notes[0].start;
            for w in voice.notes.windows(2) {
                if w[1].start >= w[0].start + w[0].dur + 240 {
                    from = w[1].start;
                }
                assert!(w[1].start + w[1].dur - from <= 4 * 3840 + 1920, "seed {seed}: {} bars", (w[1].start + w[1].dur - from) as f32 / 3840.0);
            }
        }
    }
}
