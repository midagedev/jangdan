//! 화성. 무엇을 보장하는지는 `proof/contracts/harmony`에 있고 `tools/prove.sh`가 증명한다.
//!
//! 음은 미디 번호, 음이름은 C부터 센 0..11, 시간은 `rhythm::TICKS`로 센다.

/// 소리 나는 음 하나. `end`에는 이미 끝나 있다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub pitch: u32,
    pub start: u32,
    pub end: u32,
}

/// 두 음이 단2도(1반음)나 단9도(13반음)인가.
pub fn rubs(a: u32, b: u32) -> bool {
    let gap = a.abs_diff(b);
    gap == 1 || gap == 13
}

/// 두 음이 함께 울리는 틱 수.
pub fn shared(a: Sound, b: Sound) -> u32 {
    let end = if a.end < b.end { a.end } else { b.end };
    let start = if a.start < b.start { b.start } else { a.start };
    end.saturating_sub(start)
}

/// `least`틱 넘게 함께 울리며 부딪치는 쌍을 모두 찾는다. 앞 번호가 작다.
pub fn clashes(sounds: &[Sound], least: u32) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut i = 0;
    while i < sounds.len() {
        let mut j = i + 1;
        while j < sounds.len() {
            if rubs(sounds[i].pitch, sounds[j].pitch) && shared(sounds[i], sounds[j]) >= least {
                found.push((i, j));
            }
            j += 1;
        }
        i += 1;
    }
    found
}

/// 음이름이 `class`인 음 가운데 `low` 이상에서 가장 낮은 것.
pub fn above(low: u32, class: u32) -> u32 {
    low + (class + 12 - low % 12) % 12
}

/// 코드 음 `tones`를 `inversion`번째부터 한 바퀴, `low`부터 위로 가장 좁게 쌓는다.
pub fn stack(tones: &[u32], inversion: usize, low: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut next = low;
    for &class in &tones[inversion..] {
        let pitch = above(next, class);
        out.push(pitch);
        next = pitch + 1;
    }
    for &class in &tones[..inversion] {
        let pitch = above(next, class);
        out.push(pitch);
        next = pitch + 1;
    }
    out
}

/// 이웃한 두 음이 반음으로 붙어 있지 않은가.
pub fn smooth(pitches: &[u32]) -> bool {
    let mut before: Option<u32> = None;
    for &pitch in pitches {
        if let Some(b) = before {
            if b.abs_diff(pitch) == 1 {
                return false;
            }
        }
        before = Some(pitch);
    }
    true
}

/// 앞 배치 `prev`에서 옮겨 가는 거리와 `center`에서 벗어난 정도. 작을수록 좋다.
fn cost(pitches: &[u32], center: u32, prev: &[u32]) -> u32 {
    let mut sum = 0u32;
    for &p in pitches {
        let mut near = if prev.is_empty() { 0 } else { 24 };
        for &q in prev {
            let gap = p.abs_diff(q);
            if gap < near {
                near = gap;
            }
        }
        sum = sum.saturating_add(near.saturating_mul(4)).saturating_add(p.abs_diff(center));
    }
    sum
}

/// `center` 근처의 자리바꿈 가운데, 반음이 붙지 않는 것이 있으면 그중에서 가장 적게 움직이는 것.
pub fn voicing(tones: &[u32], center: u32, prev: &[u32]) -> Vec<u32> {
    let mut best = stack(tones, 0, center - 10);
    let mut best_smooth = smooth(&best);
    let mut best_cost = cost(&best, center, prev);
    let mut inversion = 0;
    while inversion < tones.len() {
        let mut down = 4;
        while down < 11 {
            let one = stack(tones, inversion, center - down);
            let one_smooth = smooth(&one);
            let one_cost = cost(&one, center, prev);
            if (one_smooth && !best_smooth) || (one_smooth == best_smooth && one_cost < best_cost) {
                best = one;
                best_smooth = one_smooth;
                best_cost = one_cost;
            }
            down += 3;
        }
        inversion += 1;
    }
    best
}
