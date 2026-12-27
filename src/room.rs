//! 공간 넷 가운데 셋: 판(plate), 문 닫는 잔향(gated), 킥의 울림(rumble). 나머지 하나는 `fx::Reverb`.
//! 판은 Dattorro의 구조(JAES 1997)를 48 kHz로 옮긴 것이다.

use crate::RATE;
use crate::math::{Rng, exp2, sin1, soft};
use crate::voice::{Coef, Svf};

struct Tap {
    buf: Vec<f32>,
    at: usize,
}

impl Tap {
    fn new(n: usize) -> Tap {
        Tap { buf: vec![0.0; n + 64], at: 0 }
    }

    #[inline]
    fn read(&self, back: usize) -> f32 {
        let n = self.buf.len();
        self.buf[(self.at + n - back) % n]
    }

    /// 표본 사이를 곧게 잇는다.
    #[inline]
    fn slid(&self, back: f32) -> f32 {
        let i = back as usize;
        let a = self.read(i);
        a + (self.read(i + 1) - a) * (back - i as f32)
    }

    #[inline]
    fn write(&mut self, x: f32) {
        self.buf[self.at] = if x.abs() < 1e-15 { 0.0 } else { x };
        self.at = (self.at + 1) % self.buf.len();
    }

    #[inline]
    fn pass(&mut self, x: f32, back: f32, g: f32) -> f32 {
        let old = self.slid(back);
        let v = x - g * old;
        self.write(v);
        old + g * v
    }
}

/// 리드와 스네어를 밝게 감싸는 판.
pub struct Plate {
    pre: Tap,
    into: [Tap; 4],
    sway: [Tap; 2],
    long: [Tap; 2],
    after: [Tap; 2],
    tail: [Tap; 2],
    dull: [f32; 2],
    keep: f32,
    turn: f32,
    thin: Coef,
    cut: Svf,
}

const INTO: [usize; 4] = [229, 173, 611, 447];
const SWAY: [f32; 2] = [1084.0, 1464.0];
const LONG: [usize; 2] = [7182, 6801];
const AFTER: [usize; 2] = [2903, 4284];
const TAIL: [usize; 2] = [6000, 5101];

impl Plate {
    pub fn new(seconds: f32) -> Plate {
        // 반 바퀴(약 0.36초)마다 두 번 줄인다.
        let keep = exp2(-9.965_784 * 0.18 / seconds.max(0.2));
        Plate {
            pre: Tap::new(960),
            into: INTO.map(Tap::new),
            sway: [Tap::new(1120), Tap::new(1500)],
            long: LONG.map(Tap::new),
            after: AFTER.map(Tap::new),
            tail: TAIL.map(Tap::new),
            dull: [0.0; 2],
            keep: keep.min(0.97),
            turn: 0.0,
            thin: Coef::new(210.0, 0.0),
            cut: Svf::default(),
        }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let dry = self.cut.run(&self.thin, (l + r) * 0.5).2;
        let mut x = self.pre.read(900);
        self.pre.write(dry);
        for k in 0..4 {
            x = self.into[k].pass(x, INTO[k] as f32, if k < 2 { 0.75 } else { 0.625 });
        }
        self.turn += 0.9 / RATE;
        if self.turn >= 1.0 {
            self.turn -= 1.0;
        }
        let ends = [self.tail[0].read(TAIL[0]), self.tail[1].read(TAIL[1])];
        for k in 0..2 {
            let bend = 18.0 * sin1(self.turn + 0.25 * k as f32);
            let a = self.sway[k].pass(x + self.keep * ends[1 - k], SWAY[k] + bend, -0.7);
            let b = self.long[k].read(LONG[k]);
            self.long[k].write(a);
            self.dull[k] += 0.72 * (b - self.dull[k]);
            let c = self.after[k].pass(self.dull[k] * self.keep, AFTER[k] as f32, 0.5);
            self.tail[k].write(c);
        }
        let (a, b) = (&self.long, &self.after);
        let c = &self.tail;
        let left = a[1].read(429) + a[1].read(4796) - b[1].read(3085) + c[1].read(3219) - a[0].read(3209) - b[0].read(302) - c[0].read(1719);
        let right = a[0].read(569) + a[0].read(5850) - b[0].read(1980) + c[0].read(4311) - a[1].read(3405) - b[1].read(540) - c[1].read(195);
        (left * 0.6, right * 0.6)
    }
}

/// 되돌아올 때마다 한 옥타브씩 올라가며 피어나는 잔향.
pub struct Shimmer {
    plate: Plate,
    up: Tap,
    /// 두 배로 빨리 읽는 머리의 자리. 둘이 번갈아 겹친다.
    head: f32,
    back: f32,
    thin: Coef,
    dark: Coef,
    f: [Svf; 2],
}

const GRAIN: f32 = 4800.0;

impl Shimmer {
    pub fn new(seconds: f32) -> Shimmer {
        Shimmer { plate: Plate::new(seconds), up: Tap::new(GRAIN as usize + 8), head: 0.0, back: 0.0, thin: Coef::new(320.0, 0.0), dark: Coef::new(5200.0, 0.0), f: [Svf::default(); 2] }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let x = (l + r) * 0.5 + self.back;
        let (a, b) = self.plate.run(x, x);
        self.up.write((a + b) * 0.5);
        // 한 표본에 두 표본씩 나아가니 옥타브 위가 된다.
        self.head += 1.0 / GRAIN;
        if self.head >= 1.0 {
            self.head -= 1.0;
        }
        let mut y = 0.0;
        for k in 0..2 {
            let p = self.head + 0.5 * k as f32;
            let p = if p >= 1.0 { p - 1.0 } else { p };
            let edge = sin1(p * 0.5);
            y += self.up.slid((1.0 - p) * GRAIN + 2.0) * edge * edge;
        }
        let y = self.f[0].run(&self.thin, y).2;
        // 되먹임이 커져도 넘치지 않게 살짝 눌러 되돌린다.
        self.back = soft(self.f[1].run(&self.dark, y).0 * 0.42);
        (a, b)
    }
}

/// 드문드문한 메아리 구름. 고르게 두다 자르면 문 닫는 잔향, 줄어들게 두면 방이다.
struct Cloud {
    buf: Tap,
    taps: [Vec<(usize, f32)>; 2],
}

impl Cloud {
    fn new(seconds: f32, fall: f32, seed: u32) -> Cloud {
        let n = (seconds * RATE) as usize;
        let mut rng = Rng(seed | 1);
        let gap = 105.0;
        let mut taps = [Vec::new(), Vec::new()];
        for side in taps.iter_mut() {
            let mut at = 0.0;
            while at < n as f32 {
                let place = (at + gap * rng.unit()) as usize;
                let part = place as f32 / n as f32;
                let edge = ((1.0 - part) * 30.0).min(1.0);
                let sign = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
                side.push((place.min(n), sign * edge * exp2(-fall * part)));
                at += gap;
            }
            let power = side.iter().map(|t| t.1 * t.1).sum::<f32>().max(1e-6);
            let g = 1.0 / power.sqrt();
            for t in side.iter_mut() {
                t.1 *= g;
            }
        }
        Cloud { buf: Tap::new(n + 2), taps }
    }

    #[inline]
    fn run(&mut self, x: f32) -> (f32, f32) {
        (self.one(x), self.side(1))
    }

    /// 왼쪽만.
    #[inline]
    fn one(&mut self, x: f32) -> f32 {
        self.buf.write(x);
        self.side(0)
    }

    #[inline]
    fn side(&self, k: usize) -> f32 {
        self.taps[k].iter().map(|t| self.buf.read(t.0 + 1) * t.1).sum()
    }
}

/// 모든 파트가 함께 서 있는 작은 방. 초기 반사만 있어 꼬리가 60 ms 안에 끝난다.
pub struct Small {
    walls: [Tap; 2],
    blur: [Tap; 4],
    thin: Coef,
    dark: Coef,
    f: [Svf; 4],
}

/// (늦음, 크기). 벽마다 곧장 오는 것과 건너편에서 오는 것이 번갈아 있다.
const NEAR: [[(usize, f32); 7]; 2] = [
    [(331, 0.62), (607, -0.5), (911, 0.44), (1213, 0.36), (1609, -0.3), (2087, 0.22), (2677, -0.15)],
    [(389, 0.6), (673, 0.52), (829, -0.42), (1303, 0.37), (1511, 0.29), (2203, -0.23), (2543, 0.16)],
];

impl Small {
    pub fn new() -> Small {
        Small { walls: [Tap::new(2700), Tap::new(2700)], blur: [131, 97, 149, 83].map(Tap::new), thin: Coef::new(240.0, 0.0), dark: Coef::new(6500.0, 0.0), f: [Svf::default(); 4] }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        for (k, x) in [l, r].into_iter().enumerate() {
            let x = self.f[k].run(&self.thin, x).2;
            self.walls[k].write(x);
        }
        let mut out = [0.0; 2];
        for k in 0..2 {
            let mut x = 0.0;
            for (i, (at, g)) in NEAR[k].iter().enumerate() {
                x += self.walls[(k + i) % 2].read(*at) * g;
            }
            let x = self.blur[2 * k].pass(x, [131.0, 149.0][k], 0.5);
            let x = self.blur[2 * k + 1].pass(x, [97.0, 83.0][k], 0.5);
            out[k] = self.f[2 + k].run(&self.dark, x).0;
        }
        (out[0], out[1])
    }
}

/// 크게 울리다 뚝 닫히는 80년대 스네어의 방.
pub struct Gated {
    cloud: Cloud,
    thin: Coef,
    dark: Coef,
    f: [Svf; 3],
}

impl Gated {
    pub fn new(seconds: f32) -> Gated {
        Gated { cloud: Cloud::new(seconds.clamp(0.08, 0.45), 0.7, 77), thin: Coef::new(260.0, 0.0), dark: Coef::new(6200.0, 0.0), f: [Svf::default(); 3] }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let x = self.f[0].run(&self.thin, (l + r) * 0.5).2;
        let (a, b) = self.cloud.run(x);
        (self.f[1].run(&self.dark, a).0 * 1.3, self.f[2].run(&self.dark, b).0 * 1.3)
    }
}

/// 킥의 울림을 찌그러뜨려 낮은 곳만 남긴 것. 테크노의 베이스가 된다.
pub struct Rumble {
    cloud: Cloud,
    low: Coef,
    floor: Coef,
    f: [Svf; 3],
}

impl Rumble {
    pub fn new(beat: f32) -> Rumble {
        Rumble { cloud: Cloud::new(beat.clamp(0.2, 0.7), 2.6, 4021), low: Coef::new(105.0, 0.35), floor: Coef::new(36.0, 0.0), f: [Svf::default(); 3] }
    }

    /// `press`는 킥이 방금 쳤는가(1 = 방금).
    #[inline]
    pub fn run(&mut self, x: f32, press: f32) -> f32 {
        let y = self.cloud.one(x);
        let y = self.f[0].run(&self.low, soft(y * 4.0)).0;
        let y = self.f[2].run(&self.low, y).0;
        self.f[1].run(&self.floor, y).2 * (1.0 - press).max(0.0) * 0.9
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shimmer_rises_and_dies() {
        let mut s = Shimmer::new(4.0);
        let mut out = Vec::new();
        for i in 0..(14.0 * RATE) as usize {
            let x = if i < 24000 { 0.3 * sin1((i as f32 * 440.0 / RATE) % 1.0) } else { 0.0 };
            out.push(s.run(x, x).0);
        }
        // 한 음만 넣었는데 한 옥타브 위가 생긴다.
        let tone = |x: &[f32], hz: f32| {
            let (mut a, mut b) = (0.0f32, 0.0f32);
            for (i, v) in x.iter().enumerate() {
                let p = (i as f32 * hz / RATE) % 1.0;
                a += v * sin1(p);
                b += v * sin1((p + 0.25) % 1.0);
            }
            a * a + b * b
        };
        let mid = &out[48000..96000];
        assert!(tone(mid, 880.0) > 20.0 * tone(mid, 1000.0));
        assert!(power(&out[out.len() - 24000..]) < power(&out[24000..48000]) * 1e-3);
    }

    fn power(x: &[f32]) -> f32 {
        x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32
    }

    #[test]
    fn the_plate_dies_at_the_asked_time() {
        let mut p = Plate::new(1.5);
        let n = (2.2 * RATE) as usize;
        let out: Vec<f32> = (0..n).map(|i| p.run(if i == 0 { 1.0 } else { 0.0 }, 0.0).0).collect();
        let at = |s: f32| power(&out[(s * RATE) as usize..((s + 0.15) * RATE) as usize]);
        // 0.3초에서 1.05초까지는 반 토막(-30 dB) 근처여야 한다.
        let db = 10.0 * (at(1.05) / at(0.3)).log10();
        assert!((-45.0..-22.0).contains(&db), "{db}");
        assert!(out.iter().all(|x| x.is_finite() && x.abs() < 2.0));
    }

    #[test]
    fn the_gate_closes() {
        let mut g = Gated::new(0.25);
        let out: Vec<f32> = (0..24000).map(|i| g.run(if i < 40 { 1.0 } else { 0.0 }, 0.0).0).collect();
        assert!(power(&out[9000..11000]) > 1e-7);
        assert!(power(&out[13500..]) < 1e-3 * power(&out[2000..11000]));
    }
}
