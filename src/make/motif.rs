//! 짧은 말 하나로 짓는 가락. 한 마디짜리 동기를 고르고, 여덟 마디를 모두 그 동기에서 끌어낸다.
//!
//! 되풀이는 음까지 그대로다. 화음이 바뀌어도 가락이 버텨야 일부러 쓴 말로 들린다. 그래서 음을 화음에 맞춰 옮기는 대신,
//! 도는 화음 모두와 어울리는 동기를 찾고, 없으면 부딪치는 그 음만 옆으로 비킨다. `hook`은 같은 리듬을 두고도 음을 매번 옮겨, 돌아온 말을 알아듣기 어려웠다.

use super::*;

/// 여덟 마디의 마디마다 하는 일.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Act {
    /// 그대로.
    R,
    /// 끝 음만 다르게.
    E,
    /// 앞머리만 말하고 머문다.
    F,
    /// 통째로 올려 부른다. 꼭대기가 여기 온다.
    S,
    /// 다른 리듬으로 받는다. 곡 안에서 늘 같은 말이다.
    Q,
    /// 앞머리에서 으뜸화음의 음으로 내려앉는다. 끝 화음에 그 음이 없으면 가까운 화음 음으로.
    K,
}
use Act::*;

pub(super) type Form = [Act; 8];

/// 장르의 말버릇.
pub(super) struct Habit {
    /// 동기의 리듬, 한 마디. x 치기, - 끌기, . 쉬기.
    pub say: &'static [(&'static str, f32)],
    pub forms: &'static [(Form, f32)],
    pub low: i32,
    pub high: i32,
}

fn read(bar: &str) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (i, c) in bar.chars().enumerate() {
        match c {
            'x' => out.push((i as u32, 1)),
            '-' => out.last_mut().unwrap().1 += 1,
            _ => {}
        }
    }
    out
}

/// 동기의 음들, 첫 음에서 잰 음계 걸음. 앞뒤 반 마디의 리듬이 같으면 뒤는 앞을 되풀이하거나 옮긴 것이다.
fn figure(d: &mut Dice, beats: &[(u32, u32)]) -> Vec<i32> {
    let half = |k: u32| beats.iter().filter(|b| b.0 / 8 == k).map(|b| (b.0 % 8, b.1)).collect::<Vec<_>>();
    let (a, b) = (half(0), half(1));
    let walk = |d: &mut Dice, n: usize| {
        let mut out = vec![0];
        for _ in 1..n {
            let step = d.pick(&[(0, 1.5), (1, 3.0), (2, 2.5), (3, 1.0), (4, 0.8)]) * if d.yes(0.5) { 1 } else { -1 };
            out.push(out[out.len() - 1] + step);
        }
        out
    };
    if a == b && a.len() >= 2 {
        let one = walk(d, a.len());
        let by = d.pick(&[(0, 2.0), (-1, 1.5), (1, 1.5), (-2, 0.7), (2, 0.7)]);
        let mut two: Vec<i32> = one.iter().map(|x| x + by).collect();
        if by == 0 {
            *two.last_mut().unwrap() += d.pick(&[(1, 1.0), (-1, 1.0), (2, 1.0), (-2, 1.0)]);
        }
        return one.into_iter().chain(two).collect();
    }
    walk(d, beats.len())
}

/// 한 동기와 짜임으로 여덟 마디를 적는다. 화음과 부딪쳐 옮긴 음의 수를 함께 준다.
fn attempt(d: &mut Dice, v: &Habit, h: &Harmony, form: &Form) -> Option<(Vec<Tone>, u32)> {
    let scale = h.scale();
    let pitch = |deg: i32| 60 + h.tonic + scale[deg.rem_euclid(7) as usize] + 12 * deg.div_euclid(7);
    let beats = read(d.pick(v.say));
    let fig = figure(d, &beats);
    let reply = (0..6).map(|_| read(d.pick(v.say))).find(|b| *b != beats)?;
    let turn = figure(d, &reply);
    let aside = d.pick(&[(0, 2.0), (1, 1.5), (2, 1.5), (-1, 1.0)]);
    // 동기의 첫 음: 음역의 아래 절반에서, 올려 부를 자리를 남기고.
    let can: Vec<i32> = (-14..21).filter(|g| (v.low..=v.low + 11).contains(&pitch(*g))).collect();
    let home = can[d.below(can.len())];
    let lift = d.pick(&[(1, 1.0), (2, 2.0), (3, 1.5), (4, 0.7)]);
    let bend = d.pick(&[(1, 1.0), (2, 1.5), (-1, 1.0), (-2, 1.0)]);
    // 앞머리: 첫 반 마디. 한 음뿐이면 두 음까지.
    let head = beats.iter().filter(|b| b.0 < 8).count().max(2).min(beats.len());
    let worst = |at: u32, len: u32, p: i32| (0..len).map(|c| h.rough(at + c, p)).max().unwrap();
    // 머무는 음만은 그때의 화음에서 가장 가까운 음을 짚는다.
    let rest = |at: u32, len: u32, want: i32, home: bool| {
        (0..5).flat_map(|k| [want - k, want + k]).find(|g| {
            let p = pitch(*g);
            (v.low..=v.high).contains(&p) && worst(at, len, p) == 0 && (!home || [0, 3, 4].contains(&(p - h.tonic).rem_euclid(12)))
        })
    };
    let (mut out, mut moved): (Vec<Tone>, u32) = (Vec::new(), 0);
    for (b, act) in form.iter().enumerate() {
        let from = b as u32 * 16;
        let up = if *act == S { lift } else { 0 };
        let whole = matches!(act, R | S | E | Q);
        let (beats, fig, up) = if *act == Q { (&reply, &turn, aside) } else { (&beats, &fig, up) };
        let n = if whole { beats.len() } else { head - 1 };
        for k in 0..n {
            let (at, len) = (from + beats[k].0, beats[k].1);
            let last = *act == E && k + 1 == beats.len();
            let mut deg = home + fig[k] + up;
            if last {
                deg = rest(at, len, deg + bend, false)?;
            }
            let ok = |g: &i32| (v.low..=v.high).contains(&pitch(*g)) && (len < 2 || worst(at, len, pitch(*g)) <= 1);
            if !(v.low..=v.high).contains(&pitch(deg)) {
                return None;
            }
            if !ok(&deg) {
                deg = [deg - 1, deg + 1, deg - 2, deg + 2].into_iter().find(ok)?;
                moved += 1;
            }
            out.push(Tone { at, len, pitch: pitch(deg) });
        }
        if !whole {
            // 앞머리의 끝 음에서 길게 머문다.
            let at = from + beats[head - 1].0;
            let len = (from + 14 - at).min(if *act == K { 10 } else { 8 });
            let want = home + fig[head - 1];
            let deg = if *act == K { rest(at, len, want - 1, true).or_else(|| rest(at, len, want - 1, false))? } else { rest(at, len, want, false)? };
            out.push(Tone { at, len, pitch: pitch(deg) });
        }
    }
    Some((out, moved))
}

/// 못 부를 것은 버리고(None) 남은 것을 견준다. 첫 마디가 곧 동기라, 동기의 됨됨이를 가장 무겁게 본다.
fn judge(m: &[Tone], h: &Harmony) -> Option<f32> {
    let leaps: Vec<i32> = m.windows(2).map(|w| w[1].pitch - w[0].pitch).collect();
    let word: Vec<i32> = m.iter().filter(|t| t.at < 16).map(|t| t.pitch).collect();
    let steps: Vec<i32> = word.windows(2).map(|w| w[1] - w[0]).collect();
    let bad = leaps.iter().any(|l| matches!(l.abs(), 6 | 10 | 11) || l.abs() > 12)
        || leaps.windows(2).any(|w| w[0].abs() >= 5 && w[1].abs() >= 5 && w[0] * w[1] > 0)
        || steps.windows(3).any(|w| w.iter().all(|s| *s == 0));
    if bad || steps.is_empty() {
        return None;
    }
    let mut kinds = word.clone();
    kinds.sort();
    kinds.dedup();
    let wide = kinds[kinds.len() - 1] - kinds[0];
    if kinds.len() < 2 {
        return None;
    }
    let mut s = 0.0;
    // 적은 음으로 말한다. 셋이면 외우기 쉽다.
    s += 2.0 * near(kinds.len() as f32, 3.2, 0.8);
    s += 1.5 * near(wide as f32, 6.0, 2.0);
    // 얼굴이 되는 도약 하나와, 그것을 받는 걸음.
    let jumps = steps.iter().filter(|s| s.abs() >= 3).count();
    s += match jumps { 1 => 2.0, 2 => 0.5, 0 => -1.5, _ => -2.0 };
    // 한쪽으로만 가는 음계는 말이 아니라 연습이다.
    s += if steps.iter().all(|x| *x > 0) || steps.iter().all(|x| *x < 0) { -1.5 } else { 0.5 };
    // 첫 음이 으뜸음이면 싱겁다. 단조의 3도나 5도에서 말을 꺼낸다.
    s += match (word[0] - h.tonic).rem_euclid(12) { 3 | 4 | 7 => 1.0, 0 => -0.3, _ => 0.0 };
    // 되풀이하는 음의 셋에 둘은 그때의 화음 안에 있어야 붕 뜨지 않는다.
    let long: Vec<&Tone> = m.iter().filter(|t| t.len >= 3 || t.at % 8 == 0).collect();
    let tense = long.iter().filter(|t| h.rough(t.at, t.pitch) > 0).count() as f32 / long.len().max(1) as f32;
    s += 2.5 * near(tense, 0.2, 0.12);
    // 꼭대기는 올려 부른 자리에 한 번.
    let top = m.iter().map(|t| t.pitch).max()?;
    let crown = m.iter().find(|t| t.pitch == top)?;
    s += if crown.at >= 64 { 1.5 } else { -1.5 };
    s += if leaps[leaps.len() - 1].abs() <= 4 { 0.7 } else { -2.0 };
    Some(s)
}

pub(super) fn tune(d: &mut Dice, v: &Habit, h: &Harmony) -> Vec<Tone> {
    let form = d.pick(v.forms);
    let mut all: Vec<(f32, Vec<Tone>)> = Vec::new();
    for k in 0..40_000 {
        if let Some((m, moved)) = attempt(d, v, h, &form)
            && let Some(s) = judge(&m, h)
        {
            all.push((s - 5.0 * moved as f32, m));
        }
        if all.len() >= 400 || (k > 8000 && all.len() >= 20) {
            break;
        }
    }
    if all.is_empty() {
        // 어느 동기도 버티지 못하는 화음. 옛 방식으로 짓는다.
        return hook::hook(d, &hook::ANTHEM, h);
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let n = (all.len() / 20).max(1);
    all.swap_remove(d.below(n)).1
}

/// 묻고 비운다. 작은 말이라 마디의 뒤를 넉넉히 남긴다.
pub(super) const SMALL: Habit = Habit {
    say: &[("x--x--x---......", 2.0), ("x-x---x---......", 1.5), ("..x-x---x---....", 1.5), ("x---x-x-----....", 2.0), ("x--x--x-----x---", 1.0), ("x-x-x-----......", 1.0)],
    forms: &[([R, F, R, Q, R, F, S, K], 2.0), ([R, Q, R, F, R, Q, S, K], 1.5), ([R, F, R, Q, S, F, R, K], 1.0)],
    low: 67,
    high: 84,
};

/// 손을 들게 하는 한 마디. 거의 그대로 돈다.
pub(super) const ANTHEM: Habit = Habit {
    say: &[("x--x--x-x--x--x-", 2.0), ("x-----x-x-----x-", 2.0), ("x---x-x-x---x-x-", 1.5), ("x-----x---x-----", 2.0), ("x--x--x---x-x---", 2.0), ("x--x--x---------", 1.0)],
    forms: &[([R, Q, R, E, R, Q, S, K], 2.0), ([R, R, Q, F, R, R, Q, K], 1.5), ([R, E, R, Q, S, E, R, K], 1.0)],
    low: 67,
    high: 86,
};

/// 밤길의 후렴. 길게 끄는 음이 얼굴이다.
pub(super) const NEON: Habit = Habit {
    say: &[("x-----x-x-------", 2.0), ("x--x--x---------", 1.5), ("x-----x-x-----x-", 1.5), ("x---x-x-----x---", 1.5), ("..x-x-x-----x---", 1.0), ("x-x---x-----x---", 1.0)],
    forms: &[([R, F, R, Q, R, F, S, K], 2.0), ([R, Q, R, F, R, Q, S, K], 1.5), ([R, Q, R, F, S, E, R, K], 1.0)],
    low: 65,
    high: 83,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_words_come_back_note_for_note() {
        // 화음이 거칠면 음 하나쯤은 비켜야 한다. 그래도 열에 아홉은 두 번 넘게 음까지 그대로 돌아온다.
        let mut kept = [0, 0];
        for v in [&SMALL, &ANTHEM, &NEON] {
            for seed in 0..40 {
                // 트랜스의 화음과, 가장 거친 덥스텝의 화음.
                for (k, h) in [club::sky(&mut Dice::new(seed, 1)), dark(&mut Dice::new(seed, 1))].iter().enumerate() {
                let m = tune(&mut Dice::new(seed, 2), v, h);
                let bar = |b: u32| m.iter().filter(|t| t.at / 16 == b).map(|t| (t.at % 16, t.len, t.pitch)).collect::<Vec<_>>();
                kept[k] += ((1..8).filter(|b| bar(*b) == bar(0)).count() >= 2) as u32;
                assert!(m.windows(2).all(|w| w[0].at + w[0].len <= w[1].at));
                assert!(m.iter().all(|t| (v.low..=v.high).contains(&t.pitch)));
                }
            }
        }
        assert!(kept[0] >= 104 && kept[1] >= 104, "{kept:?}/120");
    }
}
