//! 여러 파트가 함께 쓰는 효과와 마스터.

use crate::RATE;
use crate::math::{Rng, cos1, exp2, gain, log2, sin1, soft, tan_pi};
use crate::voice::{Coef, Svf};

/// 아주 작은 값을 0으로. 메아리의 꼬리가 비정규 수가 되면 CPU가 크게 느려진다.
#[inline]
fn flush(x: f32) -> f32 {
    if x.abs() < 1e-15 { 0.0 } else { x }
}

struct Line {
    buf: Vec<f32>,
    at: usize,
}

impl Line {
    fn new(len: usize) -> Line {
        Line { buf: vec![0.0; len.max(1)], at: 0 }
    }

    /// 가장 오래된 값을 꺼내고 그 자리에 새 값을 넣는다.
    #[inline]
    fn read(&self) -> f32 {
        self.buf[self.at]
    }

    #[inline]
    fn write(&mut self, x: f32) {
        self.buf[self.at] = flush(x);
        self.at += 1;
        if self.at == self.buf.len() {
            self.at = 0;
        }
    }
}

/// 여덟 줄을 섞는 리버브.
pub struct Reverb {
    pre: Line,
    diffuse: [Line; 4],
    lines: [Line; 8],
    keep: [f32; 8],
    damp: [f32; 8],
    cut: Svf,
    low: Coef,
}

impl Reverb {
    pub fn new(seconds: f32) -> Reverb {
        let lens = [1433usize, 1601, 1867, 2053, 2251, 2399, 2617, 2797];
        Reverb {
            pre: Line::new(860),
            diffuse: [Line::new(142), Line::new(379), Line::new(107), Line::new(277)],
            lines: lens.map(Line::new),
            keep: lens.map(|n| exp2(-9.965_784 * n as f32 / RATE / seconds)),
            damp: [0.0; 8],
            cut: Svf::default(),
            low: Coef::new(230.0, 0.0),
        }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let dry = self.cut.run(&self.low, (l + r) * 0.5).2;
        let mut x = self.pre.read();
        self.pre.write(dry);
        for d in self.diffuse.iter_mut() {
            let old = d.read();
            let v = x - 0.65 * old;
            d.write(v);
            x = old + 0.65 * v;
        }
        let mut v = [0.0f32; 8];
        let mut sum = 0.0;
        for i in 0..8 {
            self.damp[i] = flush(self.damp[i] + 0.55 * (self.lines[i].read() - self.damp[i]));
            v[i] = self.damp[i] * self.keep[i];
            sum += v[i];
        }
        for i in 0..8 {
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            self.lines[i].write(v[i] - 0.25 * sum + sign * x);
        }
        (
            (v[0] - v[2] + v[4] - v[6] + 0.5 * v[1]) * 0.55,
            (v[1] - v[3] + v[5] - v[7] + 0.5 * v[0]) * 0.55,
        )
    }
}

/// 좌우를 오가는 딜레이.
pub struct Echo {
    left: Line,
    right: Line,
    low: [Svf; 2],
    high: [Svf; 2],
    soft: Coef,
    thin: Coef,
}

impl Echo {
    pub fn new(seconds: f32) -> Echo {
        let n = (seconds * RATE) as usize;
        Echo {
            left: Line::new(n),
            right: Line::new(n),
            low: [Svf::default(); 2],
            high: [Svf::default(); 2],
            soft: Coef::new(4200.0, 0.0),
            thin: Coef::new(320.0, 0.0),
        }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        let a = self.left.read();
        let b = self.right.read();
        let x = self.low[0].run(&self.soft, (l + r) * 0.5 + b * 0.42).0;
        self.left.write(self.high[0].run(&self.thin, x).2);
        let y = self.low[1].run(&self.soft, a * 0.9).0;
        self.right.write(self.high[1].run(&self.thin, y).2);
        (a, b)
    }
}

/// 파트마다 하나씩 둘 수 있는 코러스.
pub struct Chorus {
    buf: Vec<f32>,
    at: usize,
    phase: f32,
}

impl Chorus {
    pub fn new() -> Chorus {
        Chorus { buf: vec![0.0; 2048], at: 0, phase: 0.0 }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, mix: f32) -> (f32, f32) {
        self.at = (self.at + 1) & 2047;
        self.buf[self.at] = (l + r) * 0.5;
        self.phase += 0.8 / RATE;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        let a = self.tap(560.0 + 150.0 * sin1(self.phase));
        let b = self.tap(640.0 + 150.0 * cos1(self.phase));
        (l + mix * a, r + mix * b)
    }

    #[inline]
    fn tap(&self, delay: f32) -> f32 {
        let i = delay as usize;
        let f = delay - i as f32;
        let a = self.buf[(self.at + 2048 - i) & 2047];
        let b = self.buf[(self.at + 2047 - i) & 2047];
        a + (b - a) * f
    }
}

/// 올패스 여섯 단의 페이저. `turn`은 한 바퀴 안의 자리(0~1)라 박자에 맞물린다.
pub struct Phaser {
    mem: [[f32; 6]; 2],
    last: [f32; 2],
    coef: [f32; 2],
    count: usize,
}

impl Phaser {
    pub fn new() -> Phaser {
        Phaser { mem: [[0.0; 6]; 2], last: [0.0; 2], coef: [0.0; 2], count: 0 }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, turn: f32, mix: f32, back: f32) -> (f32, f32) {
        if self.count == 0 {
            self.count = 16;
            for k in 0..2 {
                // 250~4000 Hz를 옥타브로 고르게 훑는다. 좌우는 반의반 바퀴 어긋난다.
                let hz = 1000.0 * exp2(2.0 * sin1(turn + 0.25 * k as f32));
                let t = tan_pi(hz / RATE);
                self.coef[k] = (t - 1.0) / (t + 1.0);
            }
        }
        self.count -= 1;
        let mut out = [l, r];
        for k in 0..2 {
            let dry = out[k];
            let mut x = dry + self.last[k] * back.clamp(0.0, 0.9);
            for m in self.mem[k].iter_mut() {
                let y = self.coef[k] * x + *m;
                *m = flush(x - self.coef[k] * y);
                x = y;
            }
            self.last[k] = x;
            out[k] = dry + (x - dry) * 0.5 * mix;
        }
        (out[0], out[1])
    }
}

/// 아주 짧게 늦춘 소리를 되먹여 쓸고 지나가는 플랜저.
pub struct Flanger {
    buf: [Vec<f32>; 2],
    at: usize,
}

impl Flanger {
    pub fn new() -> Flanger {
        Flanger { buf: [vec![0.0; 512], vec![0.0; 512]], at: 0 }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, turn: f32, mix: f32, back: f32) -> (f32, f32) {
        self.at = (self.at + 1) & 511;
        let mut out = [l, r];
        for k in 0..2 {
            // 0.4~7 ms
            let delay = 180.0 + 160.0 * sin1(turn + 0.25 * k as f32);
            let i = delay as usize;
            let f = delay - i as f32;
            let a = self.buf[k][(self.at + 512 - i) & 511];
            let b = self.buf[k][(self.at + 511 - i) & 511];
            let wet = a + (b - a) * f;
            self.buf[k][self.at] = flush(out[k] + wet * back.clamp(0.0, 0.9));
            out[k] = (out[k] + wet * mix) / (1.0 + 0.5 * mix);
        }
        (out[0], out[1])
    }
}

/// 세 대역을 저마다의 무늬로 여닫는 게이트.
pub struct Gator {
    low: [Svf; 2],
    high: [Svf; 2],
    one: Coef,
    two: Coef,
    level: [f32; 3],
}

impl Gator {
    pub fn new() -> Gator {
        Gator { low: [Svf::default(); 2], high: [Svf::default(); 2], one: Coef::new(400.0, 0.0), two: Coef::new(2200.0, 0.0), level: [0.0; 3] }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, open: [bool; 3]) -> (f32, f32) {
        for (v, on) in self.level.iter_mut().zip(open) {
            // 여는 데 약 1.5 ms, 닫는 데 약 25 ms.
            *v = if on { *v + (1.0 - *v) * 0.014 } else { flush(*v * 0.9992) };
        }
        let mut out = [0.0; 2];
        for (k, x) in [l, r].into_iter().enumerate() {
            let low = self.low[k].run(&self.one, x).0;
            let high = self.high[k].run(&self.two, x - low).2;
            out[k] = low * self.level[0] + (x - low - high) * self.level[1] + high * self.level[2];
        }
        (out[0], out[1])
    }
}

/// 표본을 건너뛰고 눈금을 거칠게 하는 비트크러셔.
pub struct Crusher {
    held: [f32; 2],
    wait: f32,
}

impl Crusher {
    pub fn new() -> Crusher {
        Crusher { held: [0.0; 2], wait: 0.0 }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, amount: f32) -> (f32, f32) {
        self.wait -= 1.0;
        if self.wait <= 0.0 {
            self.wait += 1.0 + 15.0 * amount * amount;
            let grid = exp2(11.0 - 7.0 * amount);
            let snap = |x: f32| ((x * grid + 32768.5) as i32 - 32768) as f32 / grid;
            self.held = [snap(l), snap(r)];
        }
        let mix = (amount * 4.0).min(1.0);
        (l + (self.held[0] - l) * mix, r + (self.held[1] - r) * mix)
    }
}

/// 파트 하나의 좌우 딜레이. 원래 소리가 나는 동안에는 물러난다.
pub struct Delay {
    left: Line,
    right: Line,
    low: [Svf; 2],
    high: [Svf; 2],
    soft: Coef,
    thin: Coef,
    level: f32,
}

impl Delay {
    pub fn new(seconds: f32) -> Delay {
        let n = (seconds * RATE) as usize;
        Delay {
            left: Line::new(n),
            right: Line::new(n),
            low: [Svf::default(); 2],
            high: [Svf::default(); 2],
            soft: Coef::new(5200.0, 0.0),
            thin: Coef::new(260.0, 0.0),
            level: 0.0,
        }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, mix: f32, back: f32) -> (f32, f32) {
        let (a, b) = (self.left.read(), self.right.read());
        let x = self.low[0].run(&self.soft, (l + r) * 0.5 + b * back.clamp(0.0, 0.9)).0;
        self.left.write(self.high[0].run(&self.thin, x).2);
        let y = self.low[1].run(&self.soft, a).0;
        self.right.write(self.high[1].run(&self.thin, y).2);
        let peak = l.abs().max(r.abs());
        self.level = flush(self.level + (peak - self.level) * if peak > self.level { 0.01 } else { 0.0003 });
        let g = mix / (1.0 + 8.0 * self.level);
        (l + a * g, r + b * g)
    }
}

/// 세 대역을 따로 눌러, 큰 것은 줄이고 작은 것은 끌어올린다(OTT). 소리가 꽉 차고 앞으로 나온다.
pub struct Squash {
    low: [Svf; 2],
    high: [Svf; 2],
    one: Coef,
    two: Coef,
    level: [f32; 3],
    gain: [f32; 3],
    count: usize,
}

impl Squash {
    pub fn new() -> Squash {
        Squash {
            low: [Svf::default(); 2],
            high: [Svf::default(); 2],
            one: Coef::new(160.0, 0.0),
            two: Coef::new(2600.0, 0.0),
            level: [0.0; 3],
            gain: [1.0; 3],
            count: 0,
        }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, amount: f32) -> (f32, f32) {
        let mut out = [0.0f32; 2];
        let mut peak = [0.0f32; 3];
        for (k, x) in [l, r].into_iter().enumerate() {
            let low = self.low[k].run(&self.one, x).0;
            let high = self.high[k].run(&self.two, x - low).2;
            for (b, v) in [low, x - low - high, high].into_iter().enumerate() {
                peak[b] = peak[b].max(v.abs());
                out[k] += v * self.gain[b];
            }
        }
        for b in 0..3 {
            let rate = if peak[b] > self.level[b] { 0.02 } else { 0.0004 };
            self.level[b] = flush(self.level[b] + (peak[b] - self.level[b]) * rate);
        }
        self.count += 1;
        if self.count == 32 {
            self.count = 0;
            for (b, want) in [0.22f32, 0.2, 0.13].into_iter().enumerate() {
                // 아주 작은 소리(여운·잡음)까지 끌어올리지는 않는다.
                let ratio = want / self.level[b].max(0.015);
                self.gain[b] = exp2(log2(ratio as f64) as f32 * 0.7 * amount);
            }
        }
        (out[0], out[1])
    }
}

/// 테이프: 느린 흔들림(와우)과 빠른 떨림(플러터), 포화, 깎인 고역.
pub struct Tape {
    amount: f32,
    buf: [Vec<f32>; 2],
    at: usize,
    wow: f32,
    drift: f32,
    flutter: f32,
    dull: Coef,
    low: [Svf; 2],
}

impl Tape {
    pub fn new(amount: f32) -> Tape {
        Tape {
            amount,
            buf: [vec![0.0; 1024], vec![0.0; 1024]],
            at: 0,
            wow: 0.0,
            drift: 0.0,
            flutter: 0.0,
            dull: Coef::new(15000.0 * exp2(-1.6 * amount), 0.0),
            low: [Svf::default(); 2],
        }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        if self.amount <= 0.0 {
            return (l, r);
        }
        self.at = (self.at + 1) & 1023;
        for (phase, hz) in [(&mut self.wow, 0.55), (&mut self.drift, 0.23), (&mut self.flutter, 6.3)] {
            *phase += hz / RATE;
            if *phase >= 1.0 {
                *phase -= 1.0;
            }
        }
        // 합치면 amount 1에서 음높이가 최대 약 21센트 흔들린다.
        let delay = 300.0 + self.amount * (110.0 * sin1(self.wow) + 90.0 * sin1(self.drift) + 3.0 * sin1(self.flutter));
        let i = delay as usize;
        let f = delay - i as f32;
        let mut out = [l, r];
        // 화음이 통째로 지나가므로 세게 밀면 음끼리 섞여 지저분해진다. 봉우리만 살짝 눕힌다.
        let push = 0.4 + 0.4 * self.amount;
        for (k, x) in out.iter_mut().enumerate() {
            self.buf[k][self.at] = *x;
            let a = self.buf[k][(self.at + 1024 - i) & 1023];
            let b = self.buf[k][(self.at + 1023 - i) & 1023];
            *x = self.low[k].run(&self.dull, soft((a + (b - a) * f) * push) / push).0;
        }
        (out[0], out[1])
    }
}

/// 바이닐: 바닥에 깔린 쉭 소리와 드문드문 튀는 먼지.
pub struct Vinyl {
    amount: f32,
    rng: Rng,
    pop: [f32; 2],
    warm: Coef,
    tick: Coef,
    hiss: [Svf; 2],
    crack: [Svf; 2],
}

impl Vinyl {
    pub fn new(amount: f32) -> Vinyl {
        Vinyl {
            amount,
            rng: Rng(0x5EED_1234),
            pop: [0.0; 2],
            warm: Coef::new(1500.0, 0.0),
            tick: Coef::new(2600.0, 0.3),
            hiss: [Svf::default(); 2],
            crack: [Svf::default(); 2],
        }
    }

    #[inline]
    pub fn run(&mut self) -> (f32, f32) {
        if self.amount <= 0.0 {
            return (0.0, 0.0);
        }
        // 1초에 여덟 번쯤. 대부분 작고 가끔 크다.
        if self.rng.unit() < 8.0 / RATE {
            let size = self.rng.unit();
            let side = self.rng.unit();
            let size = 0.15 + 0.85 * size * size * size;
            self.pop = [size * (1.0 - 0.7 * side), size * (0.3 + 0.7 * side)];
        }
        let mut out = [0.0; 2];
        for k in 0..2 {
            let noise = self.rng.bipolar();
            let bed = self.hiss[k].run(&self.warm, noise).0 * 0.011;
            let spark = self.crack[k].run(&self.tick, noise * self.pop[k]).1 * 0.35;
            self.pop[k] *= 0.985;
            out[k] = (bed + spark) * self.amount;
        }
        (out[0], out[1])
    }
}

/// 드럼만 모으는 버스. 세게 누른 소리를 원래 소리에 섞고, 끝의 봉우리를 둥글게 깎는다.
/// 치는 순간은 원래 소리가, 몸통과 여운은 눌린 소리가 맡는다.
pub struct Smash {
    level: f32,
}

impl Smash {
    pub fn new() -> Smash {
        Smash { level: 0.0 }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, amount: f32) -> (f32, f32) {
        let peak = l.abs().max(r.abs());
        // 붙는 데 약 3 ms, 놓는 데 약 80 ms.
        let rate = if peak > self.level { 0.007 } else { 0.000_26 };
        self.level = flush(self.level + (peak - self.level) * rate);
        // 문턱(0.05) 위는 거의 평평하게 누른다.
        let g = amount * 2.2 * 0.05 / self.level.max(0.05) * 3.0;
        (shave(l + l * g, 0.9), shave(r + r * g, 0.9))
    }
}

/// 치는 순간만 키운다. 빠른 귀와 느린 귀가 듣는 크기의 비로 순간을 가린다.
pub struct Punch {
    fast: f32,
    slow: f32,
    gain: f32,
    /// 하이햇은 온통 치는 순간이라 함께 키우면 화음이 묻힌다. 이 아래만 키운다.
    under: Coef,
    low: [Svf; 2],
}

impl Punch {
    pub fn new() -> Punch {
        Punch { fast: 0.0, slow: 0.0, gain: 1.0, under: Coef::new(5000.0, 0.0), low: [Svf::default(); 2] }
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32, amount: f32) -> (f32, f32) {
        let (a, b) = (self.low[0].run(&self.under, l).0, self.low[1].run(&self.under, r).0);
        let peak = a.abs().max(b.abs());
        // 빠른 귀는 0.5 ms에 붙고 느린 귀는 20 ms에 붙는다. 둘 다 60 ms에 놓는다.
        self.fast = flush(self.fast + (peak - self.fast) * if peak > self.fast { 0.04 } else { 0.000_35 });
        self.slow = flush(self.slow + (peak - self.slow) * if peak > self.slow { 0.001 } else { 0.000_35 });
        // 처음에는 두 배(6 dB)까지. 낮은 몸통의 출렁임(1.3배 안쪽)에는 움직이지 않는다.
        let over = ((self.fast / (self.slow + 0.004) - 1.3) * 0.6).clamp(0.0, 1.0);
        self.gain += (1.0 + amount * over - self.gain) * 0.02;
        (l + (self.gain - 1.0) * a, r + (self.gain - 1.0) * b)
    }
}

/// `top`의 70 %까지는 그대로 두고, 그 위는 둥글게 휘어 `top`을 넘지 않는다.
#[inline]
pub fn shave(x: f32, top: f32) -> f32 {
    let knee = 0.7 * top;
    let over = x.abs() - knee;
    if over <= 0.0 {
        return x;
    }
    let room = top - knee;
    let y = knee + room * over / (over + room);
    if x < 0.0 { -y } else { y }
}

const LOOK: usize = 96;

/// 묶어 주는 압축과, 천장을 넘지 않게 미리 보고 누르는 리미터.
pub struct Master {
    rumble: [Svf; 2],
    floor: Coef,
    power: f32,
    delay: [[f32; 2]; LOOK],
    past: [f32; LOOK],
    sum: f64,
    at: usize,
    held: f32,
    wait: usize,
    /// 이보다 큰 봉우리는 리미터에 닿기 전에 깎는다. 0이면 깎지 않는다.
    pub top: f32,
    /// 가장 많이 눌린 정도(배율).
    pub deepest: f32,
}

pub const CEILING: f32 = 0.88;

impl Master {
    pub fn new() -> Master {
        Master {
            rumble: [Svf::default(); 2],
            floor: Coef::new(28.0, 0.0),
            power: 0.0,
            delay: [[0.0; 2]; LOOK],
            past: [1.0; LOOK],
            sum: LOOK as f64,
            at: 0,
            held: 1.0,
            wait: 0,
            top: 0.0,
            deepest: 1.0,
        }
    }

    /// 압축까지. 음량을 맞추기 전의 소리다.
    #[inline]
    pub fn glue(&mut self, l: f32, r: f32) -> (f32, f32) {
        let l = self.rumble[0].run(&self.floor, l).2;
        let r = self.rumble[1].run(&self.floor, r).2;
        let p = l * l + r * r;
        self.power += (p - self.power) * if p > self.power { 0.002 } else { 0.000_15 };
        // 문턱(0.06) 위에서 약 1.7:1.
        let over = self.power / 0.06;
        let g = if over > 1.0 { 1.0 / over.sqrt().sqrt().sqrt().max(1.0) / (1.0 + 0.04 * (over - 1.0).min(4.0)) } else { 1.0 };
        (l * g, r * g)
    }

    #[inline]
    pub fn limit(&mut self, l: f32, r: f32) -> (f32, f32) {
        let (l, r) = if self.top > 0.0 { (shave(l, self.top), shave(r, self.top)) } else { (l, r) };
        let peak = l.abs().max(r.abs());
        let need = if peak > CEILING { CEILING / peak } else { 1.0 };
        if need <= self.held {
            self.held = need;
            self.wait = LOOK;
        } else if self.wait > 0 {
            self.wait -= 1;
        } else {
            self.held = (self.held + (1.0 - self.held) * 0.0006).min(need);
        }
        let out = self.delay[self.at];
        self.delay[self.at] = [l, r];
        self.sum += self.held as f64 - self.past[self.at] as f64;
        self.past[self.at] = self.held;
        self.at = (self.at + 1) % LOOK;
        let g = (self.sum / LOOK as f64) as f32;
        self.deepest = self.deepest.min(g);
        ((out[0] * g).clamp(-CEILING, CEILING), (out[1] * g).clamp(-CEILING, CEILING))
    }
}

/// 곡 전체를 쥐는 손: 가파른 로우패스와 하이패스, 되풀이, 테이프 멈춤.
pub struct Hand {
    low: [Svf; 4],
    high: [Svf; 4],
    lows: [Coef; 2],
    highs: [Coef; 2],
    lp: f32,
    hp: f32,
    res: f32,
    vol: f32,
    want: f32,
    /// 지나온 소리. 되풀이와 멈춤이 여기서 읽는다.
    past: Vec<[f32; 2]>,
    at: usize,
    rep: usize,
    since: usize,
    stop: f32,
    lag: f32,
    out: [f32; 2],
    /// 이어 붙인 자리의 턱을 녹이는 값.
    step: [f32; 2],
    mode: u8,
}

/// 되돌아볼 수 있는 표본 수(5초 남짓).
const PAST: usize = 262_144;

impl Hand {
    pub fn new() -> Hand {
        let open = Coef::new(20000.0, 0.0);
        Hand {
            low: [Svf::default(); 4],
            high: [Svf::default(); 4],
            lows: [open; 2],
            highs: [Coef::new(12.0, 0.0); 2],
            lp: 0.0,
            hp: 0.0,
            res: 0.0,
            vol: 1.0,
            want: 1.0,
            past: vec![[0.0; 2]; PAST],
            at: 0,
            rep: 0,
            since: 0,
            stop: 0.0,
            lag: 0.0,
            out: [0.0; 2],
            step: [0.0; 2],
            mode: 0,
        }
    }

    /// 이 블록의 손잡이. `cell`은 한 칸의 표본 수.
    pub fn turn(&mut self, lp: f32, hp: f32, res: f32, vol: f32, rep: f32, stop: f32, cell: f64) {
        self.lp = lp;
        self.hp = hp;
        self.res = res.clamp(0.0, 1.0);
        self.lows = pair(if lp > 0.0 { lp } else { 20000.0 }, self.res);
        self.highs = pair(if hp > 0.0 { hp } else { 12.0 }, if hp > 60.0 { self.res * 0.7 } else { 0.0 });
        self.want = if vol <= -59.0 { 0.0 } else { gain(vol) };
        let rep = ((rep as f64 * cell) as usize).min(PAST - 1);
        if rep > 0 && self.rep == 0 {
            self.since = 0;
        }
        self.rep = rep;
        self.stop = stop.clamp(0.0, 1.0);
        if self.stop <= 0.0 {
            self.lag = 0.0;
        }
    }

    #[inline]
    fn read(&self, back: f32) -> [f32; 2] {
        let whole = back as usize;
        let x = back - whole as f32;
        let a = self.past[(self.at + PAST - whole) % PAST];
        let b = self.past[(self.at + PAST - whole - 1) % PAST];
        [a[0] + (b[0] - a[0]) * x, a[1] + (b[1] - a[1]) * x]
    }

    #[inline]
    pub fn run(&mut self, l: f32, r: f32) -> (f32, f32) {
        self.at = (self.at + 1) % PAST;
        self.past[self.at] = [l, r];
        let mut x = [l, r];
        let mut mode = 0;
        if self.stop > 0.0 {
            self.lag = (self.lag + self.stop).min((PAST - 3) as f32);
            // 다 멈추면 소리도 없다.
            let left = ((1.0 - self.stop) * 6.0).min(1.0);
            let y = self.read(self.lag);
            x = [y[0] * left, y[1] * left];
            mode = 1;
        } else if self.rep > 0 {
            let turns = self.since / self.rep;
            if turns > 0 {
                // 처음 친 한 토막으로 되돌아간다.
                x = self.read(((turns * self.rep).min(PAST - 2)) as f32);
            }
            self.since += 1;
            mode = 2 + (turns % 250) as u8;
        }
        if mode != self.mode {
            self.mode = mode;
            self.step = [self.out[0] - x[0], self.out[1] - x[1]];
        }
        self.out = [0, 1].map(|k| x[k] + self.step[k]);
        self.step = self.step.map(|s| s * 0.985);
        let mut y = self.out;
        let ease = 1.0 - 0.45 * self.res;
        for k in 0..2 {
            let a = self.low[2 * k].run(&self.lows[0], y[k] * if self.lp > 0.0 { ease } else { 1.0 }).0;
            let a = self.low[2 * k + 1].run(&self.lows[1], a).0;
            if self.lp > 0.0 {
                y[k] = if self.res > 0.0 { 1.3 * soft(a / 1.3) } else { a };
            }
            let b = self.high[2 * k].run(&self.highs[0], y[k]).2;
            let b = self.high[2 * k + 1].run(&self.highs[1], b).2;
            if self.hp > 0.0 {
                y[k] = b;
            }
        }
        self.vol += (self.want - self.vol) * 0.004;
        (y[0] * self.vol, y[1] * self.vol)
    }
}

impl Default for Hand {
    fn default() -> Self {
        Hand::new()
    }
}

/// 24 dB/옥타브로 이어 쓸 두 필터. 공명은 첫 단에만 준다.
pub fn pair(hz: f32, res: f32) -> [Coef; 2] {
    [Coef::new(hz, res), Coef::new(hz, 0.0)]
}
