//! 성우처럼 부르는 목소리의 입 모양. `sing`의 자음과 박자는 그대로 쓰고, 모음의 음색만 여기서 낸다.
//!
//! 배음을 하나씩 더한다. 모음마다 주파수별 크기를 적어 두고, 입이 움직이는 동안에는 공명 자리에 맞춰 그 모양을 늘이고 줄인다.
//! 또렷하게 들리는 까닭은 4~5 kHz의 윤기와, 2 kHz 아래가 깨끗하고 위에서만 새는 숨이다.

use crate::RATE;
use crate::math::{Rng, cos1, decay, gain, log2, sin1};
use crate::voice::{CONTROL, Coef, Svf};

const MOST: usize = 56;
const TOP: f32 = 13000.0;
const GRID: f32 = 50.0;
const CELLS: usize = 330;

/// 아 이 우 에 오 어 으, 콧소리의 공명 자리(Hz).
pub const PLACE: [[f32; 5]; 8] = [
    [880.0, 1450.0, 2900.0, 4200.0, 5300.0],
    [350.0, 3000.0, 3600.0, 4400.0, 5500.0],
    [420.0, 1800.0, 2800.0, 4100.0, 5300.0],
    [560.0, 2700.0, 3300.0, 4300.0, 5400.0],
    [600.0, 1080.0, 2900.0, 4200.0, 5300.0],
    [720.0, 1250.0, 2900.0, 4200.0, 5300.0],
    [420.0, 1550.0, 2800.0, 4100.0, 5300.0],
    [300.0, 1350.0, 2600.0, 3900.0, 5200.0],
];

const HZ: [f32; 20] = [200.0, 400.0, 520.0, 660.0, 800.0, 950.0, 1150.0, 1400.0, 1700.0, 2050.0, 2450.0, 2900.0, 3400.0, 4000.0, 4700.0, 5500.0, 6500.0, 8000.0, 10000.0, 16000.0];
/// 그 모음의 크기(dB).
const SHAPE: [[f32; 20]; 8] = [
    [-9.0, -8.0, -6.0, -4.0, -3.0, -4.0, -6.0, -8.0, -13.0, -19.0, -26.0, -29.0, -34.0, -31.0, -34.0, -40.0, -45.0, -50.0, -55.0, -66.0],
    [-2.0, 0.0, -5.0, -11.0, -18.0, -24.0, -32.0, -38.0, -42.0, -42.0, -38.0, -28.0, -28.0, -27.0, -33.0, -40.0, -46.0, -54.0, -57.0, -68.0],
    [-2.0, 0.0, -3.0, -7.0, -12.0, -17.0, -22.0, -25.0, -22.0, -23.0, -30.0, -40.0, -46.0, -39.0, -44.0, -45.0, -50.0, -58.0, -60.0, -70.0],
    [-6.0, -3.0, -1.0, -2.0, -6.0, -12.0, -20.0, -28.0, -30.0, -29.0, -22.0, -17.0, -25.0, -29.0, -34.0, -40.0, -46.0, -54.0, -57.0, -68.0],
    [-8.0, -5.0, -3.0, -2.0, -3.0, -4.0, -6.0, -16.0, -27.0, -36.0, -42.0, -46.0, -50.0, -43.0, -44.0, -50.0, -53.0, -60.0, -62.0, -70.0],
    [-8.0, -6.0, -4.0, -2.0, -3.0, -4.0, -6.0, -11.0, -20.0, -28.0, -34.0, -36.0, -42.0, -37.0, -39.0, -45.0, -49.0, -55.0, -58.0, -68.0],
    [-2.0, 0.0, -3.0, -7.0, -12.0, -17.0, -21.0, -22.0, -24.0, -30.0, -34.0, -36.0, -42.0, -39.0, -44.0, -46.0, -50.0, -58.0, -60.0, -70.0],
    [0.0, -4.0, -12.0, -18.0, -22.0, -24.0, -25.0, -26.0, -32.0, -36.0, -34.0, -38.0, -46.0, -48.0, -52.0, -58.0, -62.0, -68.0, -72.0, -80.0],
];

pub struct Act {
    /// 모음마다 섞인 정도. 입이 옮겨 가는 동안 두셋이 겹친다.
    mix: [f32; 8],
    shape: Vec<Vec<f32>>,
    phase: f32,
    long: f32,
    amp: [f32; MOST],
    shake: [f32; MOST],
    next: usize,
    even: f32,
    band: [Svf; 4],
}

/// 이 순간의 목과 입.
pub struct Mouth<'a> {
    pub inc: f32,
    /// 지금 공명 자리.
    pub now: &'a [f32; 5],
    pub vowel: usize,
    /// 콧소리나 닫힌 입으로 울리는 중인가.
    pub shut: bool,
    /// 모음으로 옮겨 가는 시정수(초).
    pub open: f32,
    pub throat: f32,
    pub vel: f32,
    /// 성대가 울리는 크기와 새는 숨, 이 토막의 처음과 끝.
    pub hum: [f32; 2],
    pub puff: [f32; 2],
    pub husk: f32,
}

impl Act {
    pub fn new(vowel: usize) -> Act {
        let mut mix = [0.0; 8];
        mix[vowel.min(7)] = 1.0;
        let shape = SHAPE
            .iter()
            .map(|v| {
                let mut k = 0;
                (0..CELLS)
                    .map(|i| {
                        let hz = (i as f32 * GRID).max(100.0);
                        while k + 2 < HZ.len() && HZ[k + 1] < hz {
                            k += 1;
                        }
                        v[k] + (v[k + 1] - v[k]) * ((log2((hz / HZ[k]) as f64) / log2((HZ[k + 1] / HZ[k]) as f64)) as f32).max(0.0)
                    })
                    .collect()
            })
            .collect();
        Act { mix, shape, phase: 0.0, long: 1.0, amp: [0.0; MOST], shake: [0.0; MOST], next: 0, even: 0.0, band: [Svf::default(); 4] }
    }

    pub fn play(&mut self, m: &Mouth, rng: &mut Rng, out: &mut [f32; CONTROL]) {
        const DT: f32 = CONTROL as f32 / RATE;
        let go = 1.0 - decay(DT, if m.shut { 0.008 } else { m.open });
        let to = if m.shut { 7 } else { m.vowel };
        for (k, w) in self.mix.iter_mut().enumerate() {
            *w += (if k == to { 1.0 } else { 0.0 } - *w) * go;
        }
        let hz = m.inc * RATE;
        // 음높이가 첫 공명을 넘으면 입을 더 벌려 따라간다.
        let mut now = *m.now;
        for n in now.iter_mut() {
            *n *= m.throat;
        }
        now[0] = now[0].max(hz * 0.96);
        now[1] = now[1].max(now[0] + 200.0);
        now[2] = now[2].max(now[1] + 200.0);
        now[3] = now[3].max(now[2] + 200.0);
        let count = ((TOP / hz) as usize).clamp(1, MOST);
        let mut to = [0.0f32; MOST];
        let mut power = 0.0;
        // 세게 부르면 위가 밝아진다.
        let bright = 13.0 * (m.vel - 0.72);
        for (v, w) in self.mix.iter().enumerate().filter(|x| *x.1 > 0.02) {
            let place = &PLACE[v];
            let (mut k, mut low, mut from) = (0, 0.0, 0.0);
            for (n, to) in to[..count].iter_mut().enumerate() {
                let f = hz * (n + 1) as f32;
                // 지금 공명 자리에 있는 소리가 그 모음의 공명 자리에서 읽히도록 자를 늘이고 줄인다.
                while k < 4 && f > now[k] {
                    (low, from) = (now[k], place[k]);
                    k += 1;
                }
                let (high, till) = if k < 4 { (now[k], place[k]) } else { (15000.0, 15000.0) };
                let x = (from + (f - low) / (high - low).max(50.0) * (till - from)) / GRID;
                let x = x.min((CELLS - 2) as f32);
                let i = x as usize;
                let s = &self.shape[v];
                *to += w * (s[i] + (s[i + 1] - s[i]) * (x - i as f32));
            }
        }
        for (k, a) in to[..count].iter_mut().enumerate() {
            let f = hz * (k + 1) as f32;
            *a = gain(*a + self.shake[k] + bright * ((f - 900.0) / 2200.0).clamp(0.0, 1.0));
            power += *a * *a;
        }
        let even = 1.0 / power.max(1e-6).sqrt();
        self.even += (even - self.even) * if self.even == 0.0 { 1.0 } else { 1.0 - decay(DT, 0.05) };
        let level = self.even * (0.35 + 0.65 * m.vel) * 0.55;
        self.shake[self.next] += (1.5 * rng.bipolar() - self.shake[self.next]) * 0.35;
        self.next = (self.next + 1) % count;
        let step = 1.0 / CONTROL as f32;
        let mut by = [0.0f32; MOST];
        for k in 0..MOST {
            by[k] = (to[k] * level * m.hum[1] - self.amp[k]) * step;
        }
        let live = MOST.min(count + 4);
        let air = [Coef::new(now[1].min(4000.0), 0.6), Coef::new(now[2].min(4500.0), 0.6), Coef::new(4700.0, 0.55), Coef::new(10500.0, 0.3)];
        for (i, o) in out.iter_mut().enumerate() {
            let x = (i + 1) as f32 * step;
            self.phase += m.inc * self.long;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                self.long = 1.0 + 0.003 * rng.bipolar();
            }
            let (mut s, mut was) = (sin1(self.phase), 0.0f32);
            let two = 2.0 * cos1(self.phase);
            let mut y = 0.0;
            for (a, b) in self.amp[..live].iter_mut().zip(&by) {
                *a += b;
                y += *a * s;
                (was, s) = (s, two * s - was);
            }
            let hum = m.hum[0] + (m.hum[1] - m.hum[0]) * x;
            let puff = m.puff[0] + (m.puff[1] - m.puff[0]) * x;
            // 성대가 열려 있는 동안 숨이 샌다. 자음 뒤의 숨은 입 모양대로 울린다.
            let n = rng.bipolar();
            let leak = n * m.husk * hum * (0.4 + 0.6 * m.vel) * if self.phase < 0.6 { 1.0 } else { 0.4 };
            let puff = n * puff * 0.5;
            for (b, (c, (g, q))) in self.band.iter_mut().zip(air.iter().zip([(0.012, 0.5), (0.014, 0.4), (0.075, 0.3), (0.085, 0.16)])) {
                y += b.run(c, leak * g + puff * q).1;
            }
            *o = y;
        }
        for a in self.amp[live..].iter_mut() {
            *a = 0.0;
        }
    }
}
