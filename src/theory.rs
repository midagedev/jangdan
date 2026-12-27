//! 음이름과 코드.

use crate::harmony::voicing;

const NAMES: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

/// 60 → `C4`.
pub fn pitch_name(p: i32) -> String {
    format!("{}{}", NAMES[p.rem_euclid(12) as usize], p.div_euclid(12) - 1)
}

/// 글자와 올림·내림표를 읽는다. 결과는 C에서의 반음(올림표 때문에 0..11 밖일 수 있다)과 읽은 바이트 수.
fn letter(s: &str) -> Option<(i32, usize)> {
    let b = s.as_bytes();
    let mut pc = match b.first()? {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let mut n = 1;
    while n < b.len() {
        match b[n] {
            b'#' => pc += 1,
            b'b' => pc -= 1,
            _ => break,
        }
        n += 1;
    }
    Some((pc, n))
}

/// `F#5` → 78.
pub fn parse_pitch(s: &str) -> Result<i32, String> {
    let (pc, n) = letter(s).ok_or_else(|| format!("not a note name: {s:?}"))?;
    let oct: i32 = s[n..].parse().map_err(|_| format!("missing octave: {s:?}"))?;
    if !(0..=8).contains(&oct) {
        return Err(format!("octave must be 0-8: {s:?}"));
    }
    Ok(pc + 12 * (oct + 1))
}

/// 틱으로 센 자리에 놓인 코드.
#[derive(Clone, Debug)]
pub struct Chord {
    pub name: String,
    pub start: u32,
    pub dur: u32,
    pub bass: i32,
    /// 근음부터의 음이름 번호(0..11).
    pub tones: Vec<i32>,
}

const KINDS: [(&str, &[i32]); 31] = [
    ("", &[0, 4, 7]),
    ("m", &[0, 3, 7]),
    ("5", &[0, 7]),
    ("7", &[0, 4, 7, 10]),
    ("maj7", &[0, 4, 7, 11]),
    ("m7", &[0, 3, 7, 10]),
    ("mM7", &[0, 3, 7, 11]),
    ("6", &[0, 4, 7, 9]),
    ("m6", &[0, 3, 7, 9]),
    ("add9", &[0, 4, 7, 2]),
    ("madd9", &[0, 3, 7, 2]),
    ("9", &[0, 4, 7, 10, 2]),
    ("maj9", &[0, 4, 7, 11, 2]),
    ("m9", &[0, 3, 7, 10, 2]),
    ("69", &[0, 4, 7, 9, 2]),
    ("sus4", &[0, 5, 7]),
    ("sus2", &[0, 2, 7]),
    ("7sus4", &[0, 5, 7, 10]),
    ("9sus4", &[0, 5, 7, 10, 2]),
    ("dim", &[0, 3, 6]),
    ("dim7", &[0, 3, 6, 9]),
    ("m7b5", &[0, 3, 6, 10]),
    ("aug", &[0, 4, 8]),
    ("7b9", &[0, 4, 7, 10, 1]),
    ("m11", &[0, 3, 7, 10, 2, 5]),
    ("maj7#11", &[0, 4, 7, 11, 6]),
    ("7#5", &[0, 4, 8, 10]),
    ("13", &[0, 4, 7, 10, 2, 9]),
    ("7#9", &[0, 4, 7, 10, 3]),
    ("7b13", &[0, 4, 7, 10, 8]),
    ("M7", &[0, 4, 7, 11]),
];

pub fn parse_chord(s: &str) -> Result<Chord, String> {
    let (root, n) = letter(s).ok_or_else(|| format!("not a chord: {s:?}"))?;
    let root = root.rem_euclid(12);
    let (kind, bass) = match s[n..].split_once('/') {
        Some((kind, b)) => match letter(b) {
            Some((pc, m)) if m == b.len() => (kind, pc.rem_euclid(12)),
            _ => return Err(format!("bad bass note: {s:?}")),
        },
        None => (&s[n..], root),
    };
    for (name, steps) in KINDS.iter() {
        if *name == kind {
            let tones = steps.iter().map(|t| (root + t) % 12).collect();
            return Ok(Chord { name: s.to_string(), start: 0, dur: 0, bass, tones });
        }
    }
    Err(format!("unknown chord type {kind:?} ({s:?})"))
}

impl Chord {
    pub fn has(&self, pitch: i32) -> bool {
        let pc = pitch.rem_euclid(12);
        self.bass == pc || self.tones.contains(&pc)
    }

    /// 화음을 `center` 근처에 쌓는다. 고르는 법과 보장은 `harmony::voicing`에 있다.
    pub fn voicing(&self, center: i32, bare: bool, prev: &[i32]) -> Vec<i32> {
        let mut tones: Vec<u32> = self.tones.iter().map(|t| t.rem_euclid(12) as u32).collect();
        if tones.len() > 4 {
            // 다섯 음부터는 하나를 빼야 덜 뭉친다. 근음은 베이스가 치면 없어도 된다.
            tones.remove(if bare { 0 } else { 2 });
        }
        let prev: Vec<u32> = prev.iter().map(|p| (*p).max(0) as u32).collect();
        voicing(&tones, center.clamp(10, 127) as u32, &prev).iter().map(|p| *p as i32).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(parse_pitch("C4"), Ok(60));
        assert_eq!(parse_pitch("F#5"), Ok(78));
        assert_eq!(parse_pitch("Cb4"), Ok(59));
        assert_eq!(pitch_name(78), "F#5");
        assert!(parse_pitch("H4").is_err() && parse_pitch("C").is_err());
    }

    #[test]
    fn chords() {
        let c = parse_chord("F#m7/B").unwrap();
        assert_eq!((c.tones.clone(), c.bass), (vec![6, 9, 1, 4], 11));
        assert!(parse_chord("Gwhat").is_err());
        let a = parse_chord("Gmaj7").unwrap().voicing(64, false, &[]);
        assert!(a.iter().all(|p| (54..=76).contains(p)), "{a:?}");
        // 장7화음은 어느 앞 화음에서 오든 반음이 붙지 않는다.
        for from in 0..12 {
            let prev: Vec<i32> = [55, 59, 62].iter().map(|p| p + from).collect();
            let v = parse_chord("Gmaj7").unwrap().voicing(64, false, &prev);
            assert!(v.windows(2).all(|w| w[1] - w[0] > 1), "{prev:?} {v:?}");
        }
    }
}
