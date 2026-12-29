//! 네 박 음악: 애시드 테크노와 트랜스. 드롭을 기다리는 곡이 아니라 층이 쌓이고 필터가 움직이는 곡.

use super::color;
use super::more::{layer, times};
use super::*;

const HARD_A: &[&str] = &["Underground", "Fluorescent", "Steel", "Acid", "4 A.M.", "Compressed", "Infinite", "Wet"];
const HARD_B: &[&str] = &["Warehouse", "Circuit", "Gear", "Solution", "Vibration", "Tunnel", "Power Plant", "Switch"];
const SKY_A: &[&str] = &["Stratosphere", "First", "Eternal", "Horizon", "Shining", "Rising", "Transparent", "Northern"];
const SKY_B: &[&str] = &["Sunrise", "Flight", "Route", "Signal", "Summer Night", "Wave", "Orbit", "Promise"];

/// 303의 한 마디. 음이름은 셋 안쪽, 미끄러짐은 넷에 하나 반쯤, 악센트는 없거나 두셋.
struct Line {
    on: [bool; 16],
    pitch: [i32; 16],
    slide: [bool; 16],
    hard: [bool; 16],
}

fn acid(d: &mut Dice, root: i32, set: &[i32], busy: f32) -> Line {
    let mut l = Line { on: [false; 16], pitch: [root; 16], slide: [false; 16], hard: [false; 16] };
    let two = [d.pick(&[(set[0], 1.0), (set[1 % set.len()], 1.0)]), set[d.below(set.len())]];
    for i in 0..16 {
        l.on[i] = i == 0 || d.yes(if i % 2 == 0 { busy + 0.12 } else { busy - 0.12 });
        l.pitch[i] = root + d.pick(&[(0, 6.0), (12, 1.8), (two[0], 1.6), (two[1], 1.0), (-12, 0.4)]);
    }
    l.pitch[0] = root;
    for i in 0..15 {
        l.slide[i] = l.on[i] && l.on[i + 1] && l.pitch[i] != l.pitch[i + 1] && d.yes(0.62);
    }
    for _ in 0..d.pick(&[(0usize, 1.0), (2, 2.0), (3, 2.0), (4, 0.7)]) {
        let i = d.pick(&[(3usize, 2.0), (6, 2.0), (10, 2.0), (11, 1.0), (14, 1.5), (7, 1.0), (0, 0.7)]);
        l.hard[i] = l.on[i];
    }
    l
}

fn typed(l: &Line, up: i32) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut rest = 0;
    for i in 0..16 {
        if !l.on[i] {
            rest += 1;
            continue;
        }
        if rest > 0 {
            out.push(format!("-:{rest}"));
            rest = 0;
        }
        out.push(format!("{}:1{}{}", pitch_name(l.pitch[i] + up), if l.slide[i] { "~" } else { "" }, if l.hard[i] { "!" } else { "" }));
    }
    if rest > 0 {
        out.push(format!("-:{rest}"));
    }
    out.join(" ")
}

/// 끝 네 칸만 바꾼 되풀이.
fn turned(d: &mut Dice, l: &Line, root: i32, set: &[i32]) -> Line {
    let mut n = Line { on: l.on, pitch: l.pitch, slide: l.slide, hard: l.hard };
    for i in 12..16 {
        n.on[i] = true;
        n.pitch[i] = root + d.pick(&[(12, 2.0), (set[0], 1.0), (set[set.len() - 1], 1.0), (0, 1.0)]);
        n.slide[i] = false;
    }
    for i in 11..15 {
        n.slide[i] = n.on[i] && n.pitch[i] != n.pitch[i + 1] && d.yes(0.6);
    }
    n
}

/// 구간을 낱말로 적는다. 곡의 뼈대가 표가 되어 씨앗마다 다른 표를 고를 수 있다.
pub(super) type Plan = &'static [(&'static str, usize, &'static str)];

/// 한 구간의 줄을 모은다. 빈 줄은 적지 않는다.
pub(super) struct Sheet {
    pub body: String,
    play: String,
}

impl Sheet {
    pub fn new() -> Sheet {
        Sheet { body: String::new(), play: String::new() }
    }

    pub fn open(&mut self, name: &str, bars: usize) {
        self.body += &format!("\n[{name} {bars}]\n");
        self.play += &format!(" {name}");
    }

    pub fn put(&mut self, part: &str, line: String) {
        self.body += &format!("{part}: {line}\n");
    }

    pub fn done(self) -> String {
        format!("{}\nplay{}\n", self.body, self.play)
    }
}

/// `n`마디 가운데 `k`째 마디에만 친다.
pub(super) fn only(n: usize, k: usize, bar: &str) -> String {
    (0..n).map(|b| if b == k { bar } else { "-" }).collect::<Vec<_>>().join(" | ")
}

/// 넷째 마디마다 `turn`, 구간의 마지막 마디는 `last`.
pub(super) fn phrase(n: usize, bar: &str, turn: &str, last: &str) -> String {
    repeat(&(0..n).map(|b| if b + 1 == n { last } else if b % 4 == 3 { turn } else { bar }.to_string()).collect::<Vec<_>>())
}

/// 뒤쪽 `n - from`마디에만 친다.
pub(super) fn later(n: usize, from: usize, bar: &str) -> String {
    repeat(&(0..n).map(|b| if b < from { "-" } else { bar }.to_string()).collect::<Vec<_>>())
}

/// 16칸과 길이가 다른 무늬를 이어 돌린다. 몇 마디 만에야 다시 만난다.
fn odd(cells: &str, n: usize) -> String {
    let c: Vec<char> = cells.chars().collect();
    repeat(&(0..n).map(|b| (0..16).map(|k| c[(b * 16 + k) % c.len()]).collect::<String>()).collect::<Vec<_>>())
}

/// 애시드: 303이 처음부터 끝까지 말한다.
const ACID: &[(Plan, f32)] = &[
    (&[
        ("in", 4, "kick hat low fog acid4"),
        ("one", 8, "hold hat off low acid cliplate fall swell"),
        ("two", 8, "hold under hat off low top clap acidw stab ridelate rise"),
        ("gap", 8, "fog drone acid stab low3x cliplate hatlate fall rise swell"),
        ("peak", 8, "kick under hat off ride low top bell clap acidw high stab fall crash"),
        ("out", 4, "end hat3 low3 acid4 fog"),
    ], 2.0),
    // 303만으로 문을 열고, 짧게 두 번 비운다.
    (&[
        ("call", 4, "acid4 fog hatlate2 rise"),
        ("one", 8, "hold under hat off low acid clap fall"),
        ("dip", 4, "fog drone stab low3 acid4 rise swell"),
        ("two", 8, "hold under hat off low top clap acidw bell crash fall"),
        ("gap", 4, "fog drone high4 clap rise swell"),
        ("peak", 8, "kick under hat off ride low top bell clap acidw high stab fall crash"),
        ("out", 4, "end hat3 low3 fog drone"),
    ], 2.0),
    // 303이 늦게 온다. 처음은 드럼과 저음뿐이다.
    (&[
        ("in", 8, "kick under hatlate low top fog fall"),
        ("one", 8, "hold under hat off low top clap high stab swell"),
        ("two", 8, "hold under hat off ride low clap acid crash fall rise"),
        ("gap", 8, "fog drone acidw clap hatlate rise swell fall"),
        ("peak", 8, "kick under hat off ride low top bell clap acidw stab crash fall"),
        ("out", 4, "end hat3 off3 acid4 fog"),
    ], 1.5),
];

/// 창고: 킥의 울림과 화음 찌르기. 303은 뒤에서 한 번만 나온다.
const DEPOT: &[(Plan, f32)] = &[
    (&[
        ("in", 4, "kick hat low stab fog"),
        ("one", 8, "hold under hat off low stab cliplate drone fall"),
        ("two", 8, "hold under hat off ride low top clap stab bell drone rise"),
        ("gap", 8, "fog drone stab high low3x rise swell fall"),
        ("peak", 8, "kick under hat off ride low top bell clap stab acid drone fall crash"),
        ("out", 4, "end hat3 low3 stab fog"),
    ], 2.0),
    (&[
        ("mist", 4, "fog drone stab rise swell"),
        ("one", 8, "kick under hat low stab fog cliplate fall crash"),
        ("two", 8, "hold under hat off low top clap stab bell"),
        ("dip", 4, "fog drone stab low3 bell rise swell"),
        ("peak", 8, "hold under hat off ride low top clap stab acidw crash fall"),
        ("fly", 8, "kick under hat off ride low top bell clap stab acidw high drone crash"),
        ("out", 4, "end hat3 stab fog"),
    ], 2.0),
];

pub fn techno(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let root = 33 + g.below(8) as i32;
    let set: &[i32] = g.pick(&[(&[3, 7][..], 2.0), (&[10, 3], 2.0), (&[1, 7], 1.5), (&[7, 10], 1.0), (&[1, 3], 0.8)]);

    // 갈래: 303이 주인공인 애시드, 또는 킥의 울림과 화음 찌르기가 주인공인 창고 테크노.
    let r = &mut Dice::new(seed("rhythm"), 3);
    let form = &mut Dice::new(seed("form"), 5);
    let depot = form.yes(0.35);
    let plan = form.pick(if depot { DEPOT } else { ACID });
    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let one = acid(d, root, set, if depot { 0.42 } else { d_busy(seed("rhythm")) });
    let turn = turned(d, &one, root, set);
    let (alt, last) = (turned(d, &turn, root, set), turned(d, &one, root, set));
    let eight = [&one, &one, &one, &turn, &one, &one, &one, &turn].map(|l| typed(l, 0));
    let wide = [typed(&one, 0), typed(&turn, 0), typed(&one, 0), typed(&alt, 0), typed(&one, 12), typed(&turn, 0), typed(&one, 12), typed(&last, 0)];
    let two = typed(&acid(d, root + 12, set, 0.4), 0);

    let kick = "X...X...X...X...";
    let hats = r.pick(&[("xoXoxoXoxoXoxoXo", 2.0), ("xoXxxoXoxoXxxoXo", 2.0), ("ooXoooXoooXoooXx", 1.5), ("..Xo..Xo..Xo..Xo", 1.0), ("xxXoxxXoxxXoxxXx", 1.0)]);
    let drum = r.pick(&[("..x..x....x..x..", 2.0), ("...x..x....x..x.", 2.0), ("x..x..x...x..x..", 1.5), (".....x....x..x.o", 1.0)]);
    let high_drum = r.pick(&[("......x.......x.", 1.0), (".x.......x......", 1.0), ("..........x..x..", 1.0)]);
    let fill = r.pick(&[("........x..x.x..", 1.0), ("....x..x..x.x.x.", 1.0), ("..........x.xxx.", 1.0), ("x..x..x..x..x.x.", 1.0), ("............xxx.", 1.0)]);
    let bell = r.pick(&[("x..x..x.....", 1.0), ("x....x..x....", 1.0), ("..x...x.x.", 1.0)]);
    let clap = r.pick(&[("....x.......x...", 2.5), ("....x..o....x...", 1.0), ("............x...", 0.8)]);
    // 킥 사이를 굴러가는 낮은 줄. 킥 칸은 비운다.
    let under = r.pick(&[("-:1 N:1? N:1 N:1", 2.5), ("-:2 N:1 N:1?", 1.5), ("-:2 N:2", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let voice = if s.yes(0.7) { "silver" } else { "box" };
    let perc = s.pick(&[("conga", 2.0), ("tom live=0.6", 1.0), ("rim live=0.6 late=0", 1.0)]);
    let bpm = s.between(127.0, 138.0) as u32;
    let insts = vec![
        inst("kick", format!("bang drive=0.25 rum={}", if depot { "0.12" } else { "0.05" }), -13.0),
        inst("under", format!("plum gate=0.8 cut={} env=1.4 duck=1", s.between(170.0, 300.0) as u32), if depot { -17.0 } else { -17.5 }),
        inst("acid", format!("{voice} front=1 drive=0.7 plt=0.08 del=0.28 env={:.1} envd={:.2}", s.between(1.8, 2.8), s.between(0.14, 0.3)), if depot { -18.0 } else { -14.8 }),
        layer("acid", "edge", "super oct=1 det=22 cut=2600 env=1.2 hp=500 a=0.002 d=0.16 s=0.1 r=0.05 plt=0.25 del=0.4 duck=0.5", if depot { -30.0 } else { -27.0 }),
        inst("high", format!("{} del=0.5 plt=0.25", if voice == "silver" { "box" } else { "silver" }), -21.0),
        inst("stab", format!("stab uni=6 det=18 spread=1 drive=0.45 mud=-3 plt=0.28 cut={}", s.between(500.0, 900.0) as u32), if depot { -18.5 } else { -22.5 }),
        inst("drone", "drone mud=-5 give=0.6".to_string(), if depot { -24.0 } else { -27.5 }),
        inst("fog", "fog".to_string(), -27.0),
        inst("clap", "clap live=0.6 rev=0 plt=0.22".to_string(), -20.5),
        inst("hat", "metal live=0.9 plt=0.05".to_string(), -25.0),
        inst("ohat", "metalo".to_string(), -23.0),
        inst("ride", "ride".to_string(), -26.0),
        inst("low", format!("{perc} plt=0.12 tune={}", s.pick(&[(-4, 1.0), (-2, 1.0), (0, 1.0)])), -24.5),
        inst("top", format!("{perc} pan=0.35 plt=0.15 tune={}", s.pick(&[(3, 1.0), (5, 1.0), (7, 1.0)])), -26.5),
        inst("bell", format!("{} pan=-0.4 del=0.4 plt=0.15", s.pick(&[("cow", 1.0), ("rim live=0.7 late=0 tune=5", 1.5), ("conga tune=9", 1.0)])), -29.0),
        inst("crash", "crash plt=0.3".to_string(), -25.0),
        inst("fall", "boom".to_string(), -24.0),
        inst("riser", "riser".to_string(), -28.0),
        inst("swell", "swell".to_string(), -27.0),
    ];
    let title = title(s, HARD_A, HARD_B);
    let head = format!("title {title}\ntempo {bpm}\nloudness -9\nspace 0.9\nplate 1.7\npump 0.6\ndip 2.8\ndrums 0.45\nclip 2.5\nmulti 0.2\nmono 130\nwide 0.6\nswing {}\n", s.pick(&[(50, 1.0), (54, 1.5), (57, 1.0)]));
    // 필터는 곡 전체에 걸쳐 한 번 열렸다 닫힌다.
    let moves = format!(
        "lfo   acid: cut {} {} tri 768\nlfo   acid: res 0.68 0.88 sine 256\nlfo   high: cut 500 2600 sine 192\nlfo   stab: cut 480 2800 tri {}\nlfo   stab: del 0.2 0.7 sine 256\nlfo   fog: cut 350 2400 tri 320\nlfo   drone: cut 260 1300 tri 384\nlfo   under: cut 160 420 sine 256\n",
        s.between(190.0, 280.0) as u32, s.between(1700.0, 2800.0) as u32, s.pick(&[(640, 1.0), (384, 1.0), (256, 1.0)])
    );

    // 찌르기는 근음과 5도와 단7도. 둘째 마디는 살짝 다르게 받는다.
    let chord = format!("[{} {} {}]", pitch_name(root + 24), pitch_name(root + 31), pitch_name(root + 34));
    let hit = s.pick(&[
        (["-:3 C:1! -:2 C:1? -:9", "-:3 C:1! -:2 C:1? -:4 C:1 -:4"], 1.0),
        (["-:2 C:1 -:7 C:1! -:5", "-:2 C:1 -:4 C:1? -:2 C:1! -:5"], 1.0),
        (["-:6 C:1! -:4 C:1? -:4", "-:3 C:1? -:2 C:1! -:9"], 1.0),
        (["C:1! -:2 C:1 -:2 C:1? -:9", "-:10 C:1 -:2 C:1! -:2"], 1.0),
    ]);
    let stab = |n: usize| repeat(&(0..n).map(|b| if depot || b % 2 == 1 { hit[b % 2].replace('C', &chord) } else { "-".to_string() }).collect::<Vec<_>>());
    let low = pitch_name(root);
    let hum = format!("[{} {}]:16", pitch_name(root + 24), pitch_name(root + 31));
    let held = |note: &str, n: usize| repeat(&vec![note.to_string(); n]);
    let open = "X...............";
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        let line = |bars: &[String]| repeat(&(0..n).map(|b| bars[b % bars.len()].clone()).collect::<Vec<_>>());
        let cut = |x: &str| phrase(n, x, x, "-");
        sheet.open(name, n);
        for word in words.split_whitespace() {
            let (part, text) = match word {
                "kick" => ("kick", times(kick, n)),
                "hold" => ("kick", phrase(n, kick, kick, "X...X...X.......")),
                "end" => ("kick", phrase(n, kick, kick, open)),
                "under" => ("under", held(&vec![under; 4].join(" ").replace('N', &low), n)),
                "hat" => ("hat", times(hats, n)),
                "hat3" => ("hat", cut(hats)),
                "hatlate" => ("hat", later(n, n / 2, hats)),
                "hatlate2" => ("hat", later(n, 2, hats)),
                "off" => ("ohat", times("..x...x...x...x.", n)),
                "off3" => ("ohat", cut("..x...x...x...x.")),
                "low" => ("low", phrase(n, drum, drum, fill)),
                "low3" => ("low", cut(drum)),
                "low3x" => ("low", phrase(n, "-", drum, fill)),
                "top" => ("top", phrase(n, high_drum, fill, high_drum)),
                "bell" => ("bell", odd(bell, n)),
                "clap" => ("clap", times(clap, n)),
                "cliplate" => ("clap", later(n, n / 2, clap)),
                "ride" => ("ride", times("x.x.x.x.x.x.x.x.", n)),
                "ridelate" => ("ride", later(n, n / 2, "..x...x...x...x.")),
                "acid" | "acid4" => ("acid", line(&eight)),
                "acidw" => ("acid", line(&wide)),
                "high" | "high4" => ("high", line(&["-".to_string(), two.clone()])),
                "stab" => ("stab", stab(n)),
                "fog" => ("fog", held(&format!("{}:16~", pitch_name(root + 24)), n - 1) + &format!(" | {}:16", pitch_name(root + 24))),
                "drone" => ("drone", held(&hum, n)),
                "crash" => ("crash", only(n, 0, open)),
                "fall" => ("fall", only(n, 0, open)),
                "rise" => ("riser", only(n, n - 1, open)),
                "swell" => ("swell", only(n, n - 1, open)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
        }
        if *name == "out" {
            sheet.put("fall", only(n, n - 1, open));
        }
    }
    Song { head, insts, moves, body: sheet.done(), aim: Some(color::TECHNO), tone: [0.0; 5] }
}

/// 가장 흔한 303 리듬은 열여섯 칸을 다 치는 것이다.
fn d_busy(seed: u32) -> f32 {
    Dice::new(seed, 6).pick(&[(1.2, 2.0), (0.78, 2.0), (0.6, 1.5)])
}

/// 자연단음계의 네 화음을 두 마디씩.
pub(super) fn sky(d: &mut Dice) -> Harmony {
    let tonic = d.pick(&[(4, 2.0), (5, 2.0), (6, 2.0), (7, 2.0), (9, 2.0), (2, 1.0), (11, 1.0)]);
    // 0=i 1=III 2=iv 3=v 4=VI 5=VII
    let root = [0, 3, 5, 7, 8, 10];
    let kinds = ["m", "", "m", "m", "", ""];
    let rich = ["madd9", "add9", "m7", "m7", "maj7", "add9"];
    let line = d.pick(&[([0usize, 4, 1, 5], 4.0), ([4, 5, 0, 0], 2.0), ([0, 5, 4, 5], 2.0), ([0, 1, 5, 2], 1.5), ([0, 2, 4, 5], 1.5), ([4, 1, 5, 0], 1.0)]);
    let bars: Vec<Bar> = line
        .iter()
        .flat_map(|k| {
            let base = name(tonic + root[*k], kinds[*k]);
            let more = name(tonic + root[*k], rich[*k]);
            let more = if parse_chord(&more).is_ok() && d.yes(0.6) { more } else { base.clone() };
            [vec![(base, 16)], vec![(more, 16)]]
        })
        .collect();
    Harmony { slots: voice(&bars, [67, 62, 64], false, 30), tonic, minor: true, bars }
}

pub fn trance(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let h = sky(&mut Dice::new(seed("harmony"), 1));
    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let tune = motif::tune(d, &motif::ANTHEM, &h);

    // 드롭: 같은 가락을 한 마디짜리 16분 무늬로 쪼갠다.
    let r = &mut Dice::new(seed("rhythm"), 3);
    let chop = r.pick(&[("x.xx.xx.x.xx.xx.", 2.0), ("x..x..x.x..x..x.", 1.5), ("xxx.xx.xxx.xx.x.", 1.5), ("x.xxx.xxx.xx.xx.", 1.0), ("xx.xx.xx.xx.x.x.", 1.0)]);
    let dip = r.pick(&[(3u32, 1.0), (4, 1.0), (0, 1.0)]);
    let cells: Vec<char> = chop.chars().collect();
    let more: Vec<char> = r.pick(&[("xx.xxx.xxx.xxx.x", 1.0), ("x.xxx.xxxx.xx.xx", 1.0)]).chars().collect();
    let split = |cells: &[char]| {
        let mut riff = Vec::new();
        for at in 0..128u32 {
            if cells[(at % 16) as usize] != 'x' {
                continue;
            }
            let top = tune.iter().rev().find(|t| t.at <= at).or(tune.first()).unwrap().pitch;
            let s = h.slot(at);
            // 마디가 바뀌어 화음과 부딪치면 가장 가까운 화음 음으로 옮긴다.
            let fit = |p: i32| (0..7).flat_map(|k| [p - k, p + k]).find(|p| h.rough(at, *p) == 0).unwrap_or(p);
            // 화음 밖의 긴장음은 가락의 얼굴이니 둔다.
            let top = if h.rough(at, top) > 1 { fit(top) } else { top };
            let low = dip > 0 && at % 8 == dip + 2;
            let pitch = if low { (1..14).map(|k| top - k).find(|p| s.chord.has(*p) && top - p >= 3).unwrap_or(top) } else { top };
            let len = if cells[((at + 1) % 16) as usize] == 'x' || at % 16 == 15 { 1 } else { 2 };
            riff.push(Tone { at, len, pitch });
        }
        riff
    };
    let (riff, flight) = (split(&cells), split(&more));
    let bass = r.pick(&[("-:1 N:1 N:1 N:1?", 3.0), ("-:1 N:1? N:1 U:1?", 1.5), ("-:2 N:2", 1.0)]);
    // 뜯는 아르페지오: 화음을 셋씩 돌아 16칸과 어긋난다.
    let wheel: &[usize] = r.pick(&[(&[0usize, 1, 2, 3, 2, 1][..], 1.0), (&[0, 2, 1, 3], 1.0), (&[3, 1, 2, 0, 1, 2], 1.0), (&[0, 1, 3], 1.0)]);
    let gems = |from: usize, to: usize| {
        let bars: Vec<String> = (from..to)
            .map(|b| {
                let s = h.slot(b as u32 * 16);
                let mut keys = s.keys.clone();
                keys.push(s.keys[0] + 12);
                keys.push(s.keys[1 % s.keys.len()] + 12);
                (0..16).map(|k| format!("{}:1{}", pitch_name(keys[wheel[k % wheel.len()].min(keys.len() - 1)]), if k % 4 == 0 { "" } else { "?" })).collect::<Vec<_>>().join(" ")
            })
            .collect();
        repeat(&bars)
    };
    let gem = |n: usize| gems(0, n);

    let s = &mut Dice::new(seed("sound"), 4);
    let form = &mut Dice::new(seed("form"), 5);
    // 갈래: 크게 벅차오르는 업리프팅, 또는 층이 쌓이는 느긋한 프로그레시브.
    let slow = form.yes(0.3);
    let plan = form.pick(if slow { DRIFT } else { SOAR });
    let soft = s.pick(&[("flute rev=0 plt=0.5 dly=0.2 late=0 loose=0", 1.0), ("glow plt=0.5 cut=2200 vib=12", 1.0), ("grand loose=0 plt=0.45 del=0.3 cut=5200", 2.0)]);
    let insts = vec![
        inst("kick", "bang drive=0.1".to_string(), -13.4),
        inst("lead", format!("aurora front=1 cut={} det={} drive=0.25 plt=0.34 del=0.26 duck=0.35 glide=0.03 vib=12 vibd=0.4{}", s.between(4600.0, 6200.0) as u32, s.between(15.0, 20.0) as u32, if slow { " cut=3600 a=0.001 d=0.3 s=0.35" } else { "" }), -16.2),
        layer("lead", "octave", "super oct=1 det=24 hp=1000 cut=12000 plt=0.4", -25.5),
        layer("lead", "body", "lead uni=4 det=9 spread=0.5 oct=-1 a=0.002 d=0.4 s=0.8 r=0.08 vib=0 rev=0 dly=0 cut=3000 hp=170 drive=0.35 duck=0.6 plt=0.15 mud=-2", -20.0),
        inst("song", format!("{soft} front=1"), -16.8),
        layer("song", "breath", "strings rev=0 plt=0.6 a=0.05 cut=3400 duck=0.3", -23.5),
        inst("gem", "dusk uni=4 det=12 spread=1 a=0.001 d=0.2 s=0.06 r=0.14 cut=900 env=2.7 envd=0.13 res=0.2 plt=0.24 del=0.42 duck=0.4".to_string(), -21.0),
        inst("pad", "aurora a=0.3 r=0.8 cut=2300 env=0.5 envd=1.4 cho=0.5 plt=0.55 del=0 duck=0.8 give=0.6 mud=-3".to_string(), -21.0),
        inst("twin", "aurora uni=5 det=12 a=0.01 r=0.15 glide=0.04 vib=14 vibd=0.35 cut=3200 duck=0.4 plt=0.4 del=0.25 front=1".to_string(), -23.0),
        inst("choir", "choir give=0.5 mud=-2".to_string(), -24.5),
        inst("wall", "aurora det=17 cut=3800 plt=0.3 del=0 duck=0.9 give=0.7 mud=-3".to_string(), -19.5),
        inst("gate", "super cut=900 plt=0.35 duck=0".to_string(), -20.5),
        inst("bass", "roll drive=0.3 duck=1".to_string(), -16.0),
        inst("clap", "clap live=0.5 rev=0 plt=0.25".to_string(), -20.0),
        inst("hat", "metal pan=0.2".to_string(), -26.0),
        inst("ohat", "metalo".to_string(), -22.5),
        inst("shaker", "shaker live=0.8 pan=-0.35".to_string(), -28.0),
        inst("ride", "ride pan=-0.25".to_string(), -26.5),
        inst("crash", "crash plt=0.35".to_string(), -23.0),
        inst("fall", "boom".to_string(), -22.0),
        inst("riser", "riser".to_string(), -24.0),
        inst("swell", "swell".to_string(), -25.0),
        inst("tom", "tom live=0.7 plt=0.2".to_string(), -22.0),
    ];
    let title = title(s, SKY_A, SKY_B);
    let bpm = if slow { s.between(128.0, 134.0) } else { s.between(136.0, 142.0) } as u32;
    let head = format!("title {title}\ntempo {bpm}\nloudness -8\nspace 2.4\nplate 2.6\npump 0.6\ndip 3.2\ndrums 0.35\nclip 2\nmulti 0.45\nmono 130\nwide 0.6\n");
    let moves = format!("lfo   gem: cut 420 2600 tri 320\nlfo   gate: cut 500 9000 up 128\ngator gate: x.xx.xx.x.xx.x.x x.xx.xx.x.xx.x.x {chop}\n");
    let bass = if slow { "-:2 N:2" } else { bass };
    let low = |n: usize| repeat(&(0..n).map(|b| {
        let n = h.slot(b as u32 * 16).bass;
        vec![bass; 4].join(" ").replace('N', &pitch_name(n)).replace('U', &pitch_name(n + 12))
    }).collect::<Vec<_>>());
    let kick = "X...X...X...X...";
    let off = "..x...x...x...x.";
    let clap = "....x.......x...";
    let hats = r.pick(&[("xoXoxoXoxoXoxoXo", 2.0), ("xoXxxoXoxoXxxoXo", 1.0), ("ooXoooXoooXoooXo", 1.0)]);
    let roll = r.pick(&[("........x..x..x.", 2.0), ("........x.x.xx..", 1.0), ("....x..x..x..x..", 1.0), ("............x.x.", 1.0)]);
    let open = "X...............";
    let pads = |n: usize| filled(&times("*:16", n), &h.slots, |s| &s.pad);
    // 쪼갠 가락 위로 노래가 돌아올 때, 반음으로 부딪치기 전에 노래를 끊는다.
    let over = |riff: &[Tone]| {
        let rise = if tune.iter().all(|t| t.pitch <= 79) { 12 } else { 0 };
        let mut up: Vec<Tone> = tune.iter().map(|t| Tone { pitch: t.pitch + rise, ..*t }).collect();
        for t in up.iter_mut() {
            let hit = riff.iter().filter(|r| r.at + r.len > t.at && r.at < t.at + t.len && matches!((r.pitch - t.pitch).rem_euclid(12), 1 | 11)).map(|r| r.at.max(t.at)).min();
            if let Some(at) = hit {
                t.len = at - t.at;
            }
        }
        up.retain(|t| t.len > 0);
        up
    };
    // 마지막 드롭의 노래: 긴 음의 끝을 화음을 타고 올려 넘긴다.
    let bold: Vec<Tone> = over(&flight).iter().flat_map(|t| {
        let s = h.slot(t.at);
        let up = |p: i32| (p + 3..=p + 9).find(|q| s.chord.has(*q));
        match (t.len >= 6 && t.at % 64 >= 16, up(t.pitch)) {
            (true, Some(a)) if a <= 91 => vec![Tone { len: t.len - 4, ..*t }, Tone { at: t.at + t.len - 4, len: 2, pitch: a }, Tone { at: t.at + t.len - 2, len: 2, pitch: up(a).filter(|b| *b <= 91).unwrap_or(t.pitch) }],
            _ => vec![*t],
        }
    }).filter(|t| h.rough(t.at, t.pitch) <= 1).collect();
    // 그 아래를 나란히 따라가는 둘째 목소리. 화음 안의 음만 짚는다.
    let twin: Vec<Tone> = bold.iter().map(|t| {
        let s = h.slot(t.at);
        let p = (3..=9).map(|d| t.pitch - d).find(|p| s.chord.has(*p) && (0..t.len).all(|c| h.rough(t.at + c, *p) == 0)).unwrap_or(t.pitch - 12);
        Tone { pitch: p, ..*t }
    }).collect();
    let mut sheet = Sheet::new();
    for (name, bars, words) in plan.iter() {
        let n = *bars;
        let m = n as u32;
        sheet.open(name, n);
        sheet.put("chords", Harmony::text(&h.bars[..n]));
        for word in words.split_whitespace() {
            let (part, text) = match word {
                "kick" => ("kick", times(kick, n)),
                "kicklate" => ("kick", later(n, n / 2, kick)),
                "kick5" => ("kick", (0..n).map(|b| if b < 4 { kick } else if b == 4 { open } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "clap4" => ("clap", (0..n).map(|b| if b < 4 { clap } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "hat4" => ("hat", (0..n).map(|b| if b < 4 { hats } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "hatlate" => ("hat", later(n, n / 2, hats)),
                "gemlow" => ("gem", written(&(0..64u32).step_by(2).map(|at| { let k = &h.slot(at).keys; Tone { at, len: 2, pitch: k[wheel[(at / 2) as usize % wheel.len()] % k.len()] } }).collect::<Vec<_>>(), 4, "", false) + " | " + &gems(4, n)),
                "toms" => ("tom", (0..n).map(|b| if b % 4 == 3 { roll } else { "-" }).collect::<Vec<_>>().join(" | ")),
                "hold" => ("kick", phrase(n, kick, kick, "X...X...X.......")),
                "climb" => ("kick", format!("{open} | - | {open} | - | {kick} | % | X.X.X.X.X.X.X.X. | -")),
                "end" => ("kick", phrase(n, kick, kick, open)),
                "bass" => ("bass", low(n)),
                "bass3" => ("bass", low(n - 1) + " | -"),
                "basslate" => ("bass", vec!["-"; n / 2].join(" | ") + " | " + &low(n).split(" | ").skip(n / 2).collect::<Vec<_>>().join(" | ")),
                "gem" => ("gem", gem(n)),
                "tease" => ("gem", written(&riff, m, "", false)),
                "gem7" => ("gem", gem(n - 1) + " | -"),
                "clap" => ("clap", times(clap, n)),
                "clapup" => ("clap", format!("- | - | - | - | {clap} | % | ..x...x...x...x. | -")),
                "hat" => ("hat", times(hats, n)),
                "hat3" => ("hat", phrase(n, hats, hats, "-")),
                "hatup" => ("hat", format!("- | - | - | - | {} | -", times("x.x.x.x.x.x.x.x.", 3))),
                "off" => ("ohat", times(off, n)),
                "offlate" => ("ohat", later(n, n / 2, off)),
                "shaker" => ("shaker", times("oxooxooxoxooxoox", n)),
                "ride" => ("ride", times("x.x.x.x.x.x.x.x.", n)),
                "lead" => ("lead", written(&riff, m, "", false)),
                // 첫 드롭은 쉼에서 들은 가락을 리드가 그대로 길게 부른다. 쪼갠 무늬는 다음 여덟 마디에 온다.
                "chant" => ("lead", written(&tune, m, "v", true)),
                "flight" => ("lead", written(&flight, m, "", false)),
                "song" => ("song", written(&tune, m, "v", true)),
                "songmid" => ("song", format!("- | - | - | - | {} | -", written(&tune, 8, "v", true).split(" | ").skip(4).take(3).collect::<Vec<_>>().join(" | "))),
                "songup" => {
                    sheet.put("twin", written(&twin, m, "", true));
                    ("song", written(&bold, m, "", true))
                }
                "songover" => ("song", written(&over(&riff), m, "", true)),
                "pad" => ("pad", pads(n)),
                "choir" => ("choir", pads(n)),
                "wall" => ("wall", filled(&times("*:16", n), &h.slots, |s| &s.wall)),
                "gate" => ("gate", format!("{} | [{}]:12 -:4", filled(&times("*:16", n - 1), &h.slots, |s| &s.wall), h.slot((m - 1) * 16).wall.iter().map(|p| pitch_name(*p)).collect::<Vec<_>>().join(" "))),
                "crash" => ("crash", only(n, 0, open)),
                "fall" => ("fall", only(n, 0, open)),
                "rise" => ("riser", if n >= 8 { format!("- | - | - | {open} | - | - | {open} | -") } else { only(n, n - 1, open) }),
                "lift" => ("riser", only(n, n - 1, open)),
                "swell" => ("swell", only(n, n - 1, open)),
                "tom" => ("tom", only(n, n - 1, roll)),
                w => panic!("모르는 낱말 {w}"),
            };
            sheet.put(part, text);
        }
    }
    Song { head, insts, moves, body: sheet.done(), aim: Some(color::TRANCE), tone: [0.0; 5] }
}

/// 벅차오르는 트랜스의 뼈대들. 여덟 마디에 걸쳐 층을 쌓으며 열고, 드롭은 늘 빌드업 뒤에 온다. 끝은 네 마디 더 달리고 비운다.
const SOAR: &[(Plan, f32)] = &[
    (&[
        ("in", 8, "gemlow pad kicklate basslate shaker offlate fall swell"),
        ("groove", 8, "hold bass gem clap hat off shaker crash tom lift"),
        ("breakdown", 8, "song pad choir gem7 crash fall lift swell"),
        ("build", 8, "gate gem7 songmid climb clapup hatup rise tom"),
        ("drop", 8, "hold bass gem chant wall clap hat off shaker crash fall lift swell tom"),
        ("fly", 8, "kick bass flight wall songup gem clap hat off shaker ride crash fall toms"),
        ("out", 8, "kick5 bass3 clap4 gem pad hat4 crash"),
    ], 2.0),
    // 드롭의 가락을 뜯는 소리로 귀띔하고, 그루브를 두 배로 달린다.
    (&[
        ("dawn", 8, "kick basslate tease shaker hatlate offlate swell"),
        ("groove", 8, "hold bass gem clap hat off shaker crash fall tom lift"),
        ("breakdown", 8, "song pad choir gem7 crash fall lift swell"),
        ("build", 8, "gate gem7 songmid climb clapup hatup rise tom"),
        ("drop", 8, "hold bass gem chant wall clap hat off shaker crash fall lift tom"),
        ("fly", 8, "kick bass flight wall songup gem clap hat off shaker ride crash fall toms"),
        ("out", 8, "kick5 bass3 clap4 gem pad hat4 crash"),
    ], 2.0),
    // 쪼갠 가락을 뜯는 소리로 먼저 들려준다. 드롭 사이에 한 번 더 숨을 참는다.
    (&[
        ("in", 8, "tease pad kicklate basslate shaker hatlate fall swell"),
        ("groove", 8, "hold bass tease clap hat off shaker crash fall lift"),
        ("breakdown", 8, "song pad choir gem7 crash fall lift swell"),
        ("rush", 4, "gate gem7 lift tom"),
        ("drop", 8, "kick bass gem chant wall clap hat off shaker crash fall"),
        ("hush", 4, "song pad choir gem fall lift swell tom"),
        ("fly", 8, "kick bass flight wall songup gem clap hat off shaker ride crash fall toms"),
        ("out", 8, "kick5 bass3 clap4 tease pad hat4 crash"),
    ], 1.5),
];
/// 층이 하나씩 쌓이는 프로그레시브의 뼈대들.
const DRIFT: &[(Plan, f32)] = &[
    (&[
        ("in", 8, "gemlow kick shaker hatlate offlate swell"),
        ("one", 8, "hold bass gem clap hat off shaker crash lift"),
        ("breakdown", 8, "song pad choir gem7 crash fall lift swell"),
        ("build", 8, "gate gem7 songmid climb clapup hatup rise tom"),
        ("two", 8, "hold bass gem chant wall clap hat off shaker crash fall lift tom"),
        ("three", 8, "kick bass flight wall songup gem clap hat off shaker ride crash fall toms"),
        ("out", 8, "kick5 bass3 clap4 gem pad hat4 crash"),
    ], 1.0),
    (&[
        ("mist", 8, "gemlow pad choir kicklate shaker lift swell"),
        ("one", 8, "hold basslate tease clap hat offlate shaker crash fall lift"),
        ("breakdown", 8, "song pad choir gem7 crash fall lift tom"),
        ("two", 8, "hold bass gem chant clap hat off shaker crash fall lift swell"),
        ("three", 8, "kick bass flight wall songup gem clap hat off shaker ride crash fall toms"),
        ("out", 8, "kick5 bass3 clap4 tease pad hat4 crash"),
    ], 1.0),
];
