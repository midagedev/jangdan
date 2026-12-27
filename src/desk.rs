//! 믹싱 탁자: 파트의 색을 고르고, 주인공에게 자리를 비켜 주고, 마스터의 색과 폭을 다듬는다.

use crate::RATE;
use crate::math::{cos1, exp2, gain, log2, sin1};
use crate::voice::{Coef, Svf};

/// 종 모양 이득의 가운데에서 대역 출력에 곱하는 값(`Coef::new(_, 0.0)`의 감쇠).
const BELL: f32 = 1.42;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Under,
    Bell,
    Over,
}

/// 좌우 한 쌍의 EQ 한 칸. 이득이 0 dB면 들어온 그대로다.
struct Band {
    kind: Kind,
    at: Coef,
    more: f32,
    s: [Svf; 2],
}

impl Band {
    fn new(kind: Kind, hz: f32, db: f32) -> Band {
        Band { kind, at: Coef::new(hz, 0.0), more: gain(db) - 1.0, s: [Svf::default(); 2] }
    }

    #[inline]
    fn run(&mut self, k: usize, x: f32) -> f32 {
        let (low, band, high) = self.s[k].run(&self.at, x);
        x + self.more
            * match self.kind {
                Kind::Under => low,
                Kind::Bell => band * BELL,
                Kind::Over => high,
            }
    }
}

/// EQ 여러 칸. 0 dB인 칸은 두지 않는다.
pub struct Tone {
    bands: Vec<Band>,
}

impl Tone {
    /// 마스터: 다섯 자리(`EDGES`가 나눈 대역)의 이득(dB).
    pub fn master(db: &[f32; 5]) -> Option<Tone> {
        let at = [(Kind::Under, 100.0), (Kind::Bell, 230.0), (Kind::Bell, 800.0), (Kind::Bell, 3100.0), (Kind::Over, 6500.0)];
        Tone::of(at.into_iter().zip(db).map(|((kind, hz), db)| (kind, hz, *db)).collect())
    }

    /// 파트: 뭉치는 자리, 앞으로 나오는 자리, 반짝이는 자리의 이득(dB).
    pub fn part(mud: f32, pres: f32, shine: f32) -> Option<Tone> {
        Tone::of(vec![(Kind::Bell, 330.0, mud), (Kind::Bell, 3200.0, pres), (Kind::Over, 7500.0, shine)])
    }

    fn of(list: Vec<(Kind, f32, f32)>) -> Option<Tone> {
        let bands: Vec<Band> = list.into_iter().filter(|b| b.2 != 0.0).map(|(k, hz, db)| Band::new(k, hz, db)).collect();
        if bands.is_empty() { None } else { Some(Tone { bands }) }
    }

    #[inline]
    pub fn run(&mut self, mut l: f32, mut r: f32) -> (f32, f32) {
        for b in self.bands.iter_mut() {
            l = b.run(0, l);
            r = b.run(1, r);
        }
        (l, r)
    }
}

/// 주인공이 울리는 동안 그 자리(약 800~5000 Hz)만 비켜 준다.
pub struct Give {
    at: Coef,
    s: [Svf; 2],
    /// 이 파트가 그 자리에서 내는 크기.
    level: f32,
    more: f32,
}

/// 주인공 자리의 크기를 재는 귀. 붙는 데 약 10 ms, 놓는 데 약 150 ms.
pub struct Ear {
    at: Coef,
    s: Svf,
    pub level: f32,
}

#[inline]
fn follow(level: f32, x: f32) -> f32 {
    level + (x - level) * if x > level { 0.002 } else { 0.000_14 } + 1e-20
}

impl Ear {
    pub fn new() -> Ear {
        Ear { at: Coef::new(2000.0, 0.0), s: Svf::default(), level: 0.0 }
    }

    #[inline]
    pub fn hear(&mut self, x: f32) {
        self.level = follow(self.level, (self.s.run(&self.at, x).1 * BELL).abs());
    }
}

impl Give {
    pub fn new() -> Give {
        Give { at: Coef::new(2000.0, 0.0), s: [Svf::default(); 2], level: 0.0, more: 0.0 }
    }

    /// 블록마다 한 번: 주인공이 이 파트보다 클수록 `amount * 9` dB까지 내린다.
    pub fn aim(&mut self, front: f32, amount: f32) {
        let share = front / (front + self.level + 1e-4);
        self.more = gain(-9.0 * amount * share) - 1.0;
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let a = self.s[0].run(&self.at, l).1 * BELL;
        let b = self.s[1].run(&self.at, r).1 * BELL;
        self.level = follow(self.level, a.abs().max(b.abs()));
        (l + self.more * a, r + self.more * b)
    }
}

/// 세 대역을 따로 고르는 마스터 압축. 저마다의 평소 크기를 기준으로 튀면 누르고 꺼지면 조금 올린다.
pub struct Bands {
    low: [Svf; 2],
    high: [Svf; 2],
    one: Coef,
    two: Coef,
    fast: [f32; 3],
    slow: [f32; 3],
    gain: [f32; 3],
    count: usize,
    amount: f32,
}

impl Bands {
    pub fn new(amount: f32) -> Bands {
        Bands {
            low: [Svf::default(); 2],
            high: [Svf::default(); 2],
            one: Coef::new(140.0, 0.0),
            two: Coef::new(3500.0, 0.0),
            fast: [0.0; 3],
            slow: [0.0; 3],
            gain: [1.0; 3],
            count: 0,
            amount,
        }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let mut out = [0.0f32; 2];
        let mut power = [0.0f32; 3];
        for (k, x) in [l, r].into_iter().enumerate() {
            let low = self.low[k].run(&self.one, x).0;
            let high = self.high[k].run(&self.two, x - low).2;
            for (b, v) in [low, x - low - high, high].into_iter().enumerate() {
                power[b] += v * v;
                out[k] += v * self.gain[b];
            }
        }
        for b in 0..3 {
            // 빠른 쪽은 약 8 ms에 붙고 90 ms에 놓는다. 느린 쪽은 약 2초의 평균이다.
            self.fast[b] += (power[b] - self.fast[b]) * if power[b] > self.fast[b] { 0.0026 } else { 0.000_23 } + 1e-20;
            let rate = if self.slow[b] < 1e-6 { 0.001 } else { 0.000_01 };
            self.slow[b] += (power[b] - self.slow[b]) * rate + 1e-20;
        }
        self.count += 1;
        if self.count == 32 {
            self.count = 0;
            for b in 0..3 {
                if self.slow[b] < 1e-7 {
                    self.gain[b] = 1.0;
                    continue;
                }
                let over = 3.010_3 * log2((self.fast[b] / self.slow[b]).max(1e-6) as f64) as f32 - 3.0;
                // 위로는 약 2:1, 아래로는 3 dB까지만 올린다. 완전히 빈 자리는 그대로 둔다.
                let db = if over > 0.0 {
                    -0.5 * over
                } else if over > -18.0 {
                    (-0.25 * over).min(3.0)
                } else {
                    (3.0 + (over + 18.0) * 0.25).max(0.0)
                };
                let want = exp2(db * self.amount * 0.166_096_4);
                self.gain[b] += (want - self.gain[b]) * 0.25;
            }
        }
        (out[0], out[1])
    }
}

/// 저음은 가운데로 모으고 고음은 옆으로 편다. 편 것은 모노로 합치면 사라진다.
pub struct Width {
    low: [Svf; 2],
    under: Coef,
    top: Svf,
    over: Coef,
    lines: [([f32; 512], usize, usize); 3],
    wide: f32,
    pub mono: bool,
}

impl Width {
    pub fn new(mono: f32, wide: f32) -> Width {
        Width {
            low: [Svf::default(); 2],
            under: Coef::new(mono.max(20.0), 0.0),
            top: Svf::default(),
            over: Coef::new(4200.0, 0.0),
            lines: [([0.0; 512], 0, 113), ([0.0; 512], 0, 271), ([0.0; 512], 0, 419)],
            wide,
            mono: mono > 0.0,
        }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let mid = (l + r) * 0.5;
        let mut side = (l - r) * 0.5;
        if self.mono {
            side = self.low[0].run(&self.under, side).2;
            side = self.low[1].run(&self.under, side).2;
        }
        if self.wide > 0.0 {
            // 올패스 셋을 지나면 색은 같고 때만 흩어진다.
            let mut x = self.top.run(&self.over, mid).2;
            for (buf, at, len) in self.lines.iter_mut() {
                let old = buf[*at];
                let new = x + 0.6 * old;
                buf[*at] = new;
                *at = (*at + 1) % *len;
                x = old - 0.6 * new;
            }
            side += self.wide * x;
        }
        (mid + side, mid - side)
    }
}

/// 마스터의 색을 재고 맞추는 다섯 대역의 경계(Hz).
pub const EDGES: [f32; 6] = [30.0, 120.0, 400.0, 1600.0, 6000.0, 16000.0];

const FRAME: usize = 4096;

/// 큰 대목의 대역별 크기를 잰다.
pub struct Spectrum {
    hold: Vec<[f32; 2]>,
    seen: Vec<[f64; 5]>,
    skip: usize,
}

impl Spectrum {
    pub fn new() -> Spectrum {
        Spectrum { hold: Vec::with_capacity(FRAME), seen: Vec::new(), skip: 0 }
    }

    pub fn feed(&mut self, buf: &[f32]) {
        for f in buf.chunks_exact(2) {
            // 창 하나를 재고 셋을 건너뛴다. 곡 전체의 색에는 이만하면 된다.
            if self.skip > 0 {
                self.skip -= 1;
                continue;
            }
            self.hold.push([f[0], f[1]]);
            if self.hold.len() == FRAME {
                self.look();
                self.hold.clear();
                self.skip = 3 * FRAME;
            }
        }
    }

    fn look(&mut self) {
        // 좌우를 실수부와 허수부에 넣으면 대역의 힘은 둘의 합이다.
        let mut x: Vec<[f32; 2]> = Vec::with_capacity(FRAME);
        for (i, f) in self.hold.iter().enumerate() {
            let w = 0.5 - 0.5 * cos1(i as f32 / FRAME as f32);
            x.push([f[0] * w, f[1] * w]);
        }
        fft(&mut x);
        let mut sum = [0.0f64; 5];
        for (i, v) in x.iter().enumerate().skip(1) {
            let hz = i.min(FRAME - i) as f32 * RATE / FRAME as f32;
            for b in 0..5 {
                if hz >= EDGES[b] && hz < EDGES[b + 1] {
                    sum[b] += (v[0] * v[0] + v[1] * v[1]) as f64;
                }
            }
        }
        self.seen.push(sum);
    }

    /// 가장 큰 5분의 2의 평균: 전체에 대한 다섯 대역의 크기(dB).
    pub fn bands(&self) -> [f64; 5] {
        let mut all = self.seen.clone();
        all.sort_by(|a, b| b.iter().sum::<f64>().total_cmp(&a.iter().sum::<f64>()));
        let n = (all.len() * 2 / 5).max(1).min(all.len());
        let mut sum = [1e-12f64; 5];
        for v in &all[..n] {
            for b in 0..5 {
                sum[b] += v[b];
            }
        }
        let whole: f64 = sum.iter().sum();
        sum.map(|v| 3.010_299_956 * log2(v / whole))
    }
}

/// 제자리 푸리에 변환. 길이는 2의 거듭제곱.
fn fft(x: &mut [[f32; 2]]) {
    let n = x.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            x.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        for k in 0..half {
            let turn = k as f32 / len as f32;
            let (c, s) = (cos1(turn), -sin1(turn));
            let mut i = k;
            while i < n {
                let (a, b) = (x[i], x[i + half]);
                let t = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
                x[i] = [a[0] + t[0], a[1] + t[1]];
                x[i + half] = [a[0] - t[0], a[1] - t[1]];
                i += len;
            }
        }
        len *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(hz: f32, n: usize) -> Vec<f32> {
        (0..n).map(|i| 0.3 * sin1((i as f64 * hz as f64 / RATE as f64).fract() as f32)).collect()
    }

    fn db(a: &[f32], b: &[f32]) -> f64 {
        let p = |x: &[f32]| x[x.len() / 2..].iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>();
        3.010_3 * log2(p(a) / p(b))
    }

    #[test]
    fn a_tone_moves_only_its_own_band() {
        for (k, hz) in [40.0, 230.0, 800.0, 3100.0, 12000.0].into_iter().enumerate() {
            let mut want = [0.0; 5];
            want[k] = 4.0;
            let mut t = Tone::master(&want).unwrap();
            let x = wave(hz, 48000);
            let y: Vec<f32> = x.iter().map(|v| t.run(*v, *v).0).collect();
            assert!((db(&y, &x) - 4.0).abs() < 0.6, "{hz}: {}", db(&y, &x));
        }
        assert!(Tone::master(&[0.0; 5]).is_none());
    }

    #[test]
    fn the_spectrum_finds_the_band() {
        for (k, hz) in [60.0, 250.0, 900.0, 3000.0, 9000.0].into_iter().enumerate() {
            let mut s = Spectrum::new();
            let x: Vec<f32> = wave(hz, 40000).iter().flat_map(|v| [*v, *v]).collect();
            s.feed(&x);
            let b = s.bands();
            assert!(b[k] > -0.1 && (0..5).all(|j| j == k || b[j] < -30.0), "{hz}: {b:?}");
        }
    }

    #[test]
    fn width_gathers_the_low_and_vanishes_in_mono() {
        let (low, high) = (wave(50.0, 48000), wave(9000.0, 48000));
        let mut w = Width::new(140.0, 0.5);
        let out: Vec<(f32, f32)> = low.iter().zip(&high).map(|(a, b)| w.run(a + b, -a + b)).collect();
        let side: Vec<f32> = out.iter().map(|o| (o.0 - o.1) * 0.5).collect();
        let mid: Vec<f32> = out.iter().map(|o| (o.0 + o.1) * 0.5).collect();
        // 저음의 옆소리는 사라지고 고음의 옆소리가 그 자리에 있다.
        assert!((db(&side, &high) + 6.0).abs() < 1.0, "{}", db(&side, &high));
        assert!(db(&mid, &high).abs() < 0.01);
    }

    #[test]
    fn giving_way_only_when_the_front_sounds() {
        let x = wave(2000.0, 48000);
        for (front, want) in [(0.0, 0.0), (3.0, -8.5)] {
            let mut g = Give::new();
            let y: Vec<f32> = x
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    if i % 128 == 0 {
                        g.aim(front, 1.0);
                    }
                    g.run(*v, *v).0
                })
                .collect();
            assert!((db(&y, &x) - want).abs() < 0.8, "{front}: {}", db(&y, &x));
        }
    }

    #[test]
    fn the_bands_calm_a_jump_and_leave_a_steady_sound() {
        let mut b = Bands::new(1.0);
        let x = wave(1000.0, 96000);
        let still: Vec<f32> = x.iter().map(|v| b.run(*v, *v).0).collect();
        assert!(db(&still, &x).abs() < 1.5, "{}", db(&still, &x));
        let jump: Vec<f32> = x[..9600].iter().map(|v| b.run(4.0 * v, 4.0 * v).0).collect();
        let raw: Vec<f32> = x[..9600].iter().map(|v| 4.0 * v).collect();
        assert!(db(&jump, &raw) < -2.0, "{}", db(&jump, &raw));
    }
}
