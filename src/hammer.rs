//! 해머가 때리는 현, 곧 피아노. 배음 하나하나를 따로 울리고 잦아들게 한다.
//!
//! 녹음을 쓰지 않는다. 배음의 자리와 크기, 잦아드는 빠르기는 실제 그랜드피아노를 C1부터 C7까지 재서 얻은 식이다.
//! 두께는 네 가지에서 나온다: 정수배보다 조금씩 벌어지는 배음, 같은 음을 내는 줄끼리의 맥놀이,
//! 처음에는 빨리 나중에는 천천히 잦아드는 울림, 그리고 해머가 나무통까지 두드리는 소리.

use crate::RATE;
use crate::math::{Rng, decay, exp2, gain, log2, sin1};
use crate::voice::CONTROL;

const LANES: usize = 8;
const GROUPS: usize = 11;
/// 울림통의 자리(Hz). 건반마다 조금씩 옮겨 쓴다.
const WOOD: [f32; LANES] = [74.0, 108.0, 151.0, 207.0, 284.0, 395.0, 560.0, 830.0];

/// 주파수(Hz)마다 배음의 크기(dB). 여리게, 보통, 세게.
const HZ: [f32; 11] = [60.0, 120.0, 200.0, 350.0, 600.0, 1000.0, 1600.0, 2400.0, 3500.0, 5000.0, 8000.0];
const TONE: [[f32; 11]; 3] = [
    [26.1, 29.2, 30.2, 20.2, 0.0, -22.9, -46.3, -66.1, -79.9, -91.9, -103.1],
    [18.9, 21.7, 22.8, 14.9, 0.0, -14.4, -28.9, -54.0, -76.3, -92.9, -109.0],
    [23.3, 23.6, 23.5, 14.6, 0.0, -10.1, -21.5, -39.2, -58.0, -77.7, -98.5],
];
/// 주파수마다 잦아드는 빠르기(dB/초). 처음과 나중.
const FALL_HZ: [f32; 6] = [100.0, 210.0, 430.0, 850.0, 1700.0, 3400.0];
const FALL: [[f32; 6]; 2] = [[5.0, 7.0, 13.0, 16.0, 25.0, 37.0], [2.5, 3.0, 3.5, 5.0, 7.0, 10.0]];

fn octave(x: f32) -> f32 {
    log2(x as f64) as f32
}

/// 로그 주파수 위에서 곧게 잇는다. 끝을 넘으면 마지막 기울기로 이어 간다.
fn curve(at: &[f32], v: &[f32], hz: f32) -> f32 {
    let k = at[1..at.len() - 1].iter().take_while(|a| **a < hz).count();
    let t = octave(hz / at[k]) / octave(at[k + 1] / at[k]);
    v[k] + (v[k + 1] - v[k]) * t.max(0.0)
}

#[derive(Clone, Copy, Default)]
struct Group {
    re: [f32; LANES],
    im: [f32; LANES],
    c: [f32; LANES],
    s: [f32; LANES],
    left: [f32; LANES],
    right: [f32; LANES],
}

/// 건반을 치는 손과 악기의 성질.
pub struct Key {
    /// 해머의 천 0(단단함)~1(두꺼움). 0.5가 잰 피아노다.
    pub felt: f32,
    /// 울림의 길이. 1이 잰 피아노다.
    pub ring: f32,
    /// 줄끼리의 어긋남(센트).
    pub det: f32,
    pub spread: f32,
    /// 나무통을 두드리는 소리.
    pub knock: f32,
    /// 낮은 배음을 북돋는 정도(dB).
    pub warm: f32,
}

pub struct Hammer {
    all: [Group; GROUPS],
    /// 아직 들리는 묶음의 수.
    live: usize,
    age: f32,
    rise: f32,
    open: f32,
}

impl Hammer {
    pub fn new(pitch: f32, vel: f32, key: &Key, seed: u32) -> Hammer {
        // 같은 건반은 칠 때마다 같은 버릇을 지닌다. 맥놀이의 자리만 달라진다.
        let mut own = Rng((pitch as u32).wrapping_mul(2_246_822_519) | 1);
        let mut now = Rng(seed.wrapping_mul(3_266_489_917) | 1);
        own.next_u32();
        now.next_u32();
        let base = 440.0 * exp2((pitch - 69.0) / 12.0);
        let stiff = 1.2e-4 * exp2((pitch - 48.0).max(-6.0) / 7.8);
        let hard = (2.0 * (vel - 0.3) / 0.65 + 2.0 * (0.5 - key.felt)).clamp(-0.6, 2.4);
        let row = (hard.max(0.0) as usize).min(1);
        let side = ((pitch - 62.0) / 48.0).clamp(-1.0, 1.0) * 0.3 * key.spread;

        let mut all = [Group::default(); GROUPS];
        let mut put = |k: usize, hz: f32, amp: f32, fall: f32, pan: f32| {
            let g = &mut all[k / LANES];
            let i = k % LANES;
            let s = sin1(hz / RATE);
            // 한 표본에 이만큼 돌며 줄어든다. 반지름이 1을 넘지 않게 코사인은 사인에서 얻는다.
            let keep = 1.0 - fall * 0.115_129 / RATE;
            g.s[i] = s * keep;
            g.c[i] = (1.0 - s * s).sqrt() * keep;
            g.re[i] = 1.0;
            let x = (pan + side).clamp(-0.95, 0.95);
            g.left[i] = amp * (1.0 - x).sqrt();
            g.right[i] = amp * (1.0 + x).sqrt();
        };

        let mut tones = [(0.0f32, 0.0f32); (GROUPS - 1) * LANES / 2];
        let (mut power, mut count) = (0.0, 0);
        for (i, t) in tones.iter_mut().enumerate() {
            let n = (i + 1) as f32;
            let hz = n * base * ((1.0 + stiff * n * n) / (1.0 + stiff)).sqrt();
            if hz > 11_000.0 {
                break;
            }
            let db = curve(&HZ, &TONE[row], hz) + (curve(&HZ, &TONE[row + 1], hz) - curve(&HZ, &TONE[row], hz)) * (hard - row as f32);
            let odd = if i < 2 { 1.5 } else { 5.0 } * own.bipolar();
            let warm = key.warm * (1.0 - octave(hz / 160.0) / 1.5).clamp(0.0, 1.0);
            let a = gain(db + 10.7 * octave(n) + odd + warm - 30.0);
            *t = (hz, a);
            power += a * a;
            count = i + 1;
        }
        let norm = 0.5 / power.max(1e-20).sqrt();
        for (i, (hz, a)) in tones[..count].iter().enumerate() {
            let sign = if own.unit() < 0.5 { 1.0 } else { -1.0 };
            let pan = if i < 2 { 0.12 } else { 0.55 } * key.spread * own.bipolar();
            let gap = key.det * (0.5 + now.unit()) / 1200.0;
            let ring = key.ring.max(0.05);
            let a = a * norm * sign;
            put(2 * i, *hz, a * 0.76, curve(&FALL_HZ, &FALL[0], *hz) / ring, pan);
            put(2 * i + 1, hz * exp2(gap), a * 0.32, curve(&FALL_HZ, &FALL[1], *hz) / ring, -pan);
        }
        // 해머가 멈추며 통을 울린다. 높은 건반일수록 음보다 또렷하다.
        let first = (2 * count).div_ceil(LANES);
        let thud = 0.045 * key.knock * (0.5 + 0.35 * hard.max(0.0)) * exp2(((pitch - 60.0) / 24.0).clamp(-1.0, 1.0));
        for (i, hz) in WOOD.iter().enumerate() {
            let a = thud * (0.6 + 0.8 * own.unit()) * if own.unit() < 0.5 { 1.0 } else { -1.0 };
            put(first * LANES + i, hz * (1.0 + 0.12 * own.bipolar()), a, 130.0 + 0.35 * hz, 0.6 * key.spread * own.bipolar());
        }
        // 천이 두껍고 여리게 칠수록 해머가 줄에 오래 닿는다.
        let rise = (0.0042 - 0.0013 * hard) * exp2(-(pitch - 60.0) / 36.0);
        Hammer { all, live: first + 1, age: 0.0, rise: rise.clamp(0.0006, 0.008), open: 0.0 }
    }

    /// 다 잦아들었는가.
    pub fn silent(&self) -> bool {
        self.live == 0
    }

    pub fn play(&mut self, out: &mut [f32; 2 * CONTROL]) {
        self.age += CONTROL as f32 / RATE;
        let to = 1.0 - decay(self.age, self.rise);
        let step = (to - self.open) / CONTROL as f32;
        for frame in out.chunks_exact_mut(2) {
            let (mut l, mut r) = ([0.0f32; LANES], [0.0f32; LANES]);
            for g in &mut self.all[..self.live] {
                for i in 0..LANES {
                    let re = g.re[i] * g.c[i] - g.im[i] * g.s[i];
                    let im = g.re[i] * g.s[i] + g.im[i] * g.c[i];
                    g.re[i] = re;
                    g.im[i] = im;
                    l[i] += im * g.left[i];
                    r[i] += im * g.right[i];
                }
            }
            self.open += step;
            frame[0] = l.iter().sum::<f32>() * self.open;
            frame[1] = r.iter().sum::<f32>() * self.open;
        }
        // 뒤쪽 묶음부터 먼저 잦아든다.
        while self.live > 0 {
            let g = &self.all[self.live - 1];
            let loud = (0..LANES).map(|i| (g.re[i] * g.re[i] + g.im[i] * g.im[i]) * (g.left[i] * g.left[i] + g.right[i] * g.right[i])).sum::<f32>();
            if loud > 1e-9 {
                break;
            }
            self.live -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(pitch: f32, vel: f32, seconds: f32) -> Vec<f32> {
        let key = Key { felt: 0.5, ring: 1.0, det: 0.8, spread: 0.5, knock: 1.0, warm: 0.0 };
        let mut h = Hammer::new(pitch, vel, &key, 3);
        let mut all = Vec::new();
        for _ in 0..(seconds * RATE) as usize / CONTROL {
            let mut out = [0.0; 2 * CONTROL];
            h.play(&mut out);
            all.extend(out.chunks_exact(2).map(|f| 0.5 * (f[0] + f[1])));
        }
        all
    }

    /// 한 주파수의 크기.
    fn at(x: &[f32], hz: f32) -> f32 {
        let (mut a, mut b) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let t = (i as f64 * hz as f64 / RATE as f64).fract() as f32;
            a += v * sin1(t);
            b += v * sin1(t + 0.25);
        }
        (a * a + b * b).sqrt() / x.len() as f32
    }

    #[test]
    fn every_key_sounds_in_tune_and_dies_away() {
        for pitch in (21..=108).step_by(3) {
            let x = ring(pitch as f32, 0.8, 3.0);
            let loud = |a: usize| (x[a..a + 4800].iter().map(|v| v * v).sum::<f32>() / 4800.0).sqrt();
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 3.0), "{pitch}");
            assert!(loud(2400) > 0.03 && loud(130_000) < 0.7 * loud(2400), "{pitch}: {} {}", loud(2400), loud(130_000));
        }
        // 가온다는 기음이 가장 크고, 센 타건은 더 밝다.
        let (soft, hard) = (ring(60.0, 0.4, 0.5), ring(60.0, 1.0, 0.5));
        assert!(at(&hard, 261.63) > at(&hard, 523.5));
        assert!(at(&hard, 1850.0) / at(&hard, 261.63) > 2.0 * at(&soft, 1850.0) / at(&soft, 261.63));
    }
}
