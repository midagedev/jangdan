//! 장르들이 함께 쓰는 도우미: 장조의 화음 이름, 무늬 채우기.

use super::*;

/// 장조의 도수: 0=I 1=ii 2=iii 3=IV 4=V 5=vi 6=♭VI 7=♭VII 8=III7
const ROOTS: [i32; 9] = [0, 2, 4, 5, 7, 9, 8, 10, 4];

pub(super) type Kinds = [&'static [(&'static str, f32)]; 9];

pub(super) const WARM: Kinds = [
    &[("maj7", 2.0), ("add9", 2.0)],
    &[("m7", 2.0), ("m9", 1.0)],
    &[("m7", 1.0)],
    &[("maj9", 2.0), ("maj7", 2.0)],
    &[("add9", 1.0), ("sus4", 1.0), ("", 1.0)],
    &[("m7", 2.0), ("m9", 2.0)],
    &[("maj7", 1.0)],
    &[("add9", 1.0)],
    &[("7", 1.0)],
];

pub(super) const POP: Kinds = [
    &[("", 2.0), ("add9", 1.0)],
    &[("m7", 1.0)],
    &[("m7", 1.0)],
    &[("maj7", 1.5), ("add9", 1.0), ("", 1.0)],
    &[("", 2.0), ("sus4", 0.6)],
    &[("m7", 2.0), ("m", 1.0)],
    &[("", 1.0)],
    &[("", 1.0)],
    &[("7", 1.0)],
];

pub(super) fn spelled(d: &mut Dice, line: &[usize], kinds: &Kinds, tonic: i32) -> Harmony {
    let bars: Vec<Bar> = line.iter().map(|k| vec![(name(tonic + ROOTS[*k], d.pick(kinds[*k])), 16)]).collect();
    Harmony { slots: voice(&bars, [67, 62, 62], false, 29), tonic, minor: false, bars }
}

pub(super) fn times(bar: &str, n: usize) -> String {
    repeat(&vec![bar.to_string(); n])
}

/// `N`을 마디의 근음으로, `U`를 그 한 옥타브 위로 바꾼다.
pub(super) fn rooted(h: &Harmony, patterns: &[&str]) -> String {
    let bars: Vec<String> = patterns
        .iter()
        .enumerate()
        .map(|(b, p)| {
            let n = h.slot(b as u32 * 16).bass;
            p.replace('N', &pitch_name(n)).replace('U', &pitch_name(n + 12))
        })
        .collect();
    bars.join(" | ")
}

/// `rooted`와 같되 `T`는 다음 마디의 근음으로 걸어 들어가는 음계 음이다.
pub(super) fn led(h: &Harmony, patterns: &[&str]) -> String {
    let scale = h.scale();
    let bars: Vec<String> = patterns
        .iter()
        .enumerate()
        .map(|(b, p)| {
            let (n, to) = (h.slot(b as u32 * 16).bass, h.slot((b as u32 + 1) % 8 * 16).bass);
            let side = if n > to { [1, 2, -2, -1] } else { [-2, -1, 1, 2] };
            let step = side.into_iter().map(|k| to + k).find(|p| scale.contains(&(p - h.tonic).rem_euclid(12)) && h.rough(b as u32 * 16 + 14, *p) <= 1).unwrap_or(n);
            p.replace('N', &pitch_name(n)).replace('U', &pitch_name(n + 12)).replace('T', &pitch_name(step))
        })
        .collect();
    bars.join(" | ")
}

pub(super) fn hits(at: &[usize]) -> String {
    let mut c = ['.'; 16];
    for (k, a) in at.iter().enumerate() {
        c[*a] = if k == 0 { 'X' } else { 'x' };
    }
    grid(&c)
}

pub(super) fn layer(of: &'static str, name: &'static str, def: &str, want: f64) -> Inst {
    Inst { of: Some(of), ..inst(name, def.to_string(), want) }
}
