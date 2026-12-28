//! 영상에 깔기 좋은 음악: 따뜻한 일렉트로니카와 밤의 투스텝. 앞은 작은 소리들만 주고받게 비워 두고, 드롭에서 둥근 저음이 한꺼번에 내려앉는다.
//!
//! 쓴 숫자는 비교 곡 둘(120 BPM과 100 BPM)을 마디마다 재서 얻었다. 드롭은 도입보다 9 dB쯤 크고, 큰 대목은 소리의 대부분이 120 Hz 아래다.

use super::club::{Plan, Sheet, later, only, phrase};
use super::color;
use super::hook::Voice;
use super::more::{Kinds, layer, rooted, spelled, times};
use super::*;

const WARM_A: &[&str] = &["Paper", "Amber", "Quiet", "Open", "First", "Soft", "Early", "Wooden"];
const WARM_B: &[&str] = &["Lantern", "Window", "Morning", "Signal", "Harbor", "Letter", "Garden", "Orbit"];
const NIGHT_A: &[&str] = &["Late", "Empty", "Foggy", "Blue", "Unlit", "Slow", "Borrowed", "Grey"];
const NIGHT_B: &[&str] = &["Platform", "Overpass", "Corridor", "Umbrella", "Night Bus", "Stairwell", "Curtain", "Ferry"];

/// 한 음절씩 또박또박, 넉넉히 비우는 작은 가락.
const SMALL: Voice = Voice {
    say: &[("x-----x-x---....", 2.0), ("..x---x---x-....", 2.0), ("x---x-----x-....", 1.5), ("x-----x-----x---", 1.5)],
    breathe: &[("x-------........", 2.0), ("x---x-----......", 1.5), ("..x-------......", 1.0)],
    close: &[("x-----------....", 2.0), ("x---x-------....", 1.0)],
    low: 67,
    high: 82,
    jump: &[(2, 1.0), (3, 2.0), (4, 1.5)],
    stay: 1.2,
    fresh: 0.25,
};

/// 밤길의 혼잣말. 박을 비켜 짧게 말하고 오래 쉰다.
const MURMUR: Voice = Voice {
    say: &[("..x--x--..x-....", 2.0), ("...x--x-x---....", 2.0), ("x-....x--x--....", 1.5), ("..x-----x--x----", 1.0)],
    breathe: &[("..x-----........", 2.0), ("...x--x---......", 1.5), ("................", 0.5)],
    close: &[("..x-------......", 2.0), ("x--x------......", 1.0)],
    low: 64,
    high: 79,
    jump: &[(2, 2.0), (3, 2.0), (4, 1.0)],
    stay: 1.6,
    fresh: 0.2,
};

/// 거슬리지 않는 화음 음들을 아래에서 위로.
fn rungs(h: &Harmony, at: u32, low: i32, high: i32) -> Vec<i32> {
    (low..=high).filter(|p| h.slot(at).chord.has(*p) && h.rough(at, *p) == 0).collect()
}

/// 여덟 마디를 도는 뜯는 무늬. `gaps`만큼씩 건너뛰며 치므로 마디와 어긋났다가 두 마디 만에 다시 만난다.
fn plucked(h: &Harmony, n: usize, gaps: &[u32], order: &[usize], low: i32, mark: &str) -> String {
    let mut at = Vec::new();
    for pair in 0..(n as u32).div_ceil(2) {
        let (mut t, mut k) = (0, 0);
        while t < 32 {
            at.push((pair * 32 + t, order[k % order.len()]));
            t += gaps[k % gaps.len()];
            k += 1;
        }
    }
    let end = n as u32 * 16;
    at.retain(|a| a.0 < end);
    let mut bars = vec![String::new(); n];
    for b in 0..n as u32 {
        let mine: Vec<_> = at.iter().filter(|a| a.0 / 16 == b).collect();
        let mut words = Vec::new();
        let first = mine.first().map_or(16, |a| a.0 % 16);
        if first > 0 {
            words.push(format!("-:{first}"));
        }
        for (i, (t, k)) in mine.iter().enumerate() {
            let set = rungs(h, *t, low, low + 19);
            let next = mine.get(i + 1).map_or((b + 1) * 16, |a| a.0);
            words.push(if set.is_empty() { format!("-:{}", next - t) } else { format!("{}:{}{}", pitch_name(set[k % set.len()]), next - t, if i == 0 && b % 2 == 0 { "" } else { mark }) });
        }
        bars[b as usize] = if mine.is_empty() { "-".to_string() } else { words.join(" ") };
    }
    repeat(&bars)
}

/// 뜯는 무늬가 두 마디(32칸)에서 비워 둔 칸들.
fn holes(gaps: &[u32]) -> Vec<u32> {
    let (mut t, mut k, mut hit) = (0, 0, Vec::new());
    while t < 32 {
        hit.push(t);
        t += gaps[k % gaps.len()];
        k += 1;
    }
    (0..32).filter(|c| !hit.contains(c)).collect()
}

/// 빈칸에 넣는 시계 같은 딸깍임, 두 마디.
fn ticking(d: &mut Dice, gaps: &[u32]) -> [String; 2] {
    let mut c = ['.'; 32];
    for t in holes(gaps) {
        if t % 2 == 0 && d.yes(0.65) {
            c[t as usize] = if t % 4 == 2 { 'x' } else { 'o' };
        }
    }
    [grid(&c[..16]), grid(&c[16..])]
}

/// 빈칸에서 뜯는 소리에 대답하는 작은 종. 두 마디에 세 번, 자리는 늘 같고 음은 화음을 따라간다.
fn answers(d: &mut Dice, h: &Harmony, n: usize, gaps: &[u32]) -> String {
    let free = holes(gaps);
    let mut at: Vec<u32> = Vec::new();
    for (low, high) in [(4, 12), (14, 22), (22, 30)] {
        let can: Vec<u32> = free.iter().copied().filter(|t| *t >= low && *t < high && t % 2 == 0 && at.last().is_none_or(|l| t - l >= 4)).collect();
        if !can.is_empty() {
            at.push(can[d.below(can.len())]);
        }
    }
    let steps = d.pick(&[([2usize, 1, 0], 2.0), ([0, 2, 1], 1.5), ([1, 2, 0], 1.0)]);
    let bars: Vec<String> = (0..n as u32).map(|b| {
        let (mut words, mut now) = (Vec::new(), 0);
        for (k, t) in at.iter().enumerate().filter(|x| x.1 / 16 == b % 2) {
            let cell = t % 16;
            let set = rungs(h, b * 16 + cell, 74, 88);
            if set.is_empty() {
                continue;
            }
            if cell > now {
                words.push(format!("-:{}", cell - now));
            }
            let long = 2.min(16 - cell);
            words.push(format!("{}:{long}?", pitch_name(set[steps[k] % set.len()])));
            now = cell + long;
        }
        if now == 0 {
            return "-".to_string();
        }
        if now < 16 {
            words.push(format!("-:{}", 16 - now));
        }
        words.join(" ")
    }).collect();
    repeat(&bars)
}

/// 두 마디 무늬를 `n`마디까지.
fn times2(two: &[String; 2], n: usize) -> String {
    repeat(&(0..n).map(|b| two[b % 2].clone()).collect::<Vec<_>>())
}

/// 음높이 없는 바람. 적는 음은 화음에서 고른다.
fn hiss(h: &Harmony, n: usize) -> String {
    (0..n).map(|b| format!("{}:16", pitch_name(h.slot(b as u32 * 16).pad[0]))).collect::<Vec<_>>().join(" | ")
}

/// 도입은 뜯는 소리와 그 빈칸을 채우는 작은 소리들, 드롭은 저음과 킥이 함께. 끝은 화음 하나를 오래 둔다.
const WARMS: &[(Plan, f32)] = &[
    (&[
        ("in", 8, "pluck ticks bell air padlate rise swell"),
        ("drop", 8, "kick bass pluck chord off clicks fall"),
        ("tune", 8, "hold bass pluck chord song off clicks hat clap pad"),
        ("break", 4, "pad pluck bell air ring rise swell"),
        ("peak", 16, "kick bass pluck chord song2 high off clicks hat clap pad fall"),
        ("out", 4, "pluck2 last air"),
    ], 2.0),
    // 피아노가 먼저 말을 꺼내고, 드롭 뒤에 그 말을 다시 한다.
    (&[
        ("in", 4, "ring air"),
        ("rise", 8, "songsoft pluck ticks pad air rise swell"),
        ("drop", 8, "kick bass pluck chord off clicks fall"),
        ("tune", 8, "hold bass pluck chord song off clicks hat clap"),
        ("break", 8, "pad ring songsoft air pluck rise swell"),
        ("peak", 8, "kick bass pluck chord song high off clicks hat clap pad fall"),
        ("out", 4, "pluck2 last air"),
    ], 1.5),
    // 두 번 떨어진다. 가운데에서 끝난 척한다.
    (&[
        ("in", 8, "pluck ticks bell air padlate rise swell"),
        ("drop", 8, "kick bass pluck chord off clicks fall"),
        ("tune", 8, "hold bass pluck chord song off clicks hat clap"),
        ("still", 4, "last air"),
        ("lift", 4, "pluck ticks bell pad air rise swell"),
        ("peak", 16, "kick bass pluck chord song2 high off clicks hat clap pad fall"),
        ("out", 4, "pluck2 last air"),
    ], 1.5),
];

const SUNNY: Kinds = [
    &[("add9", 2.0), ("maj7", 1.5)],
    &[("m7", 2.0), ("m9", 1.0)],
    &[("m7", 1.0)],
    &[("maj7", 2.0), ("add9", 1.5)],
    &[("add9", 1.0), ("sus4", 1.0)],
    &[("m7", 2.0), ("m9", 1.0)],
    &[("maj7", 1.0)],
    &[("add9", 1.0)],
    &[("7", 1.0)],
];

pub fn electronica(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    // 저음이 주인공이라 근음이 너무 낮거나 높지 않은 조만 쓴다.
    let tonic = g.pick(&[(5, 2.0), (3, 1.5), (7, 1.5), (8, 1.0), (0, 1.0), (10, 1.0), (2, 1.0)]);
    let line = g.pick(&[([5usize, 3, 0, 4], 2.0), ([3, 0, 5, 4], 2.0), ([0, 5, 3, 3], 1.5), ([3, 4, 5, 0], 1.5), ([0, 2, 5, 3], 1.5), ([5, 5, 3, 0], 1.0)]);
    let turn = g.pick(&[(line[3], 2.0), (4, 1.0), (1, 1.0)]);
    let eight: Vec<usize> = (0..8).map(|b| if b == 7 { turn } else { line[b % 4] }).collect();
    let h = spelled(g, &eight, &SUNNY, tonic);
    let tune = hook::hook(&mut Dice::new(seed("melody"), 2 + 1000 * salt), &SMALL, &h);

    let r = &mut Dice::new(seed("rhythm"), 3);
    let gaps: &[u32] = r.pick(&[(&[6, 6, 6, 6, 6, 2][..], 2.0), (&[3, 3, 4, 3, 3], 1.2), (&[4, 6, 6], 1.5), (&[6, 4, 2, 4], 1.5)]);
    let order: &[usize] = r.pick(&[(&[0, 2, 1, 3, 2, 4][..], 2.0), (&[3, 1, 2, 0, 1], 1.5), (&[0, 3, 2, 3, 1, 2], 1.5), (&[4, 2, 3, 1, 2, 0], 1.0)]);
    // 킥 바로 뒤에서 부풀고 다음 킥 앞에서 비켜 주는 길고 둥근 저음.
    let walk: [&str; 2] = r.pick(&[
        (["N:6 N:2? -:2 N:4 N:2", "N:6 N:2? -:2 N:2 U:2 N:2"], 2.0),
        (["N:3 N:5 -:2 N:6", "N:3 N:5 -:2 N:3 U:3"], 1.5),
        (["-:2 N:6 -:2 N:4 N:2?", "-:2 N:6 -:2 N:2 U:2 N:2"], 1.5),
        (["N:10 N:4 -:2", "N:10 U:2 N:2 -:2"], 1.0),
    ]);
    let comp: [&str; 2] = r.pick(&[
        (["*:4 -:2 *:2? -:2 *:4? -:2", "-:2 *:4 -:4 *:4? -:2"], 2.0),
        (["*:6 *:6? -:4", "*:6 *:4? -:2 *:4?"], 1.5),
        (["-:2 *:4 -:2 *:4? -:4", "-:2 *:4 -:2 *:2? -:2 *:4"], 1.5),
    ]);
    let clicks = r.pick(&[("..o..x.o..o..x..", 2.0), (".o.x..o..x.o..x.", 1.5), ("..x..o..x..o.x.o", 1.5)]);
    let hats = r.pick(&[("o.o.o.o.o.o.o.o.", 1.5), ("..oo..oo..oo..oo", 1.5), ("o.xoo.xoo.xoo.xo", 1.0)]);
    let clap = r.pick(&[("....x.......x...", 3.0), ("............x...", 1.0)]);
    // 한 마디 안에서도 저음이 숨을 쉬는 무늬 셋: 약한 자리는 비우지 않고 여리게 잇는다. 네 박을 꼬박 치는 것도 남긴다.
    let floor = "X...X...X...X...";
    let (kick, walk) = Dice::new(seed("rhythm"), 8).pick(&[
        ((floor, walk), 2.5),
        (("X.....x...X.....", ["N:6 N:4? N:6?", "N:6 N:4? U:2? N:4?"]), 1.5),
        (("X.....x.X.......", ["N:6 N:2 N:8?", "N:6 N:2 N:4? U:2? N:2?"]), 1.5),
        (("X.......X.x.....", ["N:8 N:2 N:6?", "N:8 N:2 N:4? U:2?"]), 1.0),
    ]);
    let (gap, open) = (format!("{}....", &kick[..12]), "X...............");
    let ticks = ticking(&mut Dice::new(seed("rhythm"), 7), gaps);

    let s = &mut Dice::new(seed("sound"), 4);
    let plan = Dice::new(seed("form"), 5).pick(WARMS);
    let pluck = s.pick(&[
        ("gem cut=520 env=2.6 envd=0.12 d=0.3 r=0.22 res=0.12 plt=0.35 del=0.4 duck=0.3", 2.0),
        ("nylon cut=2600 plt=0.35 del=0.35 duck=0.25", 1.0),
        ("prism pos=0.12 rev=0 uni=2 det=5 spread=0.6 a=0.002 d=0.34 s=0 r=0.25 cut=1500 env=1.6 envd=0.1 hp=180 plt=0.35 del=0.4 duck=0.3", 1.5),
        ("lantern cut=1700 d=0.5 r=0.3 plt=0.35 del=0.35 duck=0.25", 1.0),
    ]);
    let song = s.pick(&[
        ("felt a=0.004 cut=2300 plt=0.35 del=0.2 front=1", 2.0),
        ("ember cut=1300 vib=8 plt=0.35 front=1", 1.2),
        ("tine cut=2300 plt=0.35 del=0.25 front=1", 1.5),
    ]);
    let insts = vec![
        inst("kick", "bang live=0.2 drive=0.15 cut=5200".to_string(), -13.6),
        inst("bass", s.pick(&[("round late=0 loose=2 duck=0.85 drive=0.45 sub=0.35 a=0.008", 2.0), ("cellar cut=210 env=1.2 res=0.08 sub=0.8 duck=0.85 gate=0.95 s=0.7", 1.5)]).to_string(), -14.8),
        inst("pluck", format!("{pluck} give=0.4"), -21.5),
        inst("chord", s.pick(&[("felt a=0.006 cut=1500 duck=0.5 give=0.5 plt=0.25", 2.0), ("tine cut=1700 duck=0.55 give=0.5 plt=0.25", 1.5), ("dusk cut=700 duck=0.6 give=0.5 plt=0.3", 1.5)]).to_string(), -21.0),
        inst("song", song.to_string(), -19.5),
        layer("song", "halo", "glass cut=2600 a=0.01 plt=0.5 duck=0.2", -30.0),
        inst("high", "vibes late=0 rev=0 cut=3400 plt=0.45 del=0.4 pan=-0.25".to_string(), -27.0),
        inst("bell", "vibes late=0 rev=0 cut=2400 plt=0.45 del=0.45 pan=0.3 give=0.4".to_string(), -27.0),
        inst("pad", "pad jp=0 rev=0 plt=0.5 a=0.5 r=1.2 cut=1100 duck=0.8 give=0.5 mud=-3".to_string(), -24.0),
        inst("clap", "snap cut=3400 plt=0.25 rev=0".to_string(), -21.5),
        inst("off", "metalo live=0.6 cut=3500".to_string(), -34.0),
        inst("hat", "metal live=1 loose=4 pan=0.25 cut=4500".to_string(), -37.0),
        inst("click", "rim live=0.9 late=0 loose=5 pan=-0.3 plt=0.2 tune=-3 cut=2600".to_string(), -31.0),
        inst("air", "breeze a=1.2 r=1.5".to_string(), -36.0),
        inst("fall", "boom rev=0 plt=0.4 cut=1400".to_string(), -25.0),
        inst("riser", "riser cut=2600".to_string(), -37.0),
        inst("swell", "swell cut=3000 plt=0.3".to_string(), -35.0),
    ];
    let title = title(s, WARM_A, WARM_B);
    let head = format!(
        "title {title}\ntempo {}\nswing {}\nloudness -14\nspace 1.6\nplate 2.6\npump 0.6\ndip 3\ndrums 0.25\nclip 1.5\ntape 0.15\nmono 120\nwide 0.6\n",
        s.between(114.0, 122.0) as u32,
        s.pick(&[(50, 2.0), (54, 1.0)])
    );
    let moves = format!(
        "lfo   pluck: cut {} {} tri 512\nlfo   pad: cut 700 {} sine 384\n",
        s.between(420.0, 600.0) as u32,
        s.between(1500.0, 2400.0) as u32,
        s.between(1500.0, 2100.0) as u32
    );
    let low = |n: usize| rooted(&h, &(0..n).map(|b| walk[b % 2]).collect::<Vec<_>>());
    let hands = |pattern: &[&str], n: usize| filled(&(0..n).map(|b| pattern[b % pattern.len()]).collect::<Vec<_>>().join(" | "), &h.slots, |s| &s.keys);
    let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
    // 꼭대기의 뒤쪽은 같은 가락을 한 옥타브 위에서 받친다.
    let above: Vec<Tone> = tune.iter().map(|t| Tone { pitch: t.pitch + 12, ..*t }).collect();
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        let half = |x: String| if n > 8 { format!("{x} | {x}") } else { x };
        let of = |f: &dyn Fn(usize) -> String| half(f(n.min(8)));
        sheet.open(name, n);
        let wide: Vec<Bar> = (0..n).map(|b| h.bars[b % 8].clone()).collect();
        sheet.put("chords", Harmony::text(&wide));
        for word in words.split_whitespace() {
            let (part, text) = match word {
                "kick" => ("kick", phrase(n, kick, kick, &gap)),
                "hold" => ("kick", phrase(n, kick, kick, open)),
                "bass" => ("bass", of(&low)),
                "pluck" => ("pluck", of(&|n| plucked(&h, n, gaps, order, 62, "?"))),
                "pluck2" => ("pluck", plucked(&h, n / 2, gaps, order, 62, "?") + &" | -".repeat(n - n / 2)),
                "chord" => ("chord", of(&|n| hands(&comp, n))),
                "ring" => ("chord", of(&|n| hands(&["*:16?"], n))),
                // 첫 화음으로 돌아가 오래 둔다.
                "last" => ("chord", only(n, 0, &filled("*:16", &h.slots, |s| &s.keys))),
                "song" => ("song", written(&tune, n as u32, "", false)),
                "songsoft" => ("song", written(&tune, n as u32, "?", false)),
                "song2" => ("song", written(&tune, 8, "", false) + " | " + &written(&tune, 8, "", false)),
                "high" => ("high", if n > 8 { vec!["-"; 8].join(" | ") + " | " } else { String::new() } + &written(&above, 8, "?", false)),
                "pad" => ("pad", of(&pads)),
                "padlate" => ("pad", vec!["-"; n / 2].join(" | ") + " | " + &pads(n).split(" | ").skip(n / 2).collect::<Vec<_>>().join(" | ")),
                "clap" => ("clap", times(clap, n)),
                "off" => ("off", times("..x...x...x...x.", n)),
                "hat" => ("hat", times(hats, n)),
                "clicks" => ("click", phrase(n, clicks, clicks, "..o..x.o..xo.xox")),
                "ticks" => ("click", times2(&ticks, n)),
                "bell" => ("bell", answers(&mut Dice::new(seed("rhythm"), 9 + 1000 * salt), &h, n, gaps)),
                "air" => ("air", hiss(&h, n)),
                "fall" => ("fall", only(n, 0, open)),
                "rise" => ("riser", only(n, n - 1, open)),
                "swell" => ("swell", only(n, n - 1, open)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
        }
    }
    Song { head, insts, moves, body: sheet.done(), aim: Some(color::WARM), tone: [0.0; 5] }
}

/// 안개 낀 화음으로 열고, 비껴 치는 킥이 끊어지지 않고 끝까지 간다.
const NIGHTS: &[(Plan, f32)] = &[
    (&[
        ("in", 4, "pad dust pluck"),
        ("walk", 8, "beatsoft hat pad pluck dust bass rise"),
        ("drop", 8, "beat snare hat shaker bass stab pad dust fall"),
        ("tune", 8, "beat snare ghost hat shaker bass stab song pad dust"),
        ("break", 4, "pad dust pluck rise swell"),
        ("peak", 16, "beat snare ghost hat shaker ride bass stab song2 pluck pad dust fall"),
        ("out", 4, "last dust bass1"),
    ], 2.0),
    (&[
        ("in", 8, "pad dust pluck hatlate rise swell"),
        ("drop", 8, "beat snare hat shaker bass stab dust fall"),
        ("tune", 8, "beat snare ghost hat shaker bass stab song pad dust"),
        ("dip", 8, "beatsoft hat bass pluck pad dust swell"),
        ("peak", 16, "beat snare ghost hat shaker ride bass stab song2 pluck pad dust fall"),
        ("out", 4, "last dust bass1"),
    ], 1.5),
];

pub fn twostep(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.pick(&[(9, 2.0), (5, 2.0), (7, 1.0), (4, 1.0), (2, 1.0), (0, 1.0), (10, 1.0)]);
    // 0=i 1=III 2=iv 3=v 4=VI 5=VII. 단조에서 나가지 않는다.
    let kinds: [(i32, &[(&str, f32)]); 6] = [(0, &[("m9", 2.0), ("m7", 2.0)]), (3, &[("maj7", 1.0)]), (5, &[("m9", 1.5), ("m7", 2.0)]), (7, &[("m7", 1.0)]), (8, &[("maj7", 2.0), ("maj9", 1.0)]), (10, &[("add9", 1.0), ("7", 0.6)])];
    let line = g.pick(&[([0usize, 0, 4, 4], 2.0), ([0, 0, 2, 3], 2.0), ([4, 3, 0, 0], 2.0), ([0, 4, 2, 3], 1.5), ([2, 2, 0, 0], 1.5), ([0, 5, 4, 3], 1.0)]);
    let four: Vec<Bar> = line.iter().map(|k| vec![(name(tonic + kinds[*k].0, g.pick(kinds[*k].1)), 16)]).collect();
    let bars: Vec<Bar> = [four.clone(), four].concat();
    let h = Harmony { slots: voice(&bars, [63, 60, 0], true, 31), tonic, minor: true, bars };
    let tune = hook::hook(&mut Dice::new(seed("melody"), 2 + 1000 * salt), &MURMUR, &h);

    let r = &mut Dice::new(seed("rhythm"), 3);
    // 첫 박과 둘째·넷째 박의 스네어는 언제나 제자리다. 그 사이의 킥만 비낀다.
    let beat: [&str; 2] = r.pick(&[
        (["X.........x.....", "X..x......x....."], 2.0),
        (["X..x......x.....", "X.....x...x....."], 2.0),
        (["X.........x..x..", "X..x......x....."], 1.5),
        (["X......x..x.....", "X.........x..x.."], 1.5),
    ]);
    let hats = r.pick(&[("..x.o.x...x.o.xo", 2.0), ("o.x..ox.o.x..ox.", 2.0), ("..xo..x...xo..xo", 1.5), ("x.xo.xx.x.xo.xx.", 1.0)]);
    let ghost = r.pick(&[(".......o.o......", 2.0), (".......o.......o", 1.5), ("......o..o.....o", 1.0)]);
    let shaker = r.pick(&[("o.oxo.oxo.oxo.ox", 1.5), ("..x...x...x...x.", 1.5)]);
    let walk: [&str; 2] = r.pick(&[
        (["N:3 -:3 N:2 -:2 N:4 -:2", "N:3 -:3 N:2 -:2 U:1 -:1 N:4"], 2.0),
        (["N:6 -:4 N:3 N:3?", "N:6 -:4 F:2 N:4"], 2.0),
        (["N:2 -:1 N:3 -:4 N:4 -:2", "N:2 -:1 N:3 -:4 N:2 F:2 U:2"], 1.5),
        (["-:3 N:5 -:2 N:6", "-:3 N:5 -:2 N:3 F:3"], 1.0),
    ]);
    let comp: [&str; 2] = r.pick(&[
        (["-:3 *:2 -:4 *:1? -:6", "-:6 *:3 -:7"], 2.0),
        (["-:2 *:3 -:11", "-:2 *:3 -:4 *:2? -:5"], 1.5),
        (["-:6 *:2 -:3 *:2? -:3", "-:3 *:2 -:11"], 1.5),
    ]);
    let gaps: &[u32] = r.pick(&[(&[6, 10, 7, 9][..], 1.5), (&[11, 5, 9, 7], 1.5), (&[7, 9], 1.0)]);
    let order: &[usize] = r.pick(&[(&[2, 0, 3, 1][..], 1.0), (&[1, 3, 0, 2], 1.0), (&[3, 2, 0, 1], 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let plan = Dice::new(seed("form"), 5).pick(NIGHTS);
    let insts = vec![
        inst("kick", "knock live=0.4 cut=6000".to_string(), -15.0),
        inst("snare", s.pick(&[("snap live=0.9 plt=0.16 rev=0 cut=7500", 2.0), ("clap live=0.9 plt=0.16 rev=0 cut=8000", 1.0), ("rim live=0.9 late=0 plt=0.2", 1.0)]).to_string(), -20.0),
        inst("ghost", "rim live=0.9 late=0 pan=0.2 plt=0.1".to_string(), -31.0),
        inst("bass", s.pick(&[("sub duck=0.5 sub=0.2 drive=0.35 a=0.006 r=0.07", 2.0), ("round late=0 duck=0.5 drive=0.55 sub=0.4", 1.5)]).to_string(), -15.0),
        inst("stab", s.pick(&[("dusk cut=520 env=1.8 duck=0.35 plt=0.35 del=0.45", 2.0), ("tine cut=2200 duck=0.35 plt=0.3 del=0.35", 1.5), ("stab cut=600 plt=0.35 del=0.5", 1.0)]).to_string() + " give=0.5", -22.0),
        inst("song", s.pick(&[("felt a=0.004 cut=2600 plt=0.4 del=0.3 front=1", 1.5), ("lantern cut=2400 plt=0.4 del=0.35 front=1", 1.5), ("breath cut=1900 plt=0.4 del=0.3 front=1", 1.0)]).to_string(), -20.5),
        inst("pluck", "gem cut=480 env=2.4 d=0.24 r=0.2 res=0.15 plt=0.45 del=0.55 delf=0.55 pan=0.2 give=0.5".to_string(), -25.0),
        inst("pad", "drone cut=620 pha=0.25 duck=0.35 plt=0.5 mud=-4 give=0.5".to_string(), -23.0),
        inst("hat", "metal live=1 loose=4 pan=0.2 cut=11000".to_string(), -27.5),
        inst("shaker", "shaker live=1 loose=7 pan=-0.35".to_string(), -31.0),
        inst("ride", "ride cut=8000".to_string(), -33.0),
        inst("dust", "fog a=1 hp=900 cut=2600 duck=0.2".to_string(), -38.0),
        inst("fall", "boom rev=0 plt=0.45 cut=1200".to_string(), -26.0),
        inst("riser", "riser cut=6000".to_string(), -33.0),
        inst("swell", "swell cut=6000 plt=0.35".to_string(), -29.0),
    ];
    let title = title(s, NIGHT_A, NIGHT_B);
    let head = format!(
        "title {title}\ntempo {}\nswing {}\nloudness -11.5\nspace 1.6\nplate 2.8\npump 0.4\ndip 3\ndrums 0.35\nclip 1.5\ntape 0.25\nmono 120\nwide 0.6\n",
        s.between(97.0, 106.0) as u32,
        s.between(57.0, 63.0) as u32
    );
    let moves = format!("lfo   pad: cut 380 {} sine 320\nlfo   stab: cut 420 {} tri 512\n", s.between(900.0, 1400.0) as u32, s.between(1100.0, 1900.0) as u32);
    let low = |n: usize| {
        repeat(&(0..n).map(|b| {
            let n = h.slot(b as u32 * 16).bass;
            walk[b % 2].replace('F', &pitch_name(n + 7)).replace('U', &pitch_name(n + 12)).replace('N', &pitch_name(n))
        }).collect::<Vec<_>>())
    };
    let hands = |pattern: &[&str], n: usize| filled(&(0..n).map(|b| pattern[b % pattern.len()]).collect::<Vec<_>>().join(" | "), &h.slots, |s| &s.keys);
    let open = "X...............";
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        let of = |f: &dyn Fn(usize) -> String| if n > 8 { format!("{} | {}", f(8), f(8)) } else { f(n) };
        let kicks = |last: &str| repeat(&(0..n).map(|b| if b + 1 == n { last } else { beat[b % 2] }.to_string()).collect::<Vec<_>>());
        sheet.open(name, n);
        let wide: Vec<Bar> = (0..n).map(|b| h.bars[b % 8].clone()).collect();
        sheet.put("chords", Harmony::text(&wide));
        for word in words.split_whitespace() {
            let (part, text) = match word {
                "beat" => ("kick", kicks(beat[1])),
                "beatsoft" => ("kick", kicks(open)),
                "snare" => ("snare", phrase(n, "....x.......x...", "....x.......x..o", "....x.......x.ox")),
                "ghost" => ("ghost", times(ghost, n)),
                "hat" => ("hat", times(hats, n)),
                "hatlate" => ("hat", later(n, n / 2, hats)),
                "shaker" => ("shaker", times(shaker, n)),
                "ride" => ("ride", later(n, n / 2, "x...x...x...x...")),
                "bass" => ("bass", of(&low)),
                "bass1" => ("bass", only(n, 0, &format!("{}:12 -:4", pitch_name(h.slot(0).bass)))),
                "stab" => ("stab", of(&|n| hands(&comp, n))),
                "last" => ("stab", only(n, 0, &filled("*:16", &h.slots, |s| &s.keys))),
                "song" => ("song", written(&tune, n as u32, "", false)),
                "song2" => ("song", written(&tune, 8, "", false) + " | " + &written(&tune, 8, "", false)),
                "pluck" => ("pluck", of(&|n| plucked(&h, n, gaps, order, 64, "?"))),
                "pad" => ("pad", of(&|n| filled(&times("*:16", n), &h.slots, |s| &s.pad))),
                "dust" => ("dust", hiss(&h, n)),
                "fall" => ("fall", only(n, 0, open)),
                "rise" => ("riser", only(n, n - 1, open)),
                "swell" => ("swell", only(n, n - 1, open)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
        }
    }
    Song { head, insts, moves, body: sheet.done(), aim: Some(color::NIGHT), tone: [0.0; 5] }
}
