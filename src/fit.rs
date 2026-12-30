//! 곡을 영상 길이에 맞춘다. 악보 끝의 `fit 30 drop=8 bed` 한 줄이 하는 일이다: 30초에 끝나고, 8초에 떨어지고, 가락은 뺀다.
//!
//! 다 펼친 음에서 마디를 골라 다시 이어 붙인다. 글로 적힌 곡과 `edit`는 그대로라서 그 줄만 지우면 온전한 곡으로 돌아간다.
//! 떨어지는 자리는 마디의 첫 박이고, 초를 맞추려고 빠르기를 조금 옮긴다. 끝은 으뜸화음 하나를 울려 맺는다.
//!
//! `drop=10,24`처럼 여럿을 적으면 마지막이 큰 드롭(곡의 꼭대기)이고 앞의 것은 작은 드롭이다. 사이마다 물러났다 돌아오고, 드롭 앞에서 숨을 멈춘다.
//! 큰 드롭은 그 초에 정확히, 작은 드롭은 가장 가까운 마디(0.25초 안)에 떨어진다.

use crate::rhythm::TICKS;
use crate::score::{BAR, Note, Ride, Score, Section};
use crate::theory::Chord;

#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub seconds: Option<f64>,
    /// 떨어지는 초들, 이른 차례로. 마지막이 가장 크다.
    pub drops: Vec<f64>,
    /// 말소리 밑에 깔 것: 가락을 빼고 조용히.
    pub bed: bool,
}

/// 빠르기를 옮겨도 되는 만큼.
const BEND: f64 = 0.1;
/// 작은 드롭이 적은 초에서 벗어나도 되는 만큼.
const NEAR: f64 = 0.25;

impl Fit {
    pub fn parse(text: &str) -> Result<Fit, String> {
        let mut f = Fit { seconds: None, drops: Vec::new(), bed: false };
        for w in text.split_whitespace() {
            let seconds = |t: &str| t.parse::<f64>().ok().filter(|v| (0.5..=600.0).contains(v)).ok_or_else(|| format!("fit: seconds must be 0.5-600: {t:?}"));
            if w == "bed" {
                f.bed = true;
            } else if let Some(t) = w.strip_prefix("drop=") {
                f.drops = t.split(',').map(seconds).collect::<Result<_, _>>()?;
                if f.drops.windows(2).any(|w| w[1] - w[0] < 3.0) {
                    return Err("fit: write the drops in order, at least 3 seconds apart, such as: fit 48 drop=10,24".to_string());
                }
            } else {
                f.seconds = Some(seconds(w)?);
            }
        }
        match (f.seconds, f.drops.last()) {
            (None, None) if !f.bed => Err("expected: fit SECONDS [drop=SECONDS[,SECONDS]] [bed]".to_string()),
            (None, Some(_)) => Err("fit: drop= needs the length too, such as: fit 30 drop=8".to_string()),
            (Some(s), _) if s < 6.0 => Err("fit: the shortest length is 6 seconds".to_string()),
            (Some(s), Some(d)) if *d > s - 4.0 => Err("fit: the drop needs at least 4 seconds after it".to_string()),
            _ => Ok(f),
        }
    }
}

/// 구간 이름에서 차례를 뗀다: `3-drop`은 `drop`.
fn base(name: &str) -> &str {
    name.split_once('-').filter(|x| x.0.chars().all(|c| c.is_ascii_digit())).map_or(name, |x| x.1)
}

/// 처음으로 크게 떨어지는 마디.
pub fn drop_of(score: &Score) -> usize {
    let first = |names: &[&str]| score.sections.iter().find(|s| s.start >= 3 && names.iter().any(|n| base(&s.name).starts_with(n))).map(|s| s.start);
    first(&["drop", "peak", "chorus", "sabi", "tune", "show"]).or_else(|| first(&["hook", "again", "groove", "one"])).or_else(|| score.sections.iter().map(|s| s.start).find(|s| *s >= 3)).unwrap_or(0)
}

/// 말하는 악기인가. `bed`가 뺀다.
fn speaks(score: &Score, i: usize) -> bool {
    let p = &score.parts[i];
    p.patch.front > 0.0 || ["lead", "song", "voice", "one", "twin", "second", "reply", "high"].contains(&p.name.as_str()) || p.layer_of.is_some_and(|of| speaks(score, of))
}

/// 네 마디 토막마다 킥이 넉넉히 치는가. 킥이 없는 곡은 모두 그렇다고 본다.
fn beats(score: &Score, from: usize, to: usize) -> Vec<bool> {
    let hits: Vec<usize> = (from..to)
        .step_by(4)
        .map(|b| {
            let (a, z) = (b as u32 * BAR, (b as u32 + 4) * BAR);
            score.parts.iter().filter(|p| p.patch.drum.is_some() && (p.name.starts_with("kick") || p.name.starts_with("stomp"))).map(|p| p.notes.iter().filter(|n| n.start >= a && n.start < z).count()).sum()
        })
        .collect();
    let most = hits.iter().copied().max().unwrap_or(0);
    hits.iter().map(|h| h * 2 >= most).collect()
}

/// 드롭부터 `want`마디: 앞에서 `p`토막, 끝에서 나머지. 쉼은 온전히 들어가 다시 떨어질 때만 넣는다.
fn body(score: &Score, from: usize, to: usize, want: usize) -> Vec<usize> {
    let on = beats(score, from, to);
    let (have, need) = (on.len(), want / 4);
    let mut blocks: Vec<usize> = Vec::new();
    if need > have {
        // 곡보다 긴 영상: 달리는 토막을 되풀이한 뒤 온전한 뒷부분으로 맺는다.
        let run: Vec<usize> = (0..have).take_while(|k| on[*k]).collect();
        let run = if run.is_empty() { (0..have).collect() } else { run };
        blocks.extend(run.iter().cycle().take(need - have));
        blocks.extend(0..have);
    } else {
        let mut best = (i32::MAX, 0);
        for p in 1..=need {
            let list: Vec<usize> = (0..p).chain(have - (need - p)..have).collect();
            let mut cost = if need == have { 0 } else { 1 };
            for (i, k) in list.iter().enumerate() {
                if on[*k] {
                    continue;
                }
                let joined = i > 0 && list[i - 1] + 1 == *k && list.get(i + 1) == Some(&(k + 1));
                cost += if joined { if need < 6 { 3 } else { 0 } } else { 6 };
            }
            // 끝은 곡의 꼭대기이기를 바라고, 앞은 드롭을 두 토막쯤 들려주고 싶다.
            cost += 2 * (list[need - 1] + 1 != have) as i32 + (p == 1 && need > 2) as i32;
            if cost < best.0 {
                best = (cost, p);
            }
        }
        blocks.extend((0..best.1).chain(have - (need - best.1)..have));
    }
    let mut bars: Vec<usize> = blocks.iter().flat_map(|k| (0..4).map(move |i| (from + 4 * k + i).min(to - 1))).collect();
    // 넷으로 안 떨어지는 만큼은 끝을 한 번 더 말한다.
    let odd = want % 4;
    let tag: Vec<usize> = if bars.is_empty() { (from..from + odd).map(|b| b.min(to - 1)).collect() } else { bars[bars.len() - odd..].to_vec() };
    bars.extend(tag);
    bars
}

/// 마지막으로 크게 떨어지는 마디: 드롭 뒤에서 꼭대기라 부르는 마지막 구간의 첫머리. 없으면 드롭 자리.
fn peak_of(score: &Score, from: usize) -> usize {
    let s = &score.sections;
    let tops = ["peak", "drop", "chorus", "sabi", "show", "hook"];
    let starts = |i: &usize| s[*i].start >= from && tops.iter().any(|t| base(&s[*i].name).starts_with(t)) && (*i == 0 || base(&s[*i - 1].name) != base(&s[*i].name));
    (0..s.len()).rev().find(starts).map_or(from, |i| s[i].start)
}

/// `at` 바로 앞에서 킥이 쉬는 마디들, 많아야 여덟. 없으면 앞의 네 마디를 그냥 쓴다.
fn calm(score: &Score, at: usize) -> (usize, usize) {
    let kicks = |b: usize| {
        let (a, z) = (b as u32 * BAR, (b as u32 + 1) * BAR);
        score.parts.iter().any(|p| p.patch.drum.is_some() && (p.name.starts_with("kick") || p.name.starts_with("stomp")) && p.notes.iter().any(|n| n.start >= a && n.start < z))
    };
    let mut a = at;
    while a > 0 && at - a < 8 && !kicks(a - 1) {
        a -= 1;
    }
    (if a == at { at.saturating_sub(4) } else { a }, at)
}

/// 드롭 하나가 맡은 `n`마디가 하는 일: 치는 마디는 참, 물러난 마디는 거짓.
/// 돌아오는 자리는 넷의 배수라 화음이 처음부터 다시 돈다. `more`면 뒤에 드롭이 또 있어 마지막 마디를 비운다.
fn waves(n: usize, more: bool) -> Vec<bool> {
    let mut on = vec![true; n];
    let hold = if more { 1 } else { 0 };
    if more && n > 1 {
        on[n - 1] = false;
    }
    let first = if more { 4 } else { 8 };
    if n >= first + 2 + hold {
        // 마지막으로 돌아오는 자리. 긴 대목은 그 앞에서도 열여섯 마디마다 한 번씩 물러난다.
        let mut back = (n - 2 - hold) / 4 * 4;
        loop {
            on[back - 2] = false;
            on[back - 1] = false;
            if back < 16 + first {
                break;
            }
            back -= 16;
        }
    } else if more && n % 4 == 0 {
        on[n - 2] = false;
    }
    on
}

/// 드롭이 여럿인 영상의 마디들. `at`은 드롭마다의 마디 자리, `end`는 끝 화음의 자리.
fn arc(score: &Score, from: usize, to: usize, at: &[usize], end: usize) -> Vec<usize> {
    let big = peak_of(score, from);
    let quiet = [calm(score, from), calm(score, big)];
    let mut bars = Vec::new();
    for (i, a) in at.iter().enumerate() {
        let more = i + 1 < at.len();
        let (home, stop) = if more { (from, if big > from { big } else { to }) } else { (big, to) };
        // 작은 드롭은 그 드롭의 구간들을, 큰 드롭은 꼭대기를 돈다. 쉬는 마디가 나오기 전까지만.
        let run = beats(score, home, stop).iter().take_while(|x| **x).count().max(1) * 4;
        let run = run.min(stop - home);
        let n = if more { at[i + 1] } else { end } - a;
        for (k, on) in waves(n, more).into_iter().enumerate() {
            if on {
                bars.push(home + k % run);
                continue;
            }
            // 숨은 드롭 바로 앞의 마디, 물러난 곳은 화음의 차례가 같은 마디에서 가져온다.
            let (qa, qz) = quiet[if big > from { 1 } else { 0 }];
            let left = if more && k + 1 == n { 1 } else { 4 - k % 4 };
            bars.push(if qz - qa >= left { qz - left } else { qz.max(1) - 1 });
        }
    }
    bars
}

/// 드롭 바로 앞 한 박의 숨: 치던 것은 멈추고 울림과 부푸는 소리만 남는다.
fn breath(score: &mut Score, drop: u32) {
    let hush = drop - BAR / 4;
    for p in score.parts.iter_mut().filter(|p| !["riser", "swell", "air", "dust"].contains(&p.name.as_str())) {
        p.notes.retain(|n| n.start < hush || n.start >= drop);
        for n in p.notes.iter_mut().filter(|n| n.start < hush && n.start + n.dur > hush) {
            n.dur = hush - n.start;
        }
    }
}

/// 곡이 돌아갈 화음: 화음들을 가장 많이 담는 음계의 으뜸화음.
fn home(score: &Score) -> Option<&Chord> {
    let best = (0..12).max_by_key(|t| {
        let scale = [0, 2, 4, 5, 7, 9, 11];
        score.chords.iter().map(|c| c.dur as i64 / TICKS as i64 * c.tones.iter().filter(|x| scale.contains(&(*x - t).rem_euclid(12))).count() as i64).sum::<i64>()
    })?;
    let of = |root: i32, third: i32| score.chords.iter().filter(move |c| c.start % BAR == 0 && c.dur >= BAR / 2 && c.bass.rem_euclid(12) == root && c.has(root + third));
    let time = |root: i32, third: i32| of(root, third).map(|c| c.dur).sum::<u32>();
    let (major, minor) = ((best, 4), ((best + 9) % 12, 3));
    let pick = if time(major.0, major.1) >= time(minor.0, minor.1) { major } else { minor };
    of(pick.0, pick.1).last()
}

/// 한 마디를 치고 울리는 끝: 그 마디의 화음 악기들이 처음 짚은 소리를 첫 박으로 모은다.
fn last_bar(score: &Score, bar: usize, at: u32, ring: u32) -> Vec<Vec<Note>> {
    let (a, z) = (bar as u32 * BAR, (bar as u32 + 1) * BAR);
    let hit = |i: usize| -> Vec<Note> {
        let p = &score.parts[i];
        let drum = p.patch.drum.is_some();
        if speaks(score, i) || (drum && !["kick", "crash", "fall", "fill"].iter().any(|n| p.name.starts_with(n))) || p.name == "air" || p.name == "dust" {
            return Vec::new();
        }
        let Some(first) = p.notes.iter().filter(|n| n.start >= a && n.start < z).map(|n| n.start).min() else { return Vec::new() };
        p.notes.iter().filter(|n| n.start == first).map(|n| Note { start: at, dur: if drum { n.dur } else { ring }, slur: false, wob: 0.0, vel: n.vel.max(0.7), ..n.clone() }).collect()
    };
    (0..score.parts.len()).map(hit).collect()
}

/// `ride`를 `a..z`에서 잘라 `to`로 옮긴다.
fn cut(r: &Ride, a: u32, z: u32, to: u32) -> Option<Ride> {
    let (s, e) = (r.start.max(a), r.end.min(z));
    if s >= e || r.points.is_empty() {
        return None;
    }
    let mut points = vec![(s - a + to, r.at(s as f64), r.points.iter().rev().find(|p| p.0 <= s).is_some_and(|p| p.2))];
    points.extend(r.points.iter().filter(|p| p.0 > s && p.0 < e).map(|p| (p.0 - a + to, p.1, p.2)));
    // 잘린 자리까지 미끄러지던 값은 거기서 멈춘다.
    if e < r.end && points.last().is_some_and(|p| !p.2) {
        points.push((e - a + to - 1, r.at(e as f64 - 1.0), true));
    }
    Some(Ride { key: r.key.clone(), start: s - a + to, end: e - a + to, points })
}

/// 이 빠르기에서 `s`초에 가장 가까운 마디의 첫 박.
fn nearest(s: f64, tempo: f64) -> f64 {
    (s * tempo / 240.0).round().max(1.0) * 240.0 / tempo
}

pub fn fit(score: &mut Score, want: Fit) -> Result<(), String> {
    if want.bed {
        for i in 0..score.parts.len() {
            if speaks(score, i) {
                score.parts[i].notes.clear();
            }
        }
        score.loudness = score.loudness.min(-18.0);
    }
    let Some(seconds) = want.seconds else { return Ok(()) };
    if !score.moves.is_empty() {
        return Err("fit does not work together with move lines".to_string());
    }
    let from = drop_of(score);
    let to = score.sections.iter().rev().find(|s| !["out", "end", "outro"].contains(&base(&s.name))).map_or(score.bars, |s| s.start + s.bars).max(from + 1);
    let old = score.tempo;
    // 앞의 마디 수와 빠르기, 끝 화음이 떨어지는 마디를 함께 고른다.
    let mut best: Option<(f64, usize, usize, f64)> = None;
    let big = want.drops.last().copied();
    let small = &want.drops[..want.drops.len().saturating_sub(1)];
    let mut try_it = |a: usize, tempo: f64, extra: f64| {
        let bend = (tempo / old).ln().abs();
        if bend > BEND || a >= 64 {
            return;
        }
        let bar = 240.0 / tempo;
        for end in a + 1..=(seconds / bar) as usize {
            let ring = seconds - end as f64 * bar;
            let body = end - a;
            let odd = [0.0, 1.2, 0.5, 1.2][body % 4] + if body < 4 { 2.0 } else { 0.0 };
            let off = if ring < 1.4 { 4.0 } else { (ring - 2.4).abs() * 0.25 };
            let cost = bend * 12.0 + extra + odd + off;
            if best.is_none_or(|b| cost < b.0) {
                best = Some((cost, a, end, tempo));
            }
        }
    };
    match big {
        Some(d) => {
            for a in 1..64 {
                let tempo = 240.0 * a as f64 / d;
                let miss = small.iter().map(|s| (s - nearest(*s, tempo)).abs()).fold(0.0, f64::max);
                if miss <= NEAR {
                    try_it(a, tempo, if small.is_empty() { [0.0, 0.4, 0.15, 0.4][a % 4] } else { miss * 8.0 });
                }
            }
        }
        None => {
            // 앞은 전체의 셋에 하나를 넘지 않는다.
            let whole = seconds * old / 240.0;
            let a = [8usize, 4, 2, 1].into_iter().find(|a| *a <= from && *a as f64 * 3.2 <= whole).unwrap_or(0);
            for k in -20..=20 {
                try_it(a, old * (1.0 + k as f64 * 0.004), 0.0);
            }
        }
    }
    let Some((_, a, end, tempo)) = best else {
        if let Some(d) = big.filter(|_| !small.is_empty()) {
            // 큰 드롭을 그대로 두고 작은 드롭이 갈 수 있는 자리 가운데 가장 가까운 것.
            let can = (1..64).map(|a| 240.0 * a as f64 / d).filter(|t| (t / old).ln().abs() <= BEND);
            let miss = |t: &f64| small.iter().map(|s| (s - nearest(*s, *t)).abs()).fold(0.0, f64::max);
            if let Some(t) = can.min_by(|x, y| miss(x).total_cmp(&miss(y))) {
                let list: Vec<String> = small.iter().map(|s| format!("{:.2}", nearest(*s, t))).collect();
                return Err(format!("fit: with the last drop at {d}, the ones before it can't land on those seconds; {} works", list.join(",")));
            }
        }
        let near = (1..64).map(|a| a as f64 * 240.0 / old).min_by(|x, y| (x - big.unwrap_or(0.0)).abs().total_cmp(&(y - big.unwrap_or(0.0)).abs())).unwrap_or(0.0);
        return Err(format!("fit: at about {old:.0} BPM the drop can't land on that second; {near:.1} works"));
    };
    let at: Vec<usize> = small.iter().map(|s| (s * tempo / 240.0).round() as usize).chain([a]).collect();
    let open = at[0];
    let lead = (0..open).map(|i| {
        let mut b = from as i64 - open as i64 + i as i64;
        while b < 0 {
            b += 4.min(from.max(1)) as i64;
        }
        b as usize
    });
    let bars: Vec<usize> = lead.chain(if small.is_empty() { body(score, from, to, end - a) } else { arc(score, from, to, &at, end) }).collect();
    // 이어진 마디는 한 덩이로 옮긴다. 마디를 넘는 음이 끊기지 않게.
    let mut runs: Vec<(usize, usize, usize)> = Vec::new();
    for (i, b) in bars.iter().enumerate() {
        match runs.last_mut() {
            Some(r) if r.0 + r.2 == *b => r.2 += 1,
            _ => runs.push((*b, i, 1)),
        }
    }
    let spans: Vec<(u32, u32, u32)> = runs.iter().map(|r| (r.0 as u32 * BAR, (r.0 + r.2) as u32 * BAR, r.1 as u32 * BAR)).collect();
    let tonic = home(score).cloned();
    let close = last_bar(score, tonic.as_ref().map_or(from, |c| (c.start / BAR) as usize), end as u32 * BAR, BAR);
    let shut = |rides: &[Ride]| -> Vec<Ride> { spans.iter().flat_map(|(a, z, to)| rides.iter().filter_map(move |r| cut(r, *a, *z, *to))).collect() };
    for (p, close) in score.parts.iter_mut().zip(close) {
        let mut notes: Vec<Note> = Vec::new();
        for (a, z, to) in &spans {
            for n in p.notes.iter().filter(|n| n.start >= *a && n.start < *z) {
                notes.push(Note { start: n.start - a + to, dur: n.dur.min(z - n.start), slur: n.slur && n.start > *a, ..n.clone() });
            }
        }
        notes.extend(close);
        p.notes = notes;
        p.rides = shut(&p.rides);
    }
    score.rides = shut(&score.rides);
    let mut chords: Vec<Chord> = Vec::new();
    let mut sections: Vec<Section> = Vec::new();
    for ((a, z, to), r) in spans.iter().zip(&runs) {
        for c in &score.chords {
            let (s, e) = (c.start.max(*a), (c.start + c.dur).min(*z));
            if s < e {
                chords.push(Chord { start: s - a + to, dur: e - s, ..c.clone() });
            }
        }
        for s in &score.sections {
            let (x, y) = (s.start.max(r.0), (s.start + s.bars).min(r.0 + r.2));
            if x < y {
                sections.push(Section { name: s.name.clone(), start: x - r.0 + r.1, bars: y - x });
            }
        }
    }
    if let Some(c) = tonic {
        chords.push(Chord { start: end as u32 * BAR, dur: BAR, ..c });
    }
    sections.push(Section { name: "last".to_string(), start: end, bars: 1 });
    (score.chords, score.sections, score.bars, score.tempo) = (chords, sections, end + 1, tempo);
    if !small.is_empty() {
        for d in &at {
            breath(score, *d as u32 * BAR);
        }
        // 바람을 몰아 올리는 소리는 적어 준 드롭 앞에서만. 돌아올 때마다 부풀면 뻔해진다.
        for p in score.parts.iter_mut().filter(|p| p.name == "riser") {
            p.notes.retain(|n| at.contains(&((n.start / BAR) as usize + 1)));
        }
    }
    score.drops = at.iter().map(|d| *d as f64 * 240.0 / tempo).collect();
    score.fitted = Some((a as f64 * 240.0 / tempo, seconds));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lint;
    use crate::make;

    #[test]
    fn every_genre_ends_on_time_and_drops_on_time() {
        // 장르마다 따로라 네 갈래로 나눠 함께 잰다.
        std::thread::scope(|t| {
            for lane in 0..4 {
                t.spawn(move || make::GENRES.iter().skip(lane).step_by(4).for_each(|g| on_time(g.0)));
            }
        });
    }

    fn on_time(genre: &str) {
        let song = make::song(genre, 3, &[]).unwrap();
        // 네 마디보다 조금 늦은 자리에 떨어뜨린다.
        let late = (4.12 * 240.0 / Score::parse(&song).unwrap().tempo * 10.0).round() / 10.0;
        let to = format!("fit 40 drop={late}");
        let bar = 240.0 / Score::parse(&song).unwrap().tempo;
        let two = format!("fit 60 drop={},{}", 4.0 * bar, 8.0 * bar);
        for (line, seconds, drop) in [("fit 30", 30.0, None), ("fit 15", 15.0, None), ("fit 60 bed", 60.0, None), (to.as_str(), 40.0, Some(late)), ("fit 200", 200.0, None), (two.as_str(), 60.0, Some(8.0 * bar))] {
            let s = Score::parse(&format!("{song}\n{line}\n")).unwrap_or_else(|e| panic!("{genre} {line}: {e}"));
            let (at, len) = s.fitted.unwrap();
            assert_eq!(len, seconds, "{genre} {line}");
            if let Some(d) = drop {
                assert!((at - d).abs() < 1e-6, "{genre} {line}: {at}");
            }
            let end = s.bars as f64 * 240.0 / s.tempo;
            assert!((s.bars - 1) as f64 * 240.0 / s.tempo < seconds - 1.0 && end > seconds - 6.0, "{genre} {line} {end}");
            let wrong: Vec<String> = lint::notes(&s).iter().filter(|f| f.wrong).map(|f| f.text.clone()).collect();
            assert!(wrong.is_empty(), "{genre} {line}: {wrong:?}");
            assert!(s.parts.iter().all(|p| p.notes.windows(2).all(|w| w[0].start <= w[1].start)), "{genre} {line}");
        }
    }

    #[test]
    fn many_drops_rise_and_fall() {
        let song = make::song("electronica", 1, &[]).unwrap();
        let s = Score::parse(&format!("{song}\nfit 48 drop=10,24\n")).unwrap();
        assert!((s.drops[0] - 10.0).abs() <= NEAR && (s.drops[1] - 24.0).abs() < 1e-6, "{:?}", s.drops);
        let kick = s.parts.iter().find(|p| p.name == "kick").unwrap();
        let on: Vec<bool> = (0..s.bars as u32).map(|b| kick.notes.iter().any(|n| n.start / BAR == b)).collect();
        // 도입 | 작은 드롭, 물러남, 돌아옴, 숨 | 큰 드롭, 물러남, 마지막 한 번
        let want: Vec<bool> = "0000011001101111110011".chars().map(|c| c == '1').collect();
        assert_eq!(on[..want.len()], want);
        for d in &s.drops {
            let at = (d * s.tempo / 240.0).round() as u32 * BAR;
            assert!(s.parts.iter().filter(|p| !["riser", "swell", "air"].contains(&p.name.as_str())).all(|p| p.notes.iter().all(|n| n.start >= at || n.start + n.dur <= at - BAR / 4)));
        }
        // 이룰 수 없는 초는 되는 초를 알려 준다.
        let no = Score::parse(&format!("{song}\nfit 48 drop=7,24\n")).err().unwrap();
        assert!(no.contains("works"), "{no}");
    }

    #[test]
    fn every_length_of_wave_keeps_its_ends() {
        for n in 1..80 {
            for more in [false, true] {
                let w = waves(n, more);
                assert!(w.len() == n && w[0] && w[n - 1] == (!more || n == 1), "{n} {more} {w:?}");
            }
        }
    }

    #[test]
    fn a_bed_has_no_tune_and_the_line_can_be_wrong() {
        let song = make::song("electronica", 1, &[]).unwrap();
        let s = Score::parse(&format!("{song}\nfit bed\n")).unwrap();
        assert!(s.parts.iter().filter(|p| p.patch.front > 0.0).all(|p| p.notes.is_empty()) && s.loudness == -18.0);
        for bad in ["fit", "fit drop=8", "fit 3", "fit 10 drop=9", "fit x", "fit 30 drop=0.7", "fit 48 drop=24,10", "fit 48 drop=10,12", "fit 48 drop=10,"] {
            assert!(Score::parse(&format!("{song}\n{bad}\n")).is_err(), "{bad}");
        }
    }
}
