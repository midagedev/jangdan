//! 노래하는 가락. 두 마디짜리 말을 지어, 묻고 답하고 **같은 말을 음까지 그대로 다시 하고** 맺는다.
//!
//! 여덟 마디의 꼴과 음의 이어짐은 퍼블릭 도메인 악보(PDMX) 2,000여 곡에서 센 것을 따른다(`tools/corpus/form.py`).
//! 음은 앞 걸음과 지금 도수를 보고 하나씩 고른다. 돌아올 말은 돌아올 자리의 화음까지 미리 보고 지어, 음을 옮기지 않아도 된다.
//! 많이 만들어 거른 뒤 상위 스물에 하나 안에서 아무거나 고른다. 맨 위만 고르면 곡이 다 닮는다.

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
    /// 말의 얼굴이 되는 도약의 크기(음계 걸음).
    pub jump: &'static [(i32, f32)],
    /// 같은 음을 되풀이하는 정도. 말하듯 부를수록 크다.
    pub stay: f32,
    /// 답하는 말이 새 리듬을 꺼내는 정도.
    pub fresh: f32,
    /// 다음 말의 첫 박 앞에서 미리 들어가는 정도.
    pub early: f32,
}

type Beats = Vec<(u32, u32)>;

fn read(bar: &str, from: u32) -> Beats {
    let mut out: Beats = Vec::new();
    for (i, c) in bar.chars().enumerate() {
        match c {
            'x' => out.push((from + i as u32, 1)),
            '-' => out.last_mut().unwrap().1 += 1,
            _ => {}
        }
    }
    out
}

/// 앞 걸음이 -4..4일 때 다음 걸음 -7..7의 천분율.
const STEPS: [[i32; 15]; 9] = [
    [2, 1, 3, 6, 18, 11, 60, 225, 128, 105, 95, 155, 66, 33, 94],
    [2, 1, 2, 23, 12, 68, 124, 200, 114, 107, 219, 65, 30, 11, 22],
    [4, 2, 4, 9, 41, 113, 150, 176, 183, 192, 55, 33, 19, 7, 12],
    [3, 1, 2, 12, 30, 82, 359, 172, 239, 45, 21, 18, 7, 3, 6],
    [6, 1, 3, 16, 25, 50, 157, 506, 125, 45, 27, 19, 7, 2, 11],
    [7, 2, 12, 24, 37, 79, 253, 167, 311, 67, 21, 12, 4, 2, 3],
    [5, 9, 12, 31, 44, 191, 177, 179, 174, 110, 45, 13, 7, 1, 1],
    [21, 3, 17, 37, 181, 65, 178, 203, 161, 94, 18, 18, 1, 1, 1],
    [62, 20, 51, 110, 91, 81, 222, 214, 68, 22, 44, 9, 5, 1, 1],
];
/// 말의 첫걸음.
const FIRST_STEP: [i32; 15] = [16, 5, 10, 30, 39, 64, 192, 296, 161, 68, 47, 34, 14, 6, 16];
/// 도수 1..7에서 다음 걸음.
const FROM: [[i32; 15]; 7] = [
    [12, 2, 10, 18, 65, 70, 134, 325, 182, 77, 35, 45, 9, 2, 13],
    [9, 3, 7, 29, 26, 42, 296, 239, 202, 63, 44, 21, 5, 7, 8],
    [10, 2, 12, 26, 19, 108, 247, 243, 161, 94, 36, 12, 16, 3, 9],
    [9, 6, 9, 7, 53, 76, 226, 294, 210, 42, 13, 27, 11, 2, 13],
    [15, 5, 5, 46, 38, 83, 184, 308, 131, 44, 79, 25, 16, 5, 16],
    [9, 3, 12, 24, 43, 52, 244, 249, 133, 121, 35, 41, 12, 8, 15],
    [10, 4, 6, 22, 16, 93, 177, 236, 309, 53, 32, 12, 13, 6, 10],
];
const ANY: [i32; 15] = [11, 4, 9, 25, 40, 74, 211, 277, 182, 70, 41, 28, 11, 5, 12];
/// 말을 꺼내는 음의 도수.
const OPEN: [f32; 7] = [22.0, 11.0, 15.0, 11.0, 20.0, 13.0, 7.0];

/// 두 마디마다 하는 일.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Role {
    /// 첫 말. 돌아올 때는 음까지 그대로다.
    A,
    /// 앞 마디는 첫 말 그대로, 끝만 다르게.
    Turn,
    /// 첫 말의 앞 마디를 옮겨서.
    Shift,
    /// 답하는 말. 열어 둔 채 끝난다.
    B,
    /// 한 마디짜리 조각을 되풀이하며 밀어 올린다.
    Push,
    /// 맺는 말.
    C,
}
use Role::*;

const FORMS: &[([Role; 4], f32)] = &[
    ([A, B, A, C], 3.0),
    ([A, B, Turn, C], 2.0),
    ([A, Turn, Push, C], 2.0),
    ([A, A, B, C], 1.0),
    ([A, Turn, B, C], 1.0),
    ([A, Shift, B, C], 1.0),
    ([A, Shift, Push, C], 1.0),
];

struct Pen<'a> {
    h: &'a Harmony,
    v: &'a Voice,
    scale: [i32; 7],
}

impl Pen<'_> {
    fn pitch(&self, g: i32) -> i32 {
        60 + self.h.tonic + self.scale[g.rem_euclid(7) as usize] + 12 * g.div_euclid(7)
    }

    fn inside(&self, g: i32) -> bool {
        (self.v.low..=self.v.high).contains(&self.pitch(g))
    }

    fn worst(&self, at: u32, len: u32, g: i32) -> i32 {
        (0..len).map(|c| self.h.rough(at + c, self.pitch(g))).max().unwrap()
    }

    /// 이 음이 울릴 자리마다 화음과 얼마나 어울리는가. 처음 울리는 자리에서는 부딪치면 안 된다.
    fn fits(&self, at: u32, len: u32, g: i32, uses: &[u32]) -> f32 {
        let heavy = len >= 3 || at % 8 == 0;
        uses.iter().enumerate().map(|(i, u)| match self.worst(u + at, len, g) {
            0 => 1.0,
            1 => if len >= 6 { 0.15 } else if heavy { 0.35 } else { 0.8 },
            _ => if i == 0 { 0.0 } else { 0.12 },
        }).product()
    }

    /// 음을 하나씩 고르며 걷는다. `last`는 맺는 음의 도수별 무게.
    fn walk(&self, d: &mut Dice, beats: &[(u32, u32)], uses: &[u32], from: Option<i32>, center: i32, face: Option<(usize, i32)>, last: Option<&[f32; 7]>) -> Option<Vec<i32>> {
        let mut out: Vec<i32> = Vec::new();
        let mut was: Option<i32> = None;
        let end = |k: usize, g: i32| if k + 1 == beats.len() { last.map_or(1.0, |l| l[g.rem_euclid(7) as usize]) } else { 1.0 };
        for (k, (at, len)) in beats.iter().enumerate() {
            let near_home = |g: i32| 1.0 / (1.0 + ((g - center) * (g - center)) as f32 / 14.0);
            let before = out.last().copied().or(from);
            let all: Vec<(i32, f32)> = match before {
                None => (center - 5..=center + 5).filter(|g| self.inside(*g)).map(|g| (g, OPEN[g.rem_euclid(7) as usize] * near_home(g) * self.fits(*at, *len, g, uses) * end(k, g))).collect(),
                Some(b) => (-7..=7)
                    .filter(|s| self.inside(b + s))
                    .filter(|s| face.is_none_or(|(f, by)| f != k || *s == by))
                    .map(|s| {
                        let i = (s + 7) as usize;
                        let row = was.map_or(&FIRST_STEP, |w| &STEPS[(w.clamp(-4, 4) + 4) as usize]);
                        let mut w = if face.is_some_and(|f| f.0 == k) { 100.0 } else { row[i] as f32 * FROM[b.rem_euclid(7) as usize][i] as f32 / ANY[i] as f32 };
                        let semi = self.pitch(b + s) - self.pitch(b);
                        if s == 0 {
                            w *= self.v.stay / 3.2;
                        }
                        // 증4도와 7도, 같은 쪽으로 두 번 뛰기는 못 부른다.
                        if matches!(semi.abs(), 6 | 10 | 11) || was.is_some_and(|w| w.abs() >= 3 && s.abs() >= 3 && w * s > 0) {
                            w = 0.0;
                        }
                        (b + s, w * near_home(b + s) * self.fits(*at, *len, b + s, uses) * end(k, b + s))
                    })
                    .collect(),
            };
            let all: Vec<(i32, f32)> = all.into_iter().filter(|a| a.1 > 0.0).collect();
            if all.is_empty() {
                return None;
            }
            let g = d.pick(&all);
            was = before.map(|b| g - b);
            out.push(g);
        }
        Some(out)
    }

    /// 적는다. 돌아온 자리의 화음과 부딪치는 음만 옆으로 비킨다.
    fn write(&self, out: &mut Vec<Tone>, from: u32, beats: &[(u32, u32)], degs: &[i32]) -> Option<()> {
        for ((at, len), g) in beats.iter().zip(degs) {
            let ok = |g: &i32| self.inside(*g) && self.worst(from + at, *len, *g) <= 1;
            let g = [*g, g - 1, g + 1, g - 2, g + 2].into_iter().find(ok)?;
            out.push(Tone { at: from + at, len: *len, pitch: self.pitch(g) });
        }
        Some(())
    }
}

/// 답은 2, 5, 7, 4도로 열어 두고, 끝은 1, 3, 5도로 닫는다.
const HALF: [f32; 7] = [0.5, 2.5, 1.0, 1.0, 2.5, 0.7, 1.5];
const SHUT: [f32; 7] = [4.0, 0.0, 1.5, 0.0, 1.0, 0.0, 0.0];

fn attempt(d: &mut Dice, v: &Voice, h: &Harmony, form: &[Role; 4]) -> Option<Vec<Tone>> {
    let pen = Pen { h, v, scale: h.scale() };
    let mut home = -14;
    while pen.pitch(home) < v.low + 4 {
        home += 1;
    }
    let home = home + d.below(3) as i32;
    let places = |r: &[Role]| -> Vec<u32> { form.iter().enumerate().filter(|(_, f)| r.contains(f)).map(|(u, _)| u as u32 * 32).collect() };

    // 첫 말. 앞 마디는 끝만 바꾼 말에서도 그대로 울린다.
    let head = read(d.pick(v.say), 0);
    let tail = read(d.pick(v.breathe), 16);
    let n = head.len();
    let leap = |d: &mut Dice, n: usize| (n >= 2).then(|| (1 + d.below(n - 1), d.pick(v.jump) * if d.yes(0.75) { 1 } else { -1 }));
    let face = leap(d, n);
    let one = pen.walk(d, &head, &places(&[A, Turn]), None, home, face, None)?;
    let two = pen.walk(d, &tail, &places(&[A]), one.last().copied(), home, None, None)?;

    // 답하는 말의 리듬. 첫 말과 같거나 새것이다.
    // 첫 말의 리듬을 음만 바꿔 다시 쓰면 돌아온 줄 알았다가 어긋나므로, 대개는 새 리듬으로 답한다.
    let new = d.yes(0.7 + 0.3 * v.fresh);
    let fresh = |d: &mut Dice, all: &[(&'static str, f32)], not: &Beats, from: u32| (0..6).map(|_| read(d.pick(all), from)).find(|b| b != not).unwrap_or(not.clone());
    let other: Beats = if new { fresh(d, v.say, &head, 0) } else { head.clone() };
    let rest = fresh(d, v.breathe, &tail, 16);
    let mut reply: Option<Vec<i32>> = None;
    let mut out: Vec<Tone> = Vec::new();
    for (u, role) in form.iter().enumerate() {
        let from = u as u32 * 32;
        // 다음 말로 미리 들어가는 음. 앞말이 비운 자리에만 든다.
        let free = from - out.last().map_or(0, |t| t.at + t.len).min(from);
        let mut lead: Beats = Vec::new();
        if u % 2 == 1 && free >= 4 && !matches!(role, A | Push) && d.yes(v.early) {
            lead = if free >= 6 && d.yes(0.5) { vec![(28, 2), (30, 2)] } else { vec![(30, 2)] };
        }
        let last = out.last().map(|t| t.pitch);
        let deg = |p: Option<i32>| p.and_then(|p| (-21..28).find(|g| pen.pitch(*g) == p));
        let (beats, degs): (Beats, Vec<i32>) = match role {
            A => ([head.clone(), tail.clone()].concat(), [one.clone(), two.clone()].concat()),
            Turn | Shift => {
                let by = if *role == Shift { d.pick(&[(1, 2.0), (-1, 1.5), (2, 1.5), (-2, 0.7), (3, 0.7)]) } else { 0 };
                let first: Vec<i32> = one.iter().map(|g| g + by).collect();
                let more = pen.walk(d, &rest, &[from], first.last().copied(), home + by, None, Some(&HALF))?;
                ([head.clone(), rest.clone()].concat(), [first, more].concat())
            }
            B => {
                let lift = d.pick(&[(0, 1.5), (1, 2.0), (2, 1.5), (3, if u == 2 { 2.0 } else { 0.5 })]);
                let mut beats = other.clone();
                beats.extend(&rest);
                let jump = if d.yes(0.4) { leap(d, other.len()) } else { None };
                let uses = if u == 1 { vec![from, 96] } else { vec![from] };
                let degs = pen.walk(d, &beats, &uses, None, home + lift, jump, Some(&HALF))?;
                reply = Some(degs[..other.len()].to_vec());
                (beats, degs)
            }
            Push => {
                let lift = d.pick(&[(1, 1.0), (2, 2.0), (3, 1.5)]);
                let by = d.pick(&[(1, 3.0), (2, 1.5), (-1, 0.7)]);
                let bit = pen.walk(d, &head, &[from, from + 16], None, home + lift, None, None)?;
                let second: Beats = head.iter().map(|(a, l)| (a + 16, *l)).collect();
                ([head.clone(), second].concat(), bit.iter().copied().chain(bit.iter().map(|g| g + by)).collect())
            }
            C => {
                let close = read(d.pick(v.close), 16);
                // 첫 말로 돌아와 닫거나, 답을 다시 하다 닫거나, 높은 데서 새로 내려온다.
                let back = form[2] != A && form[2] != Turn && d.yes(0.5);
                let start = if back { one.clone() } else if form[1] == B && d.yes(0.45) {
                    // 같은 답을 하다가 끝만 닫는다.
                    reply.clone()?
                } else {
                    let lift = d.pick(&[(1, 1.0), (2, 2.0), (3, 1.5)]);
                    pen.walk(d, &other, &[from], None, home + lift, None, None)?
                };
                let end = pen.walk(d, &close, &[from], start.last().copied(), home - 1, None, Some(&SHUT))?;
                ([if back { head.clone() } else { other.clone() }, close].concat(), [start, end].concat())
            }
        };
        if !lead.is_empty() {
            // 첫 음까지 걸어 들어간다.
            let to = degs[0];
            let side = if deg(last).is_some_and(|l| l > to) { 1 } else { -1 };
            let m = lead.len() as i32;
            let steps: Vec<i32> = (0..m).map(|i| to + side * (m - i)).collect();
            pen.write(&mut out, from - 32, &lead, &steps)?;
        }
        pen.write(&mut out, from, &beats, &degs)?;
    }
    Some(out)
}

/// 못 부를 것은 버리고(None) 남은 것을 견준다.
fn judge(m: &[Tone], h: &Harmony, v: &Voice, form: &[Role; 4]) -> Option<f32> {
    let leaps: Vec<i32> = m.windows(2).map(|w| w[1].pitch - w[0].pitch).collect();
    let top = m.iter().map(|t| t.pitch).max()?;
    let low = m.iter().map(|t| t.pitch).min()?;
    let last = m[m.len() - 1];
    let bad = leaps.iter().any(|l| matches!(l.abs(), 6 | 10 | 11) || l.abs() > 12)
        || leaps.windows(2).any(|w| w[0].abs() >= 5 && w[1].abs() >= 5 && w[0] * w[1] > 0)
        || leaps.windows(if v.stay > 3.0 { 5 } else { 3 }).any(|w| w.iter().all(|l| *l == 0))
        || !(7..=19).contains(&(top - low))
        // 꼭대기를 맺는 자리에 두면 공중에 뜬 채 끝난다.
        || m.iter().any(|t| t.at >= 112 && t.pitch == top)
        || h.rough(last.at, last.pitch) > 0
        || ![0, 3, 4, 7].contains(&(last.pitch - h.tonic).rem_euclid(12));
    if bad {
        return None;
    }
    let n = leaps.len() as f32;
    let share = |a: i32, b: i32| leaps.iter().filter(|l| (a..=b).contains(&l.abs())).count() as f32 / n;
    let bar = |b: u32| m.iter().filter(|t| t.at / 16 == b).map(|t| (t.at % 16, t.len, t.pitch)).collect::<Vec<_>>();
    let mut s = 0.0;
    // 돌아온 말이 음까지 그대로인가. 화음과 부딪쳐 비킨 음은 여기서 드러난다.
    for (u, role) in form.iter().enumerate().skip(1) {
        if matches!(role, A | Turn) {
            let (one, now) = (bar(0), bar(2 * u as u32));
            s -= 2.5 * one.iter().zip(&now).filter(|(a, b)| a != b).count() as f32;
        }
        if *role == A {
            s -= 1.0 * bar(1).iter().filter(|a| !bar(2 * u as u32 + 1).contains(a)).count() as f32;
        }
    }
    s += 1.5 * near(share(1, 2), 0.5, 0.12);
    s += 1.5 * near(share(0, 0), 0.08 * v.stay, 0.08);
    s += near(share(5, 12), 0.13, 0.06);
    s += 1.5 * near((top - low) as f32, 13.0, 2.5);
    // 첫 마디: 몇 안 되는 음으로 말하되 맴돌지 않는다. 한쪽으로만 가면 음계 연습이다.
    let word: Vec<i32> = bar(0).iter().map(|t| t.2).collect();
    let mut kinds = word.clone();
    kinds.sort();
    kinds.dedup();
    s += 1.5 * near(kinds.len() as f32, (word.len() as f32 * 0.7).clamp(2.0, 4.5), 1.0);
    s += near((kinds[kinds.len() - 1] - kinds[0]) as f32, 7.0, 2.5);
    let turns: Vec<i32> = word.windows(2).map(|w| w[1] - w[0]).filter(|x| *x != 0).collect();
    s += if turns.len() >= 3 && (turns.iter().all(|x| *x > 0) || turns.iter().all(|x| *x < 0)) { -1.5 } else { 0.0 };
    // 음마다 방향을 바꾸면 갈피가 없다.
    let zig = leaps.windows(2).filter(|w| w[0] * w[1] < 0 && w[0].abs() >= 3 && w[1].abs() >= 3).count() as f32 / n;
    s += 2.0 * near(zig, 0.06, 0.06);
    // 꼭대기에는 걸어 오르거나 3도로 닿고, 뒤 절반에 한 번은 있다.
    let climb = m.windows(2).filter(|w| w[1].pitch == top && w[0].pitch != top).map(|w| top - w[0].pitch).max().unwrap_or(0);
    s += if climb > 7 { -1.0 } else { 0.0 };
    s += if m.iter().any(|t| t.at >= 64 && t.pitch == top) { 1.5 } else { -1.0 };
    let strong: Vec<&Tone> = m.iter().filter(|t| t.len >= 3 || t.at % 8 == 0).collect();
    let tense = strong.iter().filter(|t| h.rough(t.at, t.pitch) > 0).count() as f32 / strong.len().max(1) as f32;
    s += 1.5 * near(tense, 0.22, 0.12);
    let roots = strong.iter().filter(|t| (t.pitch - h.slot(t.at).bass).rem_euclid(12) == 0).count() as f32 / strong.len().max(1) as f32;
    s += near(roots, 0.2, 0.15);
    // 맺는 음에는 걸어서 닿는다.
    s += match leaps[leaps.len() - 1] {
        -2 | -1 => 1.5,
        1 | 2 => 1.0,
        0 => 0.0,
        x if x.abs() > 5 => -1.5,
        _ => -0.3,
    };
    Some(s)
}

/// 견준 값이 높은 차례로.
pub(super) fn drafts(d: &mut Dice, v: &Voice, h: &Harmony, want: usize) -> Vec<(f32, Vec<Tone>)> {
    let form = d.pick(FORMS);
    let mut all: Vec<(f32, Vec<Tone>)> = Vec::new();
    for k in 0..12_000 {
        if let Some(m) = attempt(d, v, h, &form)
            && m.len() >= 6
            && let Some(s) = judge(&m, h, v, &form)
        {
            all.push((s, m));
        }
        if all.len() >= want || (k > 4000 && all.len() >= 20) {
            break;
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all
}

pub(super) fn hook(d: &mut Dice, v: &Voice, h: &Harmony) -> Vec<Tone> {
    let mut all = drafts(d, v, h, 300);
    if all.is_empty() {
        // 어느 말도 버티지 못하는 화음. 화음 음만 길게 짚는다.
        return idol::thread(h, (v.low + v.high) / 2, v.low, v.high);
    }
    let n = (all.len() / 20).max(1);
    all.swap_remove(d.below(n)).1
}

/// 앞은 같고 맺는 말이 다른 노래 두 벌. 둘째가 조금 더 높이 오른다.
pub(super) fn pair(d: &mut Dice, v: &Voice, h: &Harmony) -> [Vec<Tone>; 2] {
    let all = drafts(d, v, h, 400);
    if all.is_empty() {
        let m = hook(d, v, h);
        return [m.clone(), m];
    }
    let peak = |m: &[Tone]| m.iter().map(|t| t.pitch).max().unwrap();
    let one = all[d.below((all.len() / 25).max(1))].1.clone();
    let over = one.iter().filter(|t| t.at < 92).map(|t| t.at + t.len).max().unwrap_or(92).max(92);
    let mut two = one.clone();
    let mut best = f32::MIN;
    for (s, m) in &all {
        // 맺는 두 마디와 거기 들어가는 음만 빌린다. 돌아온 첫 말은 두 벌 모두에 남는다.
        let back: Vec<Tone> = m.iter().filter(|t| t.at >= over).copied().collect();
        let Some(first) = back.first() else { continue };
        let mix: Vec<Tone> = one.iter().filter(|t| t.at < 92).chain(&back).copied().collect();
        let gap = mix.windows(2).find(|w| w[1].at == first.at).map_or(9, |w| (w[1].pitch - w[0].pitch).abs());
        let s = s - if gap > 7 || gap == 6 { 5.0 } else { 0.0 } + if (1..=5).contains(&(peak(&back) - peak(&one))) { 4.0 } else { 0.0 };
        if s > best && mix != one {
            (best, two) = (s, mix);
        }
    }
    [one, two]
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
    early: 0.4,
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
    early: 0.35,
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
    early: 0.4,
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
    early: 0.5,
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
    early: 0.45,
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
    early: 0.55,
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
    early: 0.4,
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
    early: 0.3,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_come_back_note_for_note() {
        let mut kept = 0;
        for seed in 0..60 {
            let h = jazz(&mut Dice::new(seed, 1));
            let m = hook(&mut Dice::new(seed, 2), &RUN, &h);
            let bar = |b: u32| m.iter().filter(|t| t.at / 16 == b).map(|t| (t.at % 16, t.len, t.pitch)).collect::<Vec<_>>();
            kept += [2, 4, 6].iter().any(|b| bar(*b) == bar(0)) as u32;
            assert!(m.windows(2).all(|w| w[0].at + w[0].len <= w[1].at), "{seed}");
            assert!(m.iter().all(|t| t.at / 16 == (t.at + t.len - 1) / 16), "{seed}");
            assert!(m.iter().all(|t| (RUN.low..=RUN.high).contains(&t.pitch)));
        }
        assert!(kept >= 45, "{kept}/60");
    }
}
