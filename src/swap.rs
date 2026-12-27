//! 다 만든 곡의 코드 하나를 다른 코드로 바꾼다. 울리던 음을 새 코드로 데려가므로 리듬과 가락의 모양은 남는다.
//!
//! - 함께 울리는 음들(세 음부터)은 차례를 지키며 가장 덜 움직이는 새 코드 음으로 가고, 새로 생긴 음을 하나는 품는다.
//! - 베이스는 하던 구실(근음·3음·5음)을 지킨다.
//! - 가락은 새 코드에도 있는 음이면 그대로 두고, 스쳐 가는 음은 부딪칠 때만 옮긴다.

use crate::harmony::{self, clashes};
use crate::lint;
use crate::rhythm::TICKS;
use crate::score::{BAR, Note, Score};
use crate::theory::{Chord, parse_chord, pitch_name};

/// `lint`가 받아들이는 음역(D1~G7).
const LOW: i32 = 26;
const HIGH: i32 = 103;

pub const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

/// 코드를 바꿀 때 고르는 느낌.
pub const MOODS: [&str; 4] = ["bright", "wistful", "floating", "tense"];

fn pc(p: i32) -> i32 {
    p.rem_euclid(12)
}

/// 새 코드의 어떤 음보다 반음 위라서 부딪치는가.
fn rubs(c: &Chord, p: i32) -> bool {
    !c.has(p) && (c.bass == pc(p - 1) || c.tones.iter().any(|t| pc(p - t) == 1))
}

/// `p`에 가장 가까운, 음이름이 `to`인 음.
fn near(p: i32, to: i32) -> i32 {
    p + (pc(to - p) + 5) % 12 - 5
}

fn nearest(p: i32, all: &[i32]) -> i32 {
    all.iter().map(|t| near(p, *t)).min_by_key(|q| ((q - p).abs(), *q)).unwrap_or(p)
}

/// 함께 울리는 음들을 옮긴다. 낮은 음부터 차례가 뒤집히지 않고, 둘이 한 음으로 모이지 않는다.
fn stack(from: &[i32], a: &Chord, b: &Chord) -> Vec<i32> {
    let fresh: Vec<i32> = b.tones.iter().copied().filter(|t| !a.tones.contains(t)).collect();
    let low = from[0] - 7;
    let all: Vec<i32> = (low..=from[from.len() - 1] + 7).filter(|p| b.tones.contains(&pc(*p))).collect();
    if all.len() < from.len() {
        return from.iter().map(|p| nearest(*p, &b.tones)).collect();
    }
    // best[i][j]: 앞의 i개를 놓되 i번째가 all[j]일 때의 가장 싼 값. 끝 자리가 새 음을 품었는지는 따로 센다.
    let (n, m) = (from.len(), all.len());
    let mut best = vec![vec![[(i32::MAX / 2, usize::MAX); 2]; m]; n];
    for i in 0..n {
        for j in i..m {
            let far = (all[j] - from[i]).abs();
            // 반음으로 붙은 두 음은 피한다.
            let new = usize::from(fresh.is_empty() || fresh.contains(&pc(all[j])));
            if i == 0 {
                best[0][j][new] = (far, usize::MAX);
                continue;
            }
            for k in 0..j {
                let tight = if all[j] - all[k] == 1 { 6 } else { 0 };
                for had in 0..2 {
                    let cost = best[i - 1][k][had].0 + far + tight;
                    let slot = &mut best[i][j][new.max(had)];
                    if cost < slot.0 {
                        *slot = (cost, k * 2 + had);
                    }
                }
            }
        }
    }
    let last = (0..m).flat_map(|j| [(j, 0), (j, 1)]).min_by_key(|(j, h)| best[n - 1][*j][*h].0 + 5 * (1 - *h as i32)).unwrap();
    let (mut j, mut h) = last;
    let mut out = vec![0; n];
    for i in (0..n).rev() {
        out[i] = all[j];
        let back = best[i][j][h].1;
        if i > 0 {
            (j, h) = (back / 2, back % 2);
        }
    }
    out
}

/// 홀로 울리는 음 하나.
fn single(n: &Note, a: &Chord, b: &Chord, scale: &[i32], low: bool) -> i32 {
    let p = n.pitch;
    if low {
        if pc(p) == a.bass {
            return near(p, b.bass);
        }
        if let Some(k) = a.tones.iter().position(|t| *t == pc(p)) {
            return near(p, b.tones[k.min(b.tones.len() - 1)]);
        }
    }
    let short = n.dur < 2 * TICKS;
    if b.has(p) || (!a.has(p) && !rubs(b, p) && (short || scale.contains(&pc(p)))) {
        p
    } else {
        nearest(p, &b.tones)
    }
}

impl Score {
    /// 곡의 조: 으뜸음과 단조인가. 음이 가장 많이 드는 음계를 고르고, 나란한조 둘은 코드의 근음으로 가른다.
    pub fn key(&self) -> (i32, bool) {
        let mut heard = [0.0f64; 12];
        for p in self.parts.iter().filter(|p| p.patch.drum.is_none() && p.layer_of.is_none()) {
            p.notes.iter().for_each(|n| heard[pc(n.pitch) as usize] += n.dur as f64);
        }
        for c in &self.chords {
            c.tones.iter().for_each(|t| heard[pc(*t) as usize] += c.dur as f64);
        }
        let inside = |tonic: i32| MAJOR.iter().map(|x| heard[pc(tonic + x) as usize]).sum::<f64>();
        let major = (0..12).fold(0, |best, t| if inside(t) > inside(best) { t } else { best });
        let minor = (major + 9) % 12;
        let root = |pc: i32| {
            let whole: f64 = self.chords.iter().filter(|c| c.tones.first() == Some(&pc)).map(|c| c.dur as f64).sum();
            whole + if self.chords.first().is_some_and(|c| c.tones.first() == Some(&pc)) { BAR as f64 } else { 0.0 }
        };
        if root(minor) > root(major) { (minor, true) } else { (major, false) }
    }

    pub fn scale(&self) -> Vec<i32> {
        let (tonic, minor) = self.key();
        MAJOR.iter().map(|x| pc(tonic + x + if minor { 3 } else { 0 })).collect()
    }

    /// `swap 5.1: E7` 한 자리를, `swap Dm7: G9sus4` 그 이름의 코드를 모두 바꾼다.
    /// 끝에 `keep lead twin`을 붙이면 그 파트(와 그 겹)의 음은 그대로 두고 나머지가 맞춘다.
    pub(crate) fn swap_line(&mut self, text: &str) -> Result<(), String> {
        let (at, to) = text.split_once(':').ok_or("expected: swap CHORD or BAR.CELL: NEW CHORD")?;
        let (to, kept) = to.split_once(" keep ").unwrap_or((to, ""));
        let mut keep: Vec<usize> = Vec::new();
        for name in kept.split_whitespace() {
            keep.push(self.parts.iter().position(|p| p.name == name).ok_or_else(|| format!("no such part to keep: {name:?}"))?);
        }
        let (at, to) = (at.trim(), parse_chord(to.trim())?);
        let which: Vec<usize> = if at.starts_with(|c: char| c.is_ascii_digit()) {
            let (bar, cell) = at.split_once('.').unwrap_or((at, "1"));
            let num = |x: &str| x.parse::<u32>().ok().filter(|x| *x > 0).ok_or_else(|| format!("cannot read the place: {at:?}"));
            let tick = (num(bar)? - 1).saturating_mul(BAR).saturating_add((num(cell)? - 1).min(15) * TICKS);
            self.chords.iter().position(|c| tick >= c.start && tick < c.start + c.dur).into_iter().collect()
        } else {
            (0..self.chords.len()).filter(|i| self.chords[*i].name == at).collect()
        };
        if which.is_empty() {
            return Err(format!("no such chord to swap: {at:?}"));
        }
        self.swap_keeping(&which, &to, &keep);
        Ok(())
    }

    /// 고른 자리의 코드를 `to`로 바꾸고 그 위의 음을 모두 데려간다.
    pub fn swap(&mut self, which: &[usize], to: &Chord) {
        self.swap_keeping(which, to, &[]);
    }

    /// `swap`과 같지만 `keep`의 파트와 그 겹은 한 음도 옮기지 않는다.
    pub fn swap_keeping(&mut self, which: &[usize], to: &Chord, keep: &[usize]) {
        let held: Vec<bool> = self.parts.iter().enumerate().map(|(i, p)| keep.contains(&i) || p.layer_of.is_some_and(|of| keep.contains(&of))).collect();
        let scale = self.scale();
        let old = self.chords.clone();
        let mut spans: Vec<(u32, u32)> = Vec::new();
        for i in which.iter().copied().filter(|i| *i < old.len()) {
            let c = &mut self.chords[i];
            *c = Chord { start: c.start, dur: c.dur, ..to.clone() };
            spans.push((c.start, c.start + c.dur));
        }
        let new = self.chords.clone();
        let place = |n: &Note| -> Option<usize> {
            let i = old.iter().position(|c| n.start >= c.start && n.start < c.start + c.dur)?;
            // 코드보다 조금 먼저 들어온 음은 뒤 코드의 것이다.
            let c = &old[i];
            let early = c.start + c.dur - n.start <= 2 * TICKS && n.start + n.dur > c.start + c.dur;
            Some(if early && i + 1 < old.len() && old[i + 1].has(n.pitch) { i + 1 } else { i })
        };
        for (_, part) in self.parts.iter_mut().enumerate().filter(|x| x.1.patch.drum.is_none() && !held[x.0]) {
            let shift = 12 * part.patch.oct as i32;
            let notes = &mut part.notes;
            let mut i = 0;
            while i < notes.len() {
                let mut j = i + 1;
                while j < notes.len() && notes[j].start == notes[i].start {
                    j += 1;
                }
                let group = &mut notes[i..j];
                i = j;
                let Some(k) = place(&group[0]).filter(|k| which.contains(k)) else { continue };
                let (a, b) = (&old[k], &new[k]);
                if group.len() > 2 {
                    group.sort_by_key(|n| n.pitch);
                    let from: Vec<i32> = group.iter().map(|n| n.pitch).collect();
                    group.iter_mut().zip(stack(&from, a, b)).for_each(|(n, p)| n.pitch = p);
                } else {
                    for n in group.iter_mut() {
                        n.pitch = single(n, a, b, &scale, n.pitch + shift < 48);
                    }
                    if group.len() == 2 && group[0].pitch == group[1].pitch {
                        let p = group[1].pitch;
                        group[1].pitch = (p + 3..p + 13).find(|q| b.has(*q)).unwrap_or(p + 12);
                    }
                }
            }
        }
        self.settle(&spans, &held);
    }

    /// 옮긴 뒤 다른 파트와 반음으로 부딪치게 된 음을 가까운 코드 음으로 비킨다. 낮은 쪽은 두고 높은 쪽을 옮긴다.
    /// `held`인 파트는 건드리지 않고, 그것과 부딪친 쪽이 비킨다.
    fn settle(&mut self, spans: &[(u32, u32)], held: &[bool]) {
        let inside = |n: &Note| spans.iter().any(|(a, b)| n.start < *b && n.start + n.dur > *a);
        for (_, part) in self.parts.iter_mut().enumerate().filter(|x| x.1.patch.drum.is_none() && !held[x.0]) {
            let shift = 12 * part.patch.oct as i32;
            for n in part.notes.iter_mut().filter(|n| inside(n)) {
                // 옮기다 너무 낮거나 높아진 음은 옥타브를 돌린다.
                while n.pitch + shift < LOW {
                    n.pitch += 12;
                }
                while n.pitch + shift > HIGH {
                    n.pitch -= 12;
                }
            }
        }
        // 구간 밖까지 울리는 음은 거기서도 부딪칠 수 있다.
        let wide: Vec<(u32, u32)> = spans
            .iter()
            .map(|(a, b)| {
                let held = self.parts.iter().flat_map(|p| &p.notes).filter(|n| n.start < *b && n.start + n.dur > *a);
                held.fold((*a, *b), |w, n| (w.0.min(n.start), w.1.max(n.start + n.dur)))
            })
            .collect();
        let near_by = |n: &Note| wide.iter().any(|(a, b)| n.start < *b && n.start + n.dur > *a);
        for turn in 0..9 {
            let mut at: Vec<(usize, usize)> = Vec::new();
            for (p, part) in self.parts.iter().enumerate().filter(|x| x.1.patch.drum.is_none() && x.1.layer_of.is_none()) {
                at.extend(part.notes.iter().enumerate().filter(|x| near_by(x.1)).map(|x| (p, x.0)));
            }
            at.sort_by_key(|(p, k)| self.parts[*p].notes[*k].start);
            let pitch = |s: &Score, (p, k): (usize, usize)| s.parts[p].notes[k].pitch + 12 * s.parts[p].patch.oct as i32;
            let mut wrong: Vec<(usize, usize)> = Vec::new();
            for &(p, k) in &at {
                let n = &self.parts[p].notes[k];
                let real = pitch(self, (p, k));
                let stuck = self.chords.iter().any(|c| {
                    let both = (n.start + n.dur).min(c.start + c.dur).saturating_sub(n.start.max(c.start));
                    both >= 4 * TICKS && rubs(c, real)
                });
                if stuck && inside(n) && !held[p] {
                    wrong.push((p, k));
                }
            }
            let sounds: Vec<_> = at.iter().map(|&(p, k)| lint::sound(&self.parts[p].notes[k], pitch(self, (p, k)))).collect();
            for (i, j) in clashes(&sounds, 2 * TICKS) {
                let ours = |x: (usize, usize)| !held[x.0] && inside(&self.parts[x.0].notes[x.1]);
                match (ours(at[i]), ours(at[j])) {
                    (true, true) => wrong.push(if pitch(self, at[i]) >= pitch(self, at[j]) { at[i] } else { at[j] }),
                    (true, false) => wrong.push(at[i]),
                    (false, true) => wrong.push(at[j]),
                    _ => {}
                }
            }
            if wrong.is_empty() {
                return;
            }
            wrong.sort();
            wrong.dedup();
            for (p, k) in wrong {
                let n = &self.parts[p].notes[k];
                let (start, end, now) = (n.start, n.start + n.dur, n.pitch);
                let shift = 12 * self.parts[p].patch.oct as i32;
                let over: Vec<&Chord> = self.chords.iter().filter(|c| c.start < end && c.start + c.dur > start).collect();
                let Some(first) = over.first() else { continue };
                let taken: Vec<i32> = self.parts[p].notes.iter().filter(|m| m.start == start && m.pitch != now).map(|m| m.pitch).collect();
                let others: Vec<(i32, u32)> = at
                    .iter()
                    .filter(|x| **x != (p, k))
                    .map(|&x| (pitch(self, x), &self.parts[x.0].notes[x.1]))
                    .map(|(q, m)| (q, (m.start + m.dur).min(end).saturating_sub(m.start.max(start))))
                    .filter(|x| x.1 >= 2 * TICKS)
                    .collect();
                // 다른 파트와 부딪치지 않는 것이 먼저, 걸친 코드에 많이 드는 것이 다음, 덜 움직이는 것이 끝이다.
                let cost = |q: i32| {
                    let hits = others.iter().filter(|o| harmony::rubs(o.0.max(0) as u32, (q + shift).max(0) as u32)).count() as i32;
                    let out = over.iter().filter(|c| !c.tones.contains(&pc(q))).count() as i32;
                    40 * hits + 9 * out + if q == now { 30 } else { (q - now).abs() }
                };
                let q = (now - 7..=now + 7).filter(|q| first.tones.contains(&pc(*q)) && !taken.contains(q)).min_by_key(|q| (cost(*q), *q));
                let edge = first.start + first.dur;
                let n = &mut self.parts[p].notes[k];
                n.pitch = q.unwrap_or(now);
                // 다음 코드까지 끌면 거기서 부딪치거나, 그래도 다른 음과 붙으면 짧게 뗀다.
                if over.len() > 1 && edge > start && edge < end && over.iter().any(|c| rubs(c, n.pitch)) {
                    n.dur = edge - start;
                }
                if turn > 2 && others.iter().any(|o| harmony::rubs(o.0.max(0) as u32, (n.pitch + shift).max(0) as u32)) {
                    n.dur = n.dur.min(2 * TICKS - 1);
                }
            }
            for i in 0..self.parts.len() {
                if let Some(of) = self.parts[i].layer_of {
                    let moved: Vec<(u32, i32, u32)> = self.parts[of].notes.iter().map(|n| (n.start, n.pitch, n.dur)).collect();
                    if moved.len() == self.parts[i].notes.len() {
                        self.parts[i].notes.iter_mut().zip(moved).for_each(|(n, m)| (n.start, n.pitch, n.dur) = m);
                    }
                }
            }
        }
    }

    /// 이 자리에 어울리는 다른 코드들과 그 느낌. 느낌마다 둘까지, 조 안의 것부터.
    pub fn offers(&self, i: usize) -> Vec<(&'static str, Chord)> {
        let Some(now) = self.chords.get(i) else { return Vec::new() };
        let root = now.tones[0];
        let minor = now.tones.contains(&pc(root + 3));
        let next = (1..self.chords.len()).map(|k| &self.chords[(i + k) % self.chords.len()]).find(|c| c.name != now.name).map_or(root, |c| c.tones[0]);
        let ideas: [&[(i32, &str)]; 4] = [
            if minor { &[(3, "add9"), (8, "maj7"), (3, "maj7")] } else { &[(0, "add9"), (0, "maj7"), (5, "add9"), (0, "6"), (7, "add9")] },
            if minor { &[(0, "m9"), (5, "m7"), (0, "madd9"), (0, "m6")] } else { &[(9, "m7"), (4, "m7"), (0, "m6"), (9, "m9")] },
            if minor { &[(0, "sus2"), (0, "m11"), (0, "7sus4")] } else { &[(0, "sus2"), (0, "9sus4"), (0, "maj7#11"), (0, "sus4")] },
            &[],
        ];
        let lead: [(i32, &str); 4] = [(7, "7"), (7, "7b9"), (1, "7"), (11, "dim7")];
        let scale = self.scale();
        let mut out: Vec<(&'static str, Chord)> = Vec::new();
        for (m, mood) in MOODS.iter().enumerate() {
            let from: Vec<(i32, &str)> = if m == 3 { lead.iter().map(|(s, k)| (next + s, *k)).collect() } else { ideas[m].iter().map(|(s, k)| (root + s, *k)).collect() };
            let mut some: Vec<Chord> = from.iter().filter_map(|(r, k)| parse_chord(&format!("{}{k}", pitch_name(60 + pc(*r)).trim_end_matches('4'))).ok()).collect();
            some.sort_by_key(|c| c.tones.iter().filter(|t| !scale.contains(t)).count());
            let mut n = 0;
            for c in some {
                let same = |x: &Chord| x.tones.len() == c.tones.len() && c.tones.iter().all(|t| x.tones.contains(t));
                if n < 2 && !same(now) && !out.iter().any(|o| same(&o.1)) {
                    out.push((mood, c));
                    n += 1;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(tail: &str) -> Score {
        let head = "inst keys: supersaw\ninst bass: supersaw\ninst lead: supersaw\n[x 4]\nchords: C | Am | F | G\n";
        let body = "keys: [C4 E4 G4]:16 | [C4 E4 A4]:16 | [C4 F4 A4]:16 | [B3 D4 G4]:16\nbass: C2:8 G2:8 | A1:16 | F1:16 | G1:16\nlead: E5:8 D5:1 C5:7 | C5:16 | A4:16 | D5:16\nplay x\n";
        Score::parse(&format!("{head}{body}{tail}")).unwrap()
    }

    fn pitches(s: &Score, part: usize, bar: u32) -> Vec<i32> {
        s.parts[part].notes.iter().filter(|n| n.start / BAR == bar).map(|n| n.pitch).collect()
    }

    #[test]
    fn a_kept_part_does_not_move_and_the_others_make_room() {
        for to in ["Cm7", "Cm7b5", "Ab maj7", "Dbmaj7", "E7"] {
            let to = to.replace(' ', "");
            let (a, b) = (song(""), song(&format!("swap C: {to} keep lead\n")));
            assert_eq!((0..4).map(|k| pitches(&a, 2, k)).collect::<Vec<_>>(), (0..4).map(|k| pitches(&b, 2, k)).collect::<Vec<_>>());
            assert_ne!(pitches(&a, 0, 0), pitches(&b, 0, 0), "{to}");
        }
        let bad = "inst keys: supersaw\n[x 1]\nchords: C\nkeys: *:16\nplay x\nswap C: Am keep nobody\n";
        assert!(Score::parse(bad).is_err());
    }

    #[test]
    fn a_swap_carries_every_part_and_leaves_the_rest() {
        let (a, b) = (song(""), song("swap 1.1: Cm7\n"));
        assert_eq!(b.chords[0].name, "Cm7");
        let keys = pitches(&b, 0, 0);
        assert!(keys.iter().all(|p| b.chords[0].tones.contains(&pc(*p))) && keys.iter().any(|p| [3, 10].contains(&pc(*p))), "{keys:?}");
        assert_eq!(pitches(&b, 1, 0), [36, 43]);
        assert_eq!(pitches(&b, 2, 0), [75, 74, 72]);
        for bar in 1..4 {
            for part in 0..3 {
                assert_eq!(pitches(&a, part, bar), pitches(&b, part, bar));
            }
        }
    }

    #[test]
    fn a_color_is_heard_even_if_the_old_notes_would_fit() {
        let s = song("swap C: C7\n");
        assert!(pitches(&s, 0, 0).iter().any(|p| pc(*p) == 10), "{:?}", pitches(&s, 0, 0));
        assert_eq!(pitches(&song("swap Am: E7/G#\n"), 1, 1), [32]);
        for bad in ["swap Dm: C", "swap 9.1: C", "swap C", "swap C: H", "swap 0.1: C"] {
            assert!(Score::parse(&format!("inst a: supersaw\n[x 1]\nchords: C\na: C4:16\nplay x\n{bad}")).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_key_is_found() {
        assert_eq!(song("").key(), (0, false));
        assert_eq!(song("").scale(), MAJOR);
    }

    #[test]
    fn stacks_keep_their_order() {
        for from in ["C", "Am7", "Fmaj9", "G7"] {
            for to in ["Dm7", "E7b9", "Bdim7", "Fsus2", "C5", "Ab"] {
                let (a, b) = (parse_chord(from).unwrap(), parse_chord(to).unwrap());
                for center in [52, 60, 67] {
                    let v = a.voicing(center, false, &[]);
                    let w = stack(&v, &a, &b);
                    assert_eq!(v.len(), w.len());
                    assert!(w.windows(2).all(|x| x[0] < x[1]), "{from}->{to} {v:?} {w:?}");
                    assert!(w.iter().all(|p| b.tones.contains(&pc(*p))));
                }
            }
        }
    }
}
