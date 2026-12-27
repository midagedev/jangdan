//! 사람 귀에 맞춘 음량(ITU-R BS.1770, 48 kHz).

use crate::math::power_db;

#[derive(Clone, Copy, Default)]
struct Weigh {
    z: [f64; 4],
}

impl Weigh {
    #[inline]
    fn run(&mut self, x: f64) -> f64 {
        let y = 1.535_124_859_586_97 * x + self.z[0];
        self.z[0] = -2.691_696_189_406_38 * x + 1.690_659_293_182_41 * y + self.z[1];
        self.z[1] = 1.198_392_810_852_85 * x - 0.732_480_774_215_85 * y;
        let w = y + self.z[2];
        self.z[2] = -2.0 * y + 1.990_047_454_833_98 * w + self.z[3];
        self.z[3] = y - 0.990_072_250_366_21 * w;
        w
    }
}

const HOP: usize = 4800;

#[derive(Default)]
pub struct Meter {
    ears: [Weigh; 2],
    sum: f64,
    n: usize,
    /// 0.1초마다의 에너지.
    hops: Vec<f64>,
}

impl Meter {
    pub fn new() -> Meter {
        Meter::default()
    }

    pub fn feed(&mut self, frames: &[f32]) {
        // 쉬는 파트. 거르개의 여운까지 가라앉았으면 시간만 센다.
        if self.ears.iter().all(|e| e.z.iter().all(|z| z.abs() < 1e-9)) && frames.iter().all(|x| *x == 0.0) {
            self.ears = Default::default();
            let mut left = frames.len() / 2;
            while left > 0 {
                let step = left.min(HOP - self.n);
                self.n += step;
                left -= step;
                if self.n == HOP {
                    self.hops.push(self.sum / HOP as f64);
                    self.sum = 0.0;
                    self.n = 0;
                }
            }
            return;
        }
        for f in frames.chunks_exact(2) {
            let l = self.ears[0].run(f[0] as f64);
            let r = self.ears[1].run(f[1] as f64);
            self.sum += l * l + r * r;
            self.n += 1;
            if self.n == HOP {
                self.hops.push(self.sum / HOP as f64);
                self.sum = 0.0;
                self.n = 0;
            }
        }
    }

    /// 전체 음량(LUFS). 조용한 곳은 규격대로 빼고 잰다.
    pub fn integrated(&self) -> f64 {
        self.between(0.0, 1e9)
    }

    /// `from`초부터 `to`초까지의 음량.
    pub fn between(&self, from: f64, to: f64) -> f64 {
        let a = ((from * 10.0) as usize).min(self.hops.len());
        let b = ((to * 10.0) as usize).min(self.hops.len());
        let blocks: Vec<f64> = self.hops[a..b.max(a)].windows(4).map(|w| (w[0] + w[1] + w[2] + w[3]) / 4.0).collect();
        let mean = |floor: f64| {
            let (mut sum, mut n) = (0.0, 0);
            for b in &blocks {
                if *b > floor {
                    sum += b;
                    n += 1;
                }
            }
            if n == 0 { 0.0 } else { sum / n as f64 }
        };
        let gate = 1.172_2e-7; // -70 LUFS
        let first = mean(gate);
        if first <= 0.0 {
            return -99.0;
        }
        power_db(mean((first * 0.1).max(gate))) - 0.691
    }
}
