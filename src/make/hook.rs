//! 노래하는 가락. 두 마디를 말하고, 끝만 바꿔 다시 말하고, 자리를 옮겨 세 번째로 말한 뒤 맺는다.
//! 리듬은 장르마다 적어 둔 한 마디들에서 고르고, 음은 처음 말한 모양을 되풀이하며 그때의 화음에 맞춘다.
//! 많이 만들어 거른 뒤 상위 열에 하나 안에서 아무거나 고른다. 맨 위만 고르면 곡이 다 닮는다.

use super::*;

/// x 치기, - 끌기, . 쉬기.
pub(super) struct Voice {
    /// 말을 꺼내는 마디.
    pub say: &'static [(&'static str, f32)],
    /// 받아서 숨 쉬는 마디.
    pub breathe: &'static [(&'static str, f32)],
    /// 맺는 마디.
    pub close: &'static [(&'static str, f32)],
    pub low: i32,
    pub high: i32,
    /// 한 번뿐인 도약의 크기(음계 걸음).
    pub jump: &'static [(i32, f32)],
    /// 같은 음을 되풀이하는 정도. 말하듯 부를수록 크다.
    pub stay: f32,
    /// 세 번째 말에서 새 이야기를 꺼내는가.
    pub fresh: f32,
}

fn read(bar: &str, from: u32) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (i, c) in bar.chars().enumerate() {
        match c {
            'x' => out.push((from + i as u32, 1)),
            '-' => out.last_mut().unwrap().1 += 1,
            _ => {}
        }
    }
    out
}

/// 가락의 몸짓. 씨앗마다 하나를 골라 그 가락의 얼굴로 삼는다.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// 걷다가 한 번 뛴다.
    Walk,
    /// 같은 음을 두드리다 뛰어오른다.
    Knock,
    /// 오르고 내린다.
    Arch,
    /// 첫머리에서 뛰어오르고 걸어 내려온다.
    Fall,
}

const WAYS: &[(Way, f32)] = &[(Way::Walk, 3.0), (Way::Knock, 0.5), (Way::Arch, 1.2), (Way::Fall, 0.7)];

/// 첫 음에서 잰 음계 걸음들. 한 번 뛰며, 뛴 다음은 되돌아온다.
fn shape(d: &mut Dice, n: usize, jump: i32, stay: f32, way: Way) -> Vec<i32> {
    if way == Way::Walk || n < 3 {
        return walk(d, n, jump, stay);
    }
    let mut out = vec![0];
    let turn = match way {
        Way::Knock => 2 + d.below(2),
        Way::Arch => (n / 2).max(2),
        _ => 1,
    }
    .min(n - 1);
    for i in 1..n {
        let small = d.pick(&[(1, 5.0), (0, 0.5 * stay), (2, 1.2)]);
        let step = match way {
            Way::Knock if i < turn => 0,
            Way::Arch if i < turn => d.pick(&[(1, 3.0), (2, 2.0)]),
            Way::Arch if i == turn => jump.min(3),
            // 첫머리에서 크게 뛰면 꼭대기에 쓸 높이가 남지 않는다.
            _ if i == turn => jump.min(3),
            _ => -small,
        };
        out.push(out[i - 1] + step);
    }
    out
}

fn walk(d: &mut Dice, n: usize, jump: i32, stay: f32) -> Vec<i32> {
    let mut out = vec![0];
    let leap = 1 + d.below((n - 1).max(1));
    let up = d.yes(0.75);
    let mut way = if d.yes(0.5) { 1 } else { -1 };
    let mut back = 0;
    for i in 1..n {
        let step = if i == leap {
            way = if up { -1 } else { 1 };
            back = 2;
            if up { jump } else { -jump }
        } else if back > 0 {
            back -= 1;
            way * d.pick(&[(1, 4.0), (0, 0.8), (2, 0.8)])
        } else {
            if d.yes(0.3) {
                way = -way;
            }
            way * d.pick(&[(1, 5.0), (0, stay), (2, 1.6)])
        };
        out.push(out[i - 1] + step);
    }
    out
}

/// 곡 하나가 끝까지 지키는 것. 후보마다 흔들리면 고른 뒤에 다 비슷해진다.
struct Plan {
    way: Way,
    /// 둘째 말이 첫말을 뒤집어 받는가(아니면 새 꼬리로 받는다).
    mirror: bool,
    /// 꼭대기가 올 자리(여덟 마디를 1로).
    peak: f32,
}

fn plan(d: &mut Dice) -> Plan {
    let way = d.pick(WAYS);
    Plan { way, mirror: d.yes(0.4), peak: d.pick(&[(0.56, 1.5), (0.62, 1.5), (0.7, 1.0)]) }
}

fn attempt(d: &mut Dice, v: &Voice, h: &Harmony, plan: &Plan) -> Vec<Tone> {
    let scale = h.scale();
    let pitch = |deg: i32| 60 + h.tonic + scale[deg.rem_euclid(7) as usize] + 12 * deg.div_euclid(7);
    let mut home = 0;
    while pitch(home) < v.low + 2 {
        home += 1;
    }
    while pitch(home) > v.low + 8 {
        home -= 1;
    }
    let home = home + d.below(3) as i32;
    let (say, breathe, close) = (d.pick(v.say), d.pick(v.breathe), d.pick(v.close));
    let second = if d.yes(0.5) { breathe } else { d.pick(v.breathe) };
    let head = read(say, 0);
    let line = |tail: &str| {
        let mut r = head.clone();
        r.extend(read(tail, 16));
        r
    };
    let mut units = [line(breathe), line(second), line(breathe), line(close)];
    let fresh = v.fresh > 0.0 && d.yes(v.fresh);
    if fresh {
        let mut r = read(d.pick(v.say), 0);
        r.extend(read(d.pick(v.breathe), 16));
        units[2] = r;
    }
    let long = units.iter().map(|u| u.len()).max().unwrap();
    let jumps = [d.pick(v.jump), d.pick(v.jump)];
    let figure = shape(d, long, jumps[0], v.stay, plan.way);
    let other = shape(d, long, jumps[1], v.stay, Way::Walk);
    let n = head.len();
    // 첫 마디의 몸짓이 꼬리까지 한쪽으로 흘러가지 않게, 꼬리는 머리의 끝에서 새로 걷는다.
    let tail: Vec<i32> = (0..long).map(|k| if k < n { figure[k] } else { figure[n - 1] + other[k] - other[n - 1] }).collect();
    // 세 번째 말할 때 높이 올라간다. 네 번째는 거기서 내려온다.
    let lift = d.pick(&[(1, 1.0), (2, 2.0), (3, 1.5)]);
    let start = [0, d.pick(&[(0, 3.0), (-1, 1.5), (1, 1.5)]), lift, d.pick(&[(0, 3.0), (1, 1.5), (-1, 1.0)])];
    let mut out: Vec<Tone> = Vec::new();
    for (u, beats) in units.iter().enumerate() {
        let mut was = 0;
        for (k, (at, len)) in beats.iter().enumerate() {
            let here = u as u32 * 32 + at;
            // 앞 마디의 모양은 늘 같다. 바뀌는 것은 뒤 마디뿐이다.
            let away = if fresh && u == 2 {
                other[k]
            } else if k < n {
                figure[k]
            } else if u % 2 == 1 && plan.mirror {
                2 * figure[n - 1] - tail[k]
            } else if u % 2 == 1 {
                tail[k]
            } else {
                figure[k]
            };
            let mut deg = home + start[u] + away;
            while pitch(deg) > v.high {
                deg -= 7;
            }
            while pitch(deg) < v.low {
                deg += 7;
            }
            let worst = |deg: i32| (0..*len).map(|c| h.rough(here + c, pitch(deg))).max().unwrap();
            let last = k + 1 == beats.len();
            let heavy = *len >= 3 || at % 8 == 0;
            // 긴 음의 긴장음도 넷에 하나는 남긴다. 그 음이 가슴에 남는다.
            let allow = if last && u == 3 { 0 } else if heavy && d.yes(0.72) { 0 } else if heavy || *len >= 2 { 1 } else { 2 };
            // 화음에 맞추느라 옮길 때도 오르내림은 지킨다. 뜻하지 않은 되풀이 음이 가장 귀에 걸린다.
            let before = if k == 0 { None } else { out.last().map(|t| t.pitch) };
            let want = (away - was).signum();
            let toll = |off: i32| {
                let p = pitch(deg + off);
                let way = before.map_or(want, |b| (p - b).signum());
                let bent = if way == want { 0 } else if way == 0 { 3 } else { 2 };
                (worst(deg + off) <= allow && (v.low..=v.high).contains(&p)).then_some(2 * off.abs() + bent)
            };
            let up = away >= 0;
            let ways = if up { [0, 1, -1, 2, -2, 3] } else { [0, -1, 1, -2, 2, -3] };
            if let Some(off) = ways.into_iter().filter(|o| toll(*o).is_some()).min_by_key(|o| toll(*o).unwrap()) {
                deg += off;
            }
            was = away;
            out.push(Tone { at: here, len: *len, pitch: pitch(deg) });
        }
    }
    out
}

/// 첫 마디의 오르내림이 뒤의 말에서도 같은가. 화음에 맞추다 모양이 무너진 것을 가린다.
fn kept(m: &[Tone]) -> f32 {
    let ways = |u: u32| -> Vec<(u32, i32)> {
        let bar: Vec<&Tone> = m.iter().filter(|t| t.at / 16 == 2 * u).collect();
        bar.windows(2).map(|w| (w[1].at % 16, (w[1].pitch - w[0].pitch).signum())).collect()
    };
    let one = ways(0);
    let (mut same, mut all) = (0, 0);
    for u in 1..4 {
        for x in ways(u) {
            if let Some(y) = one.iter().find(|y| y.0 == x.0) {
                all += 1;
                same += (x.1 == y.1) as i32;
            }
        }
    }
    if all == 0 { 1.0 } else { same as f32 / all as f32 }
}

/// 가장 못난 자리가 있으면 버린다(None). 남은 것만 견준다.
fn judge(m: &[Tone], h: &Harmony, v: &Voice, plan: &Plan) -> Option<f32> {
    let leaps: Vec<i32> = m.windows(2).map(|w| w[1].pitch - w[0].pitch).collect();
    let top = m.iter().map(|t| t.pitch).max()?;
    let low = m.iter().map(|t| t.pitch).min()?;
    let scale = |p: i32| (p - h.tonic).rem_euclid(12);
    let last = m[m.len() - 1];
    let half = m.iter().rev().find(|t| t.at < 64)?;
    let first = m.iter().rev().find(|t| t.at < 32)?;
    // 못 부를 도약, 연달아 뛰기, 화음과 안 맞는 긴 음, 안 닫힌 끝.
    let bad = leaps.iter().any(|l| l.abs() == 6 || l.abs() == 10 || l.abs() == 11 || l.abs() > 12)
        || leaps.windows(2).any(|w| w[0].abs() >= 5 && w[1].abs() >= 5 && w[0] * w[1] > 0)
        || leaps.windows(if v.stay > 3.0 { 5 } else { 4 }).any(|w| w.iter().all(|l| *l == 0))
        || m.iter().any(|t| t.len >= 2 && (0..t.len).any(|c| h.rough(t.at + c, t.pitch) >= 2))
        || ![0, 3, 4, 7].contains(&scale(last.pitch))
        || !(7..=19).contains(&(top - low))
        // 꼭대기를 맺는 자리에 두면 공중에 뜬 채 끝난다.
        || m.iter().any(|t| t.at >= 104 && t.pitch == top)
        || top - last.pitch < 3;
    if bad {
        return None;
    }
    let n = leaps.len() as f32;
    let share = |a: i32, b: i32| leaps.iter().filter(|l| (a..=b).contains(&l.abs())).count() as f32 / n;
    // 꼭대기를 잇달아 두드리는 것은 한 번으로 센다.
    let peaks = (0..m.len()).filter(|i| m[*i].pitch == top && (*i == 0 || m[*i - 1].pitch != top)).count() as f32;
    let crown = m.iter().filter(|t| t.pitch == top).max_by_key(|t| t.len)?;
    // 꼭대기에는 걸어 오르거나 3도로 닿는다. 멀리서 튀면 뜬금없다.
    let climb = m.windows(2).find(|w| w[1].pitch == top).map_or(9, |w| top - w[0].pitch);
    let longs: Vec<&Tone> = m.iter().filter(|t| t.len >= 4).collect();
    let tense = longs.iter().filter(|t| h.rough(t.at, t.pitch) == 1).count() as f32 / longs.len().max(1) as f32;
    let strong: Vec<&Tone> = m.iter().filter(|t| t.at % 16 == 0 || t.len >= 4).collect();
    let roots = strong.iter().filter(|t| (t.pitch - h.slot(t.at).bass).rem_euclid(12) == 0).count() as f32 / strong.len().max(1) as f32;
    let kinds = {
        let mut k: Vec<i32> = m.iter().map(|t| t.pitch).collect();
        k.sort();
        k.dedup();
        k.len() as f32
    };
    let mut s = 0.0;
    s += 1.5 * near(share(1, 2), 0.52, 0.12);
    s += 1.5 * near(share(0, 0), 0.06 * v.stay, 0.07);
    s += near(share(5, 12), 0.1, 0.06);
    s += 3.0 * near(peaks, 1.0, 1.0);
    s += 2.0 * near(crown.at as f32 / 128.0, plan.peak, 0.1);
    // 앞 절반이 꼭대기 가까이 가 버리면 뒤에 오를 데가 없다.
    let early = m.iter().filter(|t| t.at < 64).map(|t| t.pitch).max()?;
    let drop = m.windows(2).rev().find(|w| w[0].pitch == top).map_or(9, |w| top - w[1].pitch);
    s += if drop > 5 { -1.5 } else { 0.0 };
    s += if climb <= 4 { 1.0 } else if climb > 7 { -1.5 } else { 0.0 };
    // 구절 사이의 숨. 네 번 모두 비우는 칸을 센다.
    let breath: u32 = (0..4u32).map(|u| (u * 32 + 32).saturating_sub(m.iter().filter(|t| t.at / 32 == u).map(|t| t.at + t.len).max().unwrap_or(0))).sum();
    s += near(breath as f32, 22.0, 6.0);
    s += 1.5 * near((top - early) as f32, 4.0, 2.0);
    s += if crown.len >= 3 { 1.0 } else if crown.len == 1 { -1.0 } else { 0.0 };
    s += near(tense, 0.25, 0.15);
    s += near(kinds, 7.5, 1.5);
    s += 1.5 * near(kept(m), 0.9, 0.3);
    // 첫 마디가 너무 좁으면 맴돌고 너무 넓으면 못 부른다.
    let head: Vec<i32> = m.iter().filter(|t| t.at < 16).map(|t| t.pitch).collect();
    let wide = head.iter().max()? - head.iter().min()?;
    s += near(wide as f32, 6.0, 2.5);
    // 센 자리마다 근음이면 베이스를 따라 읽는 것처럼 들린다.
    s += near(roots, 0.2, 0.15);
    s += if [2, 7, 11, 5, 10].contains(&scale(half.pitch)) { 1.5 } else { 0.0 };
    s += if [0, 3, 4].contains(&scale(last.pitch)) { 1.0 } else { 0.0 };
    s += if first.pitch == half.pitch { -1.0 } else { 0.0 };
    // 맺는 음에는 걸어서 닿는다. 내려앉으면 더 좋다.
    s += match leaps[leaps.len() - 1] {
        -2 | -1 => 1.5,
        1 | 2 => 1.0,
        0 => -1.0,
        _ => 0.0,
    };
    Some(s)
}

pub(super) fn hook(d: &mut Dice, v: &Voice, h: &Harmony) -> Vec<Tone> {
    let plan = plan(d);
    let mut all: Vec<(f32, Vec<Tone>)> = Vec::new();
    let mut spare = None;
    for k in 0..3000 {
        let m = attempt(d, v, h, &plan);
        if let Some(s) = judge(&m, h, v, &plan) {
            all.push((s, m));
        } else if spare.is_none() {
            spare = Some(m);
        }
        if all.len() >= 120 || (k > 900 && all.len() >= 20) {
            break;
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    if all.is_empty() {
        return spare.unwrap();
    }
    let n = (all.len() / 20).max(1);
    all.swap_remove(d.below(n)).1
}

/// 길게 끌다 당겨 놓는 트랜스의 노래.
pub(super) const ANTHEM: Voice = Voice {
    say: &[("x-----x---x-----", 3.0), ("x-------x---x---", 2.0), ("x-----x-----x---", 3.0), ("x---x---x-----x-", 1.5), ("x-----x-x-----x-", 1.5), ("x---------x---x-", 1.5), ("....x---x---x---", 1.5), ("x---x-------x---", 1.5)],
    breathe: &[("x---------......", 2.0), ("x-----x-----....", 2.0), ("x---x-------....", 2.0), ("x-----x---x-----", 1.0), ("x-------x---....", 1.5), ("x---------x-....", 1.0)],
    close: &[("x---x-----------", 2.0), ("x-------------..", 1.5), ("x-----x---------", 2.0), ("x-------x-------", 1.0)],
    low: 67,
    high: 86,
    jump: &[(3, 2.0), (4, 3.0), (5, 1.0)],
    stay: 1.8,
    fresh: 0.0,
};

/// 통통 튀는 게임의 가락.
pub(super) const RUN: Voice = Voice {
    say: &[("x-x-x---x-x-x---", 1.5), ("x--x--x-x-x-x-..", 2.0), ("x-..x-x-x--x--x-", 2.0), ("x---x-x-x-..x-x-", 1.5), ("x--x--x---x-x-x-", 2.0), ("x-xxx-x-x---x-..", 1.0), ("x--x----x--x----", 1.5), ("..x-x-x---x-x---", 1.5), ("x-x-....x-x-x---", 1.5), ("x---..x-x---x-..", 1.0)],
    breathe: &[("x--x--x---......", 2.0), ("x-x-x-----......", 2.0), ("x---x-x---......", 1.5), ("x-----..x-x-....", 1.0), ("x--x----........", 1.0), ("x---x-----......", 1.5), ("..x-x-x---......", 1.0)],
    close: &[("x-x-x-x-x---....", 1.5), ("x--x--x-----....", 2.0), ("x-x-x-------....", 1.5), ("x---x-x-----....", 1.0)],
    low: 71,
    high: 91,
    jump: &[(3, 1.0), (4, 3.0), (5, 2.0), (7, 1.0)],
    stay: 1.8,
    fresh: 0.0,
};

/// 덜어 낸 대목의 느린 노래.
pub(super) const CALM: Voice = Voice {
    say: &[("x-------x-----x-", 1.0), ("x-----x-x-------", 2.0), ("....x---x---x---", 1.5), ("x---x-------x---", 1.5), ("x---------x-x---", 1.0), ("..x-x---x-------", 1.0)],
    breathe: &[("x-----------....", 2.0), ("x---x-----......", 1.5), ("x-------x---....", 1.0), ("....x---x---....", 1.0)],
    close: &[("x-----------....", 1.0), ("x---x-------....", 1.5)],
    low: 67,
    high: 86,
    jump: &[(2, 1.0), (3, 2.0), (4, 2.0)],
    stay: 1.8,
    fresh: 0.0,
};

/// 말이 촘촘한 A멜로. 한 음에 한 글자.
pub(super) const TALK: Voice = Voice {
    say: &[("x-x-x-x-x-x-x-..", 2.0), ("..x-x-x-x-x-x-x-", 2.0), ("x-x-xxx-x-x-x-..", 1.5), ("x---x-x-x-x-x---", 1.0), ("..x-x-xxx-x-x---", 1.5), ("x-x-x---..x-x---", 2.0), ("..x-x-x---x-x-..", 2.0), ("x-xxx---x-x-x---", 1.0)],
    breathe: &[("x-x-x---x---....", 2.0), ("x-x-x-x-----....", 2.0), ("xxx-x-x-x---....", 1.5), ("x---x-----......", 1.0), ("..x-x-x-x---....", 1.5)],
    close: &[("x-x-x-x-x-----..", 1.5), ("x-x-x---x---....", 1.5)],
    low: 60,
    high: 75,
    jump: &[(2, 1.0), (3, 2.0), (4, 1.0)],
    stay: 3.6,
    fresh: 0.5,
};

/// B멜로: 길게 끌며 올라간다.
pub(super) const RISE: Voice = Voice {
    say: &[("x---x---x---x---", 1.5), ("x-----x-x---x---", 2.0), ("x---x-x-x-------", 2.0), ("..x-x---x---x-x-", 1.0), ("....x-x-x---x---", 1.0)],
    breathe: &[("x-------x---....", 1.5), ("x-----------....", 1.5), ("x---x-x-----....", 1.5), ("..x-x---x---....", 1.0)],
    close: &[("x---x---x---....", 1.0), ("x-------........", 1.0)],
    low: 63,
    high: 78,
    jump: &[(2, 1.0), (3, 2.0), (4, 1.0)],
    stay: 1.6,
    fresh: 0.3,
};

/// 사비: 첫머리에서 뛰고, 두 박을 몰아친 뒤 길게 놓는다.
pub(super) const SABI: Voice = Voice {
    say: &[("x---x-x-x-x-x---", 2.0), ("x-----x-x-x-x-x-", 2.0), ("x--x--x-x-xxx-x-", 1.5), ("x---x---xxx-x-x-", 1.5), ("x-x-x---x-x-x---", 1.5), ("x--x--x---x-x-x-", 2.0), ("x-------x-x-x---", 1.5), ("..x-x-x-x-----x-", 1.5), ("x---x-----x-x-..", 1.5), ("x-----x---x-x---", 1.5)],
    breathe: &[("x-x-x-------....", 2.0), ("x---x-x-----....", 2.0), ("x-x-x-x-x---....", 2.0), ("x-xxx-x-----....", 1.0), ("x-----x-x---....", 1.5), ("..x-x-x-----....", 1.0)],
    close: &[("x-x-x---x-----..", 1.5), ("x---x---x-----..", 1.5), ("x-x-x-------....", 1.0), ("x-----x-----....", 1.0)],
    low: 66,
    high: 82,
    jump: &[(3, 2.0), (4, 3.0), (5, 1.5), (7, 0.7)],
    stay: 2.4,
    fresh: 0.75,
};

/// 드럼 위로 떠가는 긴 가락.
pub(super) const FLOAT: Voice = Voice {
    say: &[("x-------x-------", 1.5), ("x---------x-x---", 2.0), ("....x-----x-----", 2.0), ("x-----x---------", 1.5), ("x---x-----x-----", 1.5), ("x-----x-x-------", 1.5), ("..x-x-----x-x---", 1.5), ("x-----x-----x---", 1.5)],
    breathe: &[("x-----------....", 1.5), ("x---x-------....", 2.0), ("x-------........", 1.5), ("x-----x-----....", 1.5), ("x-x-x-------....", 1.0)],
    close: &[("x-----------....", 1.0), ("x-----x-----....", 1.5), ("x---x-------....", 1.0)],
    low: 64,
    high: 82,
    jump: &[(3, 1.5), (4, 2.5), (5, 1.0)],
    stay: 1.2,
    fresh: 0.5,
};

/// 노래하는 드롭. 센 박에서 시작하고 끝을 비운다.
pub(super) const DROP: Voice = Voice {
    say: &[("x-----x-x---x-..", 2.0), ("x---x---x-----x-", 2.0), ("x-----x-x-------", 2.0), ("x---x-x-x---x---", 1.5), ("x---------x-x-..", 1.5), ("x---x-----x-x-..", 1.5), ("....x-x-x---x-..", 1.0), ("x-----x-----x-..", 1.5)],
    breathe: &[("x-----x-x---....", 2.0), ("x---x---x---....", 1.5), ("x-------x-x-....", 1.0), ("x-----------....", 1.0), ("x-------x---....", 1.5)],
    close: &[("x-----x-x---....", 1.0), ("x---x---x---....", 1.0), ("x-----------....", 1.0)],
    low: 69,
    high: 87,
    jump: &[(3, 1.5), (4, 3.0), (5, 1.0)],
    stay: 1.8,
    fresh: 0.0,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_head_comes_back() {
        // 첫 마디의 리듬은 세 번 더 그대로 돌아온다.
        let h = jazz(&mut Dice::new(5, 1));
        for seed in 0..40 {
            let m = hook(&mut Dice::new(seed, 2), &RUN, &h);
            let bar = |b: u32| m.iter().filter(|t| t.at / 16 == b).map(|t| (t.at % 16, t.len)).collect::<Vec<_>>();
            assert!(bar(0) == bar(2) && bar(2) == bar(4) && bar(4) == bar(6), "{seed}");
            assert!(m.iter().all(|t| (RUN.low..=RUN.high).contains(&t.pitch)));
        }
    }
}
