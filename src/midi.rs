//! 곡을 표준 미디 파일(SMF 1)로. 다른 작업실로 옮겨 이어 갈 수 있게 한다.

use crate::score::{BAR, Score};

/// 4분음표 하나의 틱. 악보의 틱(16분 = 240)과 같다.
const BEAT: u32 = 960;

fn number(out: &mut Vec<u8>, n: u32) {
    let mut started = false;
    for k in (0..5).rev() {
        let seven = (n >> (7 * k)) & 127;
        if seven != 0 || started || k == 0 {
            started = true;
            out.push(seven as u8 | if k > 0 { 128 } else { 0 });
        }
    }
}

fn track(out: &mut Vec<u8>, mut all: Vec<(u32, u8, Vec<u8>)>) {
    // 같은 틱에서는 떼는 것이 먼저다.
    all.sort_by_key(|e| (e.0, e.1));
    let mut body = Vec::new();
    let mut now = 0;
    for (at, _, bytes) in all {
        number(&mut body, at - now);
        body.extend(bytes);
        now = at;
    }
    body.extend([0, 0xff, 0x2f, 0]);
    out.extend(b"MTrk");
    out.extend((body.len() as u32).to_be_bytes());
    out.extend(body);
}

fn meta(kind: u8, data: &[u8]) -> Vec<u8> {
    let mut out = vec![0xff, kind];
    number(&mut out, data.len() as u32);
    out.extend(data);
    out
}

/// 타악의 이름에서 일반 미디 드럼 자리를 고른다.
fn kit(kind: &str) -> u8 {
    let has = |all: &[&str]| all.iter().any(|x| kind.contains(x));
    if has(&["metalo", "open"]) {
        46
    } else if has(&["ride"]) {
        51
    } else if has(&["crash", "swell", "fall", "riser", "sweep", "noise"]) {
        49
    } else if has(&["shaker"]) {
        70
    } else if has(&["conga"]) {
        63
    } else if has(&["cow"]) {
        56
    } else if has(&["tom"]) {
        45
    } else if has(&["clap"]) {
        39
    } else if has(&["rim", "snap"]) {
        37
    } else if has(&["snare", "crack", "chips"]) {
        38
    } else if has(&["hat", "metal", "chiph", "tick"]) {
        42
    } else {
        36
    }
}

impl Score {
    pub fn midi(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend(b"MThd");
        out.extend(6u32.to_be_bytes());
        out.extend([0, 1]);
        out.extend((self.parts.len() as u16 + 1).to_be_bytes());
        out.extend((BEAT as u16).to_be_bytes());
        let (tonic, minor) = self.key();
        // 조표: 장조의 으뜸음에서 다섯도로 몇 걸음인가(-5..6).
        let major = (tonic + if minor { 3 } else { 0 }).rem_euclid(12);
        let sharps = (0..12i32).map(|k| k - 5).find(|k| (7 * k).rem_euclid(12) == major).unwrap_or(0) as i8;
        let tempo = (60_000_000.0 / self.tempo) as u32;
        let mut head = vec![
            (0, 0, meta(3, self.title.as_bytes())),
            (0, 0, meta(0x51, &tempo.to_be_bytes()[1..])),
            (0, 0, meta(0x58, &[4, 2, 24, 8])),
            (0, 0, meta(0x59, &[sharps as u8, u8::from(minor)])),
        ];
        head.extend(self.sections.iter().map(|s| (s.start as u32 * BAR, 0, meta(6, s.name.as_bytes()))));
        head.extend(self.chords.iter().map(|c| (c.start, 1, meta(1, c.name.as_bytes()))));
        track(&mut out, head);
        let mut channel = 0u8;
        for p in &self.parts {
            let drum = p.patch.drum.map(|d| kit(&format!("{d:?}").to_lowercase()));
            let on = if drum.is_some() { 9 } else { channel };
            if drum.is_none() {
                // 열째 줄은 타악의 것이라 건너뛴다.
                channel = [1, 2, 3, 4, 5, 6, 7, 8, 10, 10, 11, 12, 13, 14, 15, 0][channel as usize];
            }
            let mut all = vec![(0, 0, meta(3, p.name.as_bytes()))];
            for n in &p.notes {
                let pitch = drum.unwrap_or((n.pitch + 12 * p.patch.oct as i32).clamp(0, 127) as u8);
                let start = self.swung(n.start);
                let end = self.swung(n.start + n.dur).max(start + 1);
                all.push((start, 2, vec![0x90 | on, pitch, (n.vel * 127.0).clamp(1.0, 127.0) as u8]));
                all.push((end, 1, vec![0x80 | on, pitch, 0]));
            }
            track(&mut out, all);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_song_becomes_a_midi_file() {
        let s = Score::parse("title Hi\ntempo 120\ninst a: supersaw\ninst k: kick\n[x 1]\nchords: Am\na: A3:4 C4:12\nk: x...x...x...x...\nplay x").unwrap();
        let m = s.midi();
        assert_eq!(&m[..14], b"MThd\0\0\0\x06\0\x01\0\x03\x03\xc0");
        assert!(m.windows(6).any(|w| w == [0xff, 0x51, 3, 0x07, 0xa1, 0x20]));
        assert!(m.windows(2).any(|w| w == [0x90, 57]) && m.windows(2).any(|w| w == [0x99, 36]));
        // 덩이의 길이가 끝까지 맞는다.
        let (mut at, mut n) = (14, 0);
        while at < m.len() {
            assert_eq!(&m[at..at + 4], b"MTrk");
            at += 8 + u32::from_be_bytes([m[at + 4], m[at + 5], m[at + 6], m[at + 7]]) as usize;
            n += 1;
        }
        assert_eq!((at, n), (m.len(), 3));
        let mut v = Vec::new();
        number(&mut v, 3840);
        assert_eq!(v, [0x9e, 0]);
    }
}
