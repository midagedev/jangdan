//! 손잡이의 움직임. 사람이 돌린 것을 적어 두었다가 그 자리에 오면 그대로 다시 돌린다.
//!
//! `move lead.lp: 5.1=400 5.9=2000 7.1=-`  5마디 1칸에서 400, 9칸까지 2000으로, 7마디에서 놓는다.
//! `mix.`는 전체의 손잡이다. 첫 점 앞은 악보의 값이고, 마지막 점은 놓지 않으면 끝까지 간다.

use crate::live::KNOBS;
use crate::math::{exp2, log2};
use crate::score::{BAR, MIX, Score, is_pitch};
use crate::rhythm::TICKS;

/// 적는 자리의 단위(틱).
const GRID: u32 = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    /// 없으면 전체(`mix.`).
    pub part: Option<usize>,
    pub key: String,
    /// (자리, 값). 값이 없으면 놓은 것이다. 한 자리에 둘이면 뛴다.
    pub points: Vec<(u32, Option<f32>)>,
}

impl Move {
    /// 이 자리의 값. 쥐고 있지 않으면 없다.
    pub fn at(&self, tick: f64) -> Option<f32> {
        let next = self.points.partition_point(|p| p.0 as f64 <= tick);
        let (from, a) = *self.points.get(next.checked_sub(1)?)?;
        let a = a?;
        let Some((to, Some(b))) = self.points.get(next).copied() else { return Some(a) };
        if self.key == "rep" {
            return Some(a);
        }
        let x = ((tick - from as f64) / (to - from) as f64) as f32;
        Some(if is_pitch(&self.key) && a > 0.0 && b > 0.0 { a * exp2(x * log2((b / a) as f64) as f32) } else { a + (b - a) * x })
    }

    /// 새로 돌린 것을 끼운다. 그 사이의 옛 점은 지우고, 뒤에 적힌 움직임이 있으면 거기로 돌아간다.
    fn weave(&mut self, take: &Take, end: u32, free: bool, still: bool) {
        let end = end.max(take.first);
        let (before, after) = (self.at(take.first as f64 - 0.5), self.at(end as f64));
        let later = self.points.iter().position(|p| p.0 > end);
        let mut all: Vec<(u32, Option<f32>)> = self.points.iter().copied().filter(|p| p.0 < take.first).collect();
        if !all.is_empty() {
            all.push((take.first, before));
        }
        all.extend(take.points.iter().map(|p| (p.0, Some(p.1))));
        let last = take.points.last().map(|p| p.1);
        match later.map(|k| self.points[k].0) {
            Some(to) if still => {
                // 멈춘 채 고른 값은 다음 움직임이 시작될 때까지 간다.
                all.push((to, last));
            }
            Some(_) => all.push((end, after)),
            None if free => all.push((end, None)),
            None => {}
        }
        if let Some(k) = later {
            all.extend_from_slice(&self.points[k..]);
        }
        self.points = all;
    }
}

/// 지금 돌리고 있는 손.
pub struct Take {
    pub part: i32,
    pub knob: usize,
    first: u32,
    /// 마지막으로 소리 난 자리와, 손이 멈춘 뒤 지난 블록.
    pub now: f64,
    pub quiet: u32,
    still: bool,
    points: Vec<(u32, f32)>,
    /// 아직 남길지 정하지 않은 점.
    wait: Vec<(u32, f32)>,
    pitch: bool,
    fine: f32,
}

fn grid(tick: f64) -> u32 {
    (tick.max(0.0) / GRID as f64 + 0.5) as u32 * GRID
}

impl Take {
    pub fn new(part: i32, knob: usize, key: &str, tick: f64, playing: bool, whole: bool) -> Take {
        let first = if whole { 0 } else { grid(tick) };
        let fine = if matches!(key, "vol" | "gain") { 0.4 } else { 0.025 };
        Take { part, knob, first, now: tick, quiet: 0, still: !playing, points: Vec::new(), wait: Vec::new(), pitch: is_pitch(key), fine }
    }

    /// 곧은 줄로 이어지는 점은 버린다.
    pub fn push(&mut self, tick: f64, v: f32) {
        self.quiet = 0;
        let t = if self.still { self.first } else { grid(tick).max(self.first) };
        let new = (t, v);
        if self.points.is_empty() || self.still {
            self.points.clear();
            self.points.push(new);
            return;
        }
        let hold = self.wait.last().copied().unwrap_or(self.points[self.points.len() - 1]);
        if t == hold.0 {
            match self.wait.last_mut() {
                Some(w) => *w = new,
                None => self.points.last_mut().into_iter().for_each(|p| *p = new),
            }
            return;
        }
        let from = self.points[self.points.len() - 1];
        let ear = |x: f32| if self.pitch { log2(x.max(1.0) as f64) as f32 * 0.4 } else { x };
        let bent = |p: &(u32, f32)| {
            let x = (p.0 - from.0) as f32 / (t - from.0) as f32;
            (ear(p.1) - (ear(from.1) + (ear(v) - ear(from.1)) * x)).abs() > self.fine
        };
        if self.wait.len() >= 256 || self.wait.iter().any(bent) {
            self.points.push(hold);
            self.wait.clear();
        }
        self.wait.push(new);
    }

    pub fn value(&self) -> f32 {
        self.wait.last().or(self.points.last()).map_or(0.0, |p| p.1)
    }

    /// 손을 뗐다. `free`면 놓은 것이고, 아니면 그 값에 둔다.
    pub fn end(mut self, score: &mut Score, free: bool) {
        self.points.extend(self.wait.pop());
        let key = if self.part < 0 { MIX[self.knob].0 } else { KNOBS[self.knob] };
        let part = (self.part >= 0).then_some(self.part as usize);
        let k = score.moves.iter().position(|m| m.part == part && m.key == key).unwrap_or_else(|| {
            score.moves.push(Move { part, key: key.to_string(), points: Vec::new() });
            score.moves.len() - 1
        });
        let end = if self.still { self.first } else { grid(self.now) };
        // 멈춘 채 고친 값이 하나뿐이면 새 값으로 갈아 끼운다.
        if self.still && score.moves[k].points.len() <= 1 {
            score.moves[k].points = self.points.iter().map(|p| (0, Some(p.1))).collect();
        } else {
            let still = self.still;
            score.moves[k].weave(&self, end, free, still);
        }
    }
}

impl Score {
    /// `lead.lp: 5.1=400 5.3+120=-`
    pub(crate) fn move_line(&mut self, text: &str) -> Result<(), String> {
        let (head, body) = text.split_once(':').ok_or("expected: move PART.KNOB: BAR.CELL=VALUE")?;
        let (who, key) = head.trim().split_once('.').ok_or("expected: move PART.KNOB: BAR.CELL=VALUE")?;
        let part = if who == "mix" { None } else { Some(self.parts.iter().position(|p| p.name == who).ok_or_else(|| format!("unknown instrument {who:?}"))?) };
        let known = if part.is_none() { MIX.iter().any(|m| m.0 == key) } else { KNOBS.contains(&key) };
        if !known {
            return Err(format!("{key:?} cannot be moved"));
        }
        let mut points: Vec<(u32, Option<f32>)> = Vec::new();
        for word in body.split_whitespace() {
            let wrong = || format!("cannot read move: {word:?}");
            let (spot, v) = word.split_once('=').ok_or_else(wrong)?;
            let (spot, more) = spot.split_once('+').unwrap_or((spot, "0"));
            let (bar, cell) = spot.split_once('.').ok_or_else(wrong)?;
            let num = |x: &str, low: u32, high: u32| x.parse::<u32>().ok().filter(|n| *n >= low && *n <= high).ok_or_else(wrong);
            let at = (num(bar, 1, 4000)? - 1) * BAR + (num(cell, 1, 16)? - 1) * TICKS + num(more, 0, TICKS - 1)?;
            let v = if v == "-" { None } else { Some(v.parse::<f32>().ok().filter(|v| v.is_finite() && v.abs() <= 20000.0).ok_or_else(wrong)?) };
            if points.last().is_some_and(|p| p.0 > at) {
                return Err(format!("moves must go forward: {word:?}"));
            }
            points.push((at, v));
        }
        self.moves.retain(|m| m.part != part || m.key != key);
        if !points.is_empty() {
            self.moves.push(Move { part, key: key.to_string(), points });
        }
        Ok(())
    }

    /// 적힌 움직임을 악보의 줄로.
    pub fn moves_text(&self) -> String {
        let mut out = String::new();
        for m in &self.moves {
            let who = m.part.map_or("mix", |p| self.parts[p].name.as_str());
            out.push_str(&format!("move {who}.{}:", m.key));
            for (at, v) in &m.points {
                let more = at % TICKS;
                out.push_str(&format!(" {}.{}", at / BAR + 1, at % BAR / TICKS + 1));
                if more > 0 {
                    out.push_str(&format!("+{more}"));
                }
                match v {
                    None => out.push_str("=-"),
                    Some(v) if v.abs() >= 100.0 => out.push_str(&format!("={v:.0}")),
                    Some(v) => {
                        let s = format!("{v:.3}");
                        out.push_str(&format!("={}", s.trim_end_matches('0').trim_end_matches('.')));
                    }
                }
            }
            out.push('\n');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(tail: &str) -> Result<Score, String> {
        Score::parse(&format!("inst a: supersaw\ninst b: kick\n[x 8]\nchords: C | F | G | C | C | F | G | C\na: C4:16 | % | % | % | % | % | % | %\nplay x\n{tail}"))
    }

    #[test]
    fn written_moves_play_and_print_back() {
        let line = "move a.lp: 2.1=400 3.1=1600 4.1=-\nmove mix.vol: 1.1=-6\nmove mix.rep: 5.1=4 6.1+30=-\n";
        let s = song(line).unwrap();
        assert_eq!(s.moves_text(), line);
        let at = |bar: f64| s.moves[0].at(bar * BAR as f64);
        assert_eq!((at(0.9), at(1.0), at(3.0)), (None, Some(400.0), None));
        assert!((at(1.5).unwrap() - 800.0).abs() < 1.0 && at(2.9) == Some(1600.0));
        assert_eq!((s.moves[1].at(0.0), s.moves[2].at(4.9 * BAR as f64)), (Some(-6.0), Some(4.0)));
        for bad in ["move a.zzz: 1.1=1", "move c.lp: 1.1=1", "move a.lp: 2.1=1 1.1=2", "move a.lp: 1.17=1", "move a.lp: 1.1=nan", "move a.lp 1.1=1", "mute c"] {
            assert!(song(bad).is_err(), "{bad}");
        }
    }

    fn turn(s: &mut Score, from: u32, to: u32, v: impl Fn(f32) -> f32, free: bool) {
        let mut t = Take::new(0, 2, "lp", from as f64, true, false);
        for k in (from..=to).step_by(31) {
            t.now = k as f64;
            t.push(k as f64, v((k - from) as f32 / (to - from) as f32));
        }
        t.now = to as f64;
        t.end(s, free);
    }

    #[test]
    fn a_turned_knob_is_kept_with_few_points() {
        let mut s = song("").unwrap();
        turn(&mut s, BAR, 3 * BAR, |x| 400.0 * exp2(3.0 * x), false);
        assert!(s.moves[0].points.len() <= 3, "{:?}", s.moves[0].points);
        let at = |s: &Score, bar: f64| s.moves[0].at(bar * BAR as f64);
        assert!((at(&s, 2.0).unwrap() - 1131.0).abs() < 40.0, "{:?}", at(&s, 2.0));
        assert_eq!(at(&s, 0.5), None);
        assert!((at(&s, 7.0).unwrap() - 3200.0).abs() < 60.0);
        // 앞에서 다시 돌려도 뒤에 적힌 것은 그대로다.
        let was = at(&s, 2.5);
        turn(&mut s, BAR + 960, BAR + 1920, |_| 5000.0, true);
        assert!(at(&s, 1.3) == Some(5000.0) && (at(&s, 2.5).unwrap() - was.unwrap()).abs() < 0.1);
        // 뒤에서 놓으면 악보로 돌아간다.
        turn(&mut s, 5 * BAR, 6 * BAR, |x| if x < 0.5 { 300.0 } else { 9000.0 }, true);
        assert_eq!((at(&s, 5.2), at(&s, 6.1)), (Some(300.0), None));
        let back = song(&s.moves_text()).unwrap();
        for k in 0..320 {
            let t = k as f64 * 96.0;
            let (a, b) = (s.moves[0].at(t), back.moves[0].at(t));
            assert!(a.is_some() == b.is_some() && (a.unwrap_or(0.0) - b.unwrap_or(0.0)).abs() <= 1.0 + a.unwrap_or(0.0) * 0.01, "{t} {a:?} {b:?}");
        }
    }
}
