//! 칩튠: 펄스 셋(가락, 대선율, 아르페지오), 삼각파, 잡음. 리버브도 눌림도 없다. 화음은 빠른 아르페지오로만 낸다.

use super::idol::{below, cut, dash, grown, moved, patched, piece, rests, section, turn, up};
use super::more::{POP, layer, spelled, times};
use super::*;

const PLAY_A: &[&str] = &["The Last", "Hidden", "Second", "Jumping", "Square", "Crystal", "Sky", "Secret"];
const PLAY_B: &[&str] = &["Stage", "Coin", "Castle", "Boss", "Shortcut", "Quest", "Cave", "Spaceship"];

/// 단조의 여덟 마디. 0=i 1=III 2=iv 3=VI 4=VII 5=V
fn stormy(line: &[usize; 8], tonic: i32) -> Harmony {
    let kinds = [(0, "m"), (3, ""), (5, "m"), (8, ""), (10, ""), (7, "")];
    let bars: Vec<Bar> = line.iter().map(|k| vec![(name(tonic + kinds[*k].0, kinds[*k].1), 16)]).collect();
    Harmony { slots: voice(&bars, [67, 62, 62], false, 29), tonic, minor: true, bars }
}

/// 세 칸 뒤에 여리게 따라오는 메아리. 가락이 치는 칸과 화음 밖은 비운다.
fn echoed(m: &[Tone], h: &Harmony) -> Vec<Tone> {
    let mut out: Vec<Tone> = Vec::new();
    for t in m {
        let at = t.at + 3;
        let next = m.iter().map(|o| o.at + 3).find(|a| *a > at).unwrap_or(128);
        let len = t.len.min(next - at).min(3).min(16 - at % 16);
        if at < 128 && (0..len).all(|c| h.rough(at + c, t.pitch) == 0) {
            out.push(Tone { at, len, pitch: t.pitch });
        }
    }
    out
}

/// 화음을 16분으로 오르내리는 묘기. 한 마디짜리 꼴을 화음마다 되풀이하고 끝은 음계로 치닫는다.
pub(super) fn stunt(d: &mut Dice, h: &Harmony, low: i32, to: i32) -> Vec<Tone> {
    let shapes: [&[usize]; 4] = [&[0, 1, 2, 3, 4, 3, 2, 1, 2, 3, 4, 5, 4, 3, 2, 1], &[4, 2, 3, 1, 2, 0, 1, 2, 4, 2, 3, 1, 5, 3, 4, 2], &[0, 2, 1, 3, 2, 4, 3, 5, 4, 5, 3, 4, 2, 3, 1, 2], &[5, 4, 3, 5, 4, 3, 5, 4, 3, 2, 1, 3, 2, 1, 2, 3]];
    let (a, b) = (d.below(4), d.below(4));
    let mut out = Vec::new();
    for bar in 0..8u32 {
        let steps: Vec<i32> = (low..low + 30).filter(|p| h.at(bar * 16).has(*p)).take(6).collect();
        if bar % 4 == 3 {
            // 넷째 마디는 길게 외치고 쉰다. 길게 끄는 음은 둘째 펄스와 반음으로 닿지 않는 것만.
            let clear: Vec<i32> = steps.iter().copied().filter(|p| h.rough(bar * 16, *p) == 0).collect();
            let held = if clear.is_empty() { &steps } else { &clear };
            out.push(Tone { at: bar * 16, len: 6, pitch: held[4 % held.len()] });
            if bar == 7 {
                out.extend(dash(h, bar * 16 + 8, 8, to, true));
            } else {
                out.push(Tone { at: bar * 16 + 6, len: 4, pitch: held[2 % held.len()] });
            }
            continue;
        }
        let shape = shapes[if bar % 2 == 0 { a } else { b }];
        out.extend(shape.iter().enumerate().map(|(k, s)| Tone { at: bar * 16 + k as u32, len: 1, pitch: steps[s % steps.len()] }));
    }
    out
}

pub fn chiptune(seed: &dyn Fn(&str) -> u32, salt: u32) -> Song {
    let g = &mut Dice::new(seed("harmony"), 1);
    let tonic = g.below(12) as i32;
    // 셋에 하나는 단조로 달리는 보스전이다.
    let boss = turn(seed("harmony"), &[false, false, true]);
    // 용감한 쪽(♭VI–♭VII–I를 섞음)과 뛰노는 쪽.
    let loops: &[([usize; 8], f32)] = &[
        ([0, 4, 5, 3, 0, 4, 3, 4], 2.0),
        ([0, 5, 3, 4, 0, 5, 1, 4], 2.0),
        ([5, 3, 0, 4, 5, 3, 6, 7], 2.0),
        ([0, 7, 3, 0, 0, 7, 6, 7], 1.5),
        ([3, 4, 2, 5, 3, 4, 6, 7], 1.5),
    ];
    let (a, b) = if boss {
        (stormy(&g.pick(&[([0usize, 3, 4, 0, 0, 3, 4, 5], 2.0), ([0, 0, 3, 4, 0, 0, 2, 5], 1.5), ([0, 4, 3, 5, 0, 4, 3, 4], 2.0)]), tonic), stormy(&g.pick(&[([3usize, 4, 1, 0, 2, 4, 5, 5], 1.0), ([2, 4, 1, 3, 2, 0, 5, 5], 1.0)]), tonic))
    } else {
        let (one, two) = (g.pick(loops), g.pick(&[([3usize, 4, 2, 5, 1, 4, 0, 0], 1.0), ([5, 5, 3, 3, 1, 1, 4, 4], 1.0), ([6, 7, 0, 0, 6, 7, 4, 4], 1.0)]));
        let build = |line: &[usize; 8]| spelled(&mut Dice::new(seed("harmony"), 8), line, &POP, tonic);
        (build(&one), build(&two))
    };
    let top = moved(&a, 2);

    let d = &mut Dice::new(seed("melody"), 2 + 1000 * salt);
    let tune = hook::hook(d, &hook::RUN, &a);
    let calm = hook::hook(d, &hook::CALM, &b);
    let twist = grown(d, &tune, &a, 91);
    let show = stunt(d, &a, 69, tune[0].pitch.max(80));

    let r = &mut Dice::new(seed("rhythm"), 3);
    let walk = r.pick(&[("0:2 12:2 0:2 12:2 0:2 12:2 7:2 12:2", 2.0), ("0:3 0:1 12:2 0:2 7:3 7:1 12:2 7:2", 1.5), ("0:2 0:2 7:2 0:2 12:2 0:2 7:2 0:2", 1.5), ("0:2 0:1 0:1 12:2 0:1 0:1 0:2 7:2 12:2 7:2", if boss { 4.0 } else { 1.0 })]);
    let low = |h: &Harmony, walk: &str| {
        let bars: Vec<String> = (0..8u32)
            .map(|b| {
                let n = h.slot(b * 16).bass + 12;
                walk.split(' ')
                    .map(|w| {
                        let (p, l) = w.split_once(':').unwrap();
                        p.parse::<i32>().map_or(w.to_string(), |p| {
                            // 5음이 그 화음에 없으면 근음으로.
                            let p = if p == 7 && !h.at(b * 16).has(n + 7) { 0 } else { p };
                            format!("{}:{l}", pitch_name(n + p))
                        })
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        repeat(&bars)
    };
    let kick = r.pick(&[("X.....x.X.......", 1.5), ("X...x...X...x...", if boss { 2.0 } else { 1.0 }), ("X..x..x.X..x....", 1.0)]);
    let snare = "....X.......X...";
    let hat = r.pick(&[("x.x.x.x.x.x.x.xx", 1.0), ("xoxoxoxoxoxoxoxo", 1.0), ("x.oox.oox.oox.oo", 1.0)]);

    let s = &mut Dice::new(seed("sound"), 4);
    let duty = s.pick(&[(0.25, 2.0), (0.5, 1.0), (0.125, 1.0)]);
    let insts = vec![
        inst("one", format!("pone duty={duty}"), -15.0),
        inst("two", format!("ptwo duty={} pan=-0.3", if duty == 0.5 { 0.25 } else { 0.5 }), -20.0),
        inst("arp", "ptwo duty=0.25 d=0.3 s=0.4 gate=1 cut=6500 pan=0.3".to_string(), -23.0),
        layer("arp", "wide", "ptwo duty=0.125 d=0.3 s=0.4 gate=1 cut=6500 pan=-0.65 late=14", -23.5),
        // 칩 뒤에서 화음을 짚는 따뜻한 전기피아노. 가락이 울리면 비켜 준다.
        inst("keys", "tine rev=0 plt=0.15 del=0 duck=0.3 give=0.8 mud=-2".to_string(), -20.0),
        inst("bass", "ptri".to_string(), -16.0),
        // 한 옥타브 아래의 계단진 삼각파와 어두운 펄스. 작은 스피커에서도 큰 스피커에서도 바닥이 있다.
        layer("bass", "floor", "ptri oct=-1 cut=300 duck=0.7", -18.0),
        layer("bass", "body", "ptwo duty=0.5 cut=900 s=0.4 hp=90", -23.0),
        inst("kick", "chipk".to_string(), -19.5),
        layer("kick", "drop", "knock live=0 crush=0.25", -18.5),
        inst("snare", "chips pan=0.1".to_string(), -20.5),
        layer("snare", "slam", "fat live=0 crush=0.3 cut=7000", -22.0),
        inst("hat", "chiph pan=0.25".to_string(), -29.0),
    ];
    let title = title(s, PLAY_A, PLAY_B);
    let head = format!("title {title}\ntempo {}\nloudness -13\npump 0.35\ndip 1.5\n", s.between(if boss { 150.0 } else { 138.0 }, if boss { 172.0 } else { 162.0 }) as u32);
    let fills = ["....X...x..x..x.", "....X..xX..xXxXx", "....X...X.X.XXXX"];
    let fill = r.pick(&[(fills[0], 1.0), (fills[1], 1.0), (fills[2], 1.0)]);
    let drums = |n: usize, half: bool| {
        let (k, c, h) = if half { ("X.........x.....", "........X.......", "x...o...x...o...") } else { (kick, snare, hat) };
        vec![
            ("kick", patched(&times(k, n), &[(n / 2 - 1, if half { "X.........x...x." } else { "X..x..x.X..x..x." }), (n - 1, "X.....x.X..x..x.")])),
            ("snare", patched(&times(c, n), &[(n / 2 - 1, if half { "........X.....x." } else { "....X.......X.x." }), (n - 1, fill)])),
            ("hat", times(h, n)),
        ]
    };
    let all = Harmony::text(&a.bars);
    let play = |n: &str, h: &Harmony, lines: Vec<(&'static str, String)>, half: bool| {
        let mut l = vec![("chords", Harmony::text(&h.bars))];
        l.extend(lines);
        l.extend(drums(8, half));
        section(n, 8, &l)
    };
    // 구간마다 다르게 끊는 아르페지오. 같은 물결이 끝까지 가면 뒤가 앞과 닮는다.
    let (skip, tick) = r.pick(&[(("*:3 -:1 *:2 -:2 *:3 -:1 *:4"), ("-:2 *:2 -:2 *:2 -:2 *:2 -:2 *:2")), (("*:2 -:1 *:3 -:2 *:2 -:1 *:3 -:2"), ("*:1 -:1 *:1 -:1 *:2 -:2 *:1 -:1 *:1 -:1 *:2 -:2"))].map(|x| (x, 1.0)));
    let head_of = piece(&tune, 0, 2);
    let rush = |h: &Harmony, to: i32| written(&dash(h, 48 + 8, 8, to, true), 4, "", false);
    // 여는 세 가지: 아르페지오가 차오르기, 둘이 함께 외치는 팡파르, 베이스와 드럼의 달리기.
    let mut body = section("in", 4, &[("chords", cut(&all, 0, 4)), ("arp", times("*:16", 4)), ("two", written(&head_of, 4, "?", false)), ("one", rush(&a, tune[0].pitch)), ("bass", format!("- | - | {}", cut(&low(&a, walk), 2, 2))), ("hat", times(hat, 4)), ("kick", "- | - | X...X...X...X... | X...X...X.X.X.X.".to_string()), ("snare", format!("- | - | - | {fill}"))]);
    let fan: Vec<Tone> = head_of.iter().copied().chain(piece(&tune, 4, 1).into_iter().map(|t| Tone { at: t.at + 32, ..t })).filter(|t| (0..t.len).all(|c| a.rough(t.at + c, t.pitch) < 9)).collect();
    body += &section("fan", 4, &[("chords", cut(&all, 0, 4)), ("one", format!("{} | {}", cut(&written(&fan, 4, "", false), 0, 3), cut(&rush(&a, tune[0].pitch), 3, 1))), ("two", written(&below(&fan, &a), 4, "", false)), ("arp", format!("{} | -", times("*:4 -:4 *:4 -:4", 3))), ("bass", format!("{} | -", cut(&low(&a, "0:4 -:4 0:4 -:4"), 0, 3))), ("kick", "X.......X....... | % | % | X...............".to_string()), ("snare", format!("- | - | ............x.x. | {fill}"))]);
    body += &section("low", 4, &[("chords", cut(&all, 0, 4)), ("bass", cut(&low(&a, walk), 0, 4)), ("arp", "- | - | *:16 | *:16".to_string()), ("one", rush(&a, tune[0].pitch)), ("kick", times(kick, 4)), ("snare", format!("- | - | {snare} | {fill}")), ("hat", times(hat, 4))]);
    let bass = low(&a, walk);
    let comp = r.pick(&[("*:3! -:3 *:4 -:2 *:2? -:2", 1.0), ("-:2 *:2! -:2 *:4 -:2 *:3 -:1", 1.0), ("*:2! -:1 *:3 -:4 *:4 -:2", 1.0)]);
    let warm = |h: &Harmony| filled(&times(comp, 8), &h.slots, |s| &s.keys);
    let held = |h: &Harmony| filled(&times("*:8 *:8?", 8), &h.slots, |s| &s.keys);
    body += &play("a", &a, vec![("one", written(&tune, 8, "", false)), ("keys", warm(&a)), ("arp", format!("{} | {}", rests(4), times(skip, 4))), ("bass", bass.clone())], false);
    // 돌아온 가락: 꼬리를 꺾고 메아리가 따라온다.
    body += &play("again", &a, vec![("one", written(&twist, 8, "", false)), ("two", written(&echoed(&twist, &a), 8, "?", false)), ("keys", warm(&a)), ("arp", times(skip, 8)), ("bass", bass.clone())], false);
    body += &play("b", &b, vec![("one", written(&calm, 8, "", true)), ("keys", held(&b)), ("two", written(&below(&calm, &b), 8, "", false)), ("arp", format!("{} | {}", rests(4), times("*:16", 4))), ("bass", low(&b, "0:6 0:2 7:4 12:4"))], true);
    body += &play("show", &a, vec![("one", written(&show, 8, "", false)), ("keys", warm(&a)), ("two", filled(&times("*:4 -:2 *:4 -:2 *:4", 8), &a.slots, |s| &s.keys).split(" | ").map(top_only).collect::<Vec<_>>().join(" | ")), ("arp", format!("{} | {}", rests(4), times(tick, 4))), ("bass", bass)], false);
    // 마지막은 온음 위에서, 다섯 목소리가 모두.
    let last = up(&twist, 2);
    body += &play("c", &top, vec![("one", written(&last, 8, "", false)), ("two", written(&below(&last, &top), 8, "", false)), ("keys", warm(&top)), ("arp", times("*:16", 8)), ("bass", low(&top, walk))], false);
    // 맨 끝은 처음의 가락이 돌아오고, 둘째 펄스가 그 아래를 16분으로 달린다.
    let under = stunt(&mut Dice::new(seed("melody"), 21), &top, 62, 79);
    let race = "X...X...X...X.x.";
    body += &section("fly", 8, &[
        ("chords", Harmony::text(&top.bars)),
        ("one", written(&up(&tune, 2), 8, "", false)),
        ("two", written(&under, 8, "?", false)),
        ("keys", warm(&top)),
        ("arp", times(tick, 8)),
        ("bass", low(&top, "0:2 0:1 0:1 12:2 0:1 0:1 0:2 7:2 12:2 7:2")),
        ("kick", patched(&times(race, 8), &[(3, "X...X...X.X.X.X."), (7, "X...X...X..X..x.")])),
        ("snare", patched(&times("....X..o....X..o", 8), &[(3, "....X..o....X.xx"), (7, fill)])),
        ("hat", times("xoxoxoxoxoxoxoxo", 8)),
    ]);
    // 맺음: 첫 두 마디를 한 번 더 말하고, 함께 짚고, 길게 놓는다.
    let home = pitch_name(60 + (tonic + 2).rem_euclid(12) + 12);
    let under = pitch_name(60 + (tonic + 2).rem_euclid(12) + if boss { 3 } else { 4 });
    let floor = pitch_name(48 + (tonic + 2).rem_euclid(12));
    let kind = if boss { "m" } else { "" };
    body += &section("end", 4, &[
        ("chords", format!("{} | {1} | {1}", Harmony::text(&top.bars[..2]), name(tonic + 2, kind))),
        ("one", format!("{} | {home}:3! -:3 {home}:2 -:4 {home}:4 | {home}:12! -:4", cut(&written(&up(&head_of, 2), 4, "", false), 0, 2))),
        ("two", format!("{} | {under}:3! -:3 {under}:2 -:4 {under}:4 | {under}:12! -:4", cut(&written(&below(&up(&head_of, 2), &top), 4, "", false), 0, 2))),
        ("arp", "*:16 | *:16 | *:3 -:3 *:2 -:4 *:4 | *:12 -:4".to_string()),
        ("bass", format!("{} | {floor}:3 -:3 {floor}:2 -:4 {floor}:4 | {floor}:12 -:4", cut(&low(&top, walk), 0, 2))),
        ("kick", format!("{kick} | {kick} | X.....x.....X... | X...............")),
        ("snare", format!("{snare} | {snare} | X.....x.....X.xx | X...............")),
        ("hat", format!("{hat} | {hat} | - | -")),
    ]);
    body += turn(seed("form"), &["\nplay low a again show b c fly end\n", "\nplay in a again b show c fly end\n", "\nplay fan a b again show c fly end\n", "\nplay fan a show b again c fly end\n"]);
    // 가락의 파형은 여덟 마디마다, 또는 두 박마다 바뀐다.
    let color = s.pick(&[("0.5 0.25 square 8", 1.0), ("0.25 0.5 square 256", 1.5), ("0.125 0.25 square 256", 1.0)]);
    Song { head, insts, moves: format!("arp   arp: up 1/6 1\nlfo   one: duty {color}\n"), body, aim: None, tone: [0.0; 5] }
}

/// 짚은 화음에서 맨 위 음만 남긴다. 펄스 하나는 한 번에 한 음이다.
fn top_only(bar: &str) -> String {
    let mut out = String::new();
    let mut rest = bar;
    while let Some((before, after)) = rest.split_once('[') {
        let (hand, tail) = after.split_once(']').unwrap();
        out += before;
        out += hand.split(' ').next_back().unwrap();
        rest = tail;
    }
    out + rest
}
