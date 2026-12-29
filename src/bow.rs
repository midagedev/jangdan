//! 활로 켜는 현. 톱니꼴로 달라붙고 미끄러지는 줄을 나무 몸통에 통과시킨다.
//!
//! 녹음을 쓰지 않는다. 몸통은 울림 스물여덟 개를 나란히 둔 것으로, 자리와 크기는 실제 바이올린의 배음을 재서 정했다.
//! 비브라토가 배음을 이 울림들 위로 오르내리게 하므로 배음마다 크기가 따로 흔들린다. 현이 살아 있게 들리는 까닭의 절반이 이것이다.
//! 나머지 절반은 활이다: 한 바퀴마다 조금씩 다른 길이, 미끄러지는 순간의 잡음, 한 음 안에서 부풀었다 물러나는 힘.

use crate::RATE;
use crate::math::{Rng, cos1, decay, exp2, sin1};
use crate::voice::{CONTROL, blep};

/// 울림마다 [Hz, 폭(Hz), 크기, 한 표본 전의 크기](크기는 천분의 일).
const MODES: [[f32; 4]; COUNT] = [
    [200.0, 23.8, 0.010, -0.008],
    [232.0, 27.6, 0.188, -0.168],
    [269.0, 32.1, -1.721, 1.673],
    [312.0, 37.2, 1.288, -1.324],
    [362.0, 43.2, 0.864, -0.937],
    [420.0, 50.1, 2.467, -2.918],
    [487.0, 58.1, -2.266, 2.334],
    [565.0, 67.4, -1.989, 1.713],
    [656.0, 78.1, -1.572, 1.661],
    [761.0, 90.6, -4.152, 3.651],
    [882.0, 105.1, 2.078, -1.502],
    [1023.0, 122.0, 0.832, -1.412],
    [1187.0, 141.5, -0.889, 2.248],
    [1377.0, 164.1, -0.523, 0.377],
    [1597.0, 190.4, 1.065, 0.288],
    [1853.0, 220.8, 12.990, -10.666],
    [2150.0, 256.2, 20.673, -22.094],
    [2494.0, 297.2, 7.394, -0.650],
    [2892.0, 344.7, 14.185, -5.318],
    [3355.0, 399.9, 11.750, -5.895],
    [3892.0, 463.8, 20.957, -9.549],
    [4515.0, 538.0, 1.891, -7.163],
    [5237.0, 624.1, -10.315, 8.425],
    [6075.0, 724.0, -5.072, 5.817],
    [7047.0, 839.8, -2.373, 6.719],
    [8175.0, 974.2, -0.202, 2.635],
    [9483.0, 1130.1, 0.812, 3.165],
    [11000.0, 1310.9, -2.881, 3.197],
];
const COUNT: usize = 28;

/// 몸통. 모든 줄이 함께 울린다.
struct Body {
    b: [f32; COUNT],
    c: [f32; COUNT],
    g: [f32; COUNT],
    h: [f32; COUNT],
    one: [f32; COUNT],
    two: [f32; COUNT],
    /// 나무 안에서 되돌아오는 잔울림. 배음 사이의 촘촘한 굴곡을 만든다.
    grain: [f32; 1024],
    at: usize,
    tap: [usize; 6],
}

/// 잔울림이 돌아오는 때(밀리초)와 크기.
const GRAIN: [(f32, f32); 6] = [(1.9, 0.34), (3.3, -0.30), (5.2, 0.25), (7.7, 0.2), (11.3, -0.16), (16.1, 0.11)];

impl Body {
    /// `size`가 1이면 바이올린, 작을수록 큰 악기(비올라 0.8, 첼로 0.45).
    fn new(size: f32) -> Body {
        let mut y = Body { b: [0.0; COUNT], c: [0.0; COUNT], g: [0.0; COUNT], h: [0.0; COUNT], one: [0.0; COUNT], two: [0.0; COUNT], grain: [0.0; 1024], at: 0, tap: [1; 6] };
        for (t, g) in y.tap.iter_mut().zip(&GRAIN) {
            *t = ((g.0 * 0.001 * RATE / size.max(0.4).sqrt()) as usize).min(1023);
        }
        for (i, m) in MODES.iter().enumerate() {
            let (hz, wide) = ((m[0] * size).min(17000.0), m[1] * size);
            y.b[i] = 2.0 * exp2(-4.532_36 * wide / RATE) * cos1(hz / RATE);
            y.c[i] = -exp2(-9.064_72 * wide / RATE);
            y.g[i] = m[2] * 0.001 * size;
            y.h[i] = m[3] * 0.001 * size;
        }
        y
    }

    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for i in 0..COUNT {
            let v = x + self.b[i] * self.one[i] + self.c[i] * self.two[i];
            y += self.g[i] * v + self.h[i] * self.one[i];
            self.two[i] = self.one[i];
            self.one[i] = v;
        }
        self.at = (self.at + 1) & 1023;
        self.grain[self.at] = y;
        for (t, g) in self.tap.iter().zip(&GRAIN) {
            y += g.1 * self.grain[(self.at + 1024 - t) & 1023];
        }
        y
    }

    /// 이 주파수(표본마다 도는 바퀴)에서 몇 배로 울리는가의 제곱.
    fn power(&self, inc: f32) -> f32 {
        let (c1, s1, c2, s2) = (cos1(inc), sin1(inc), cos1(2.0 * inc), sin1(2.0 * inc));
        let (mut re, mut im) = (0.0, 0.0);
        for i in 0..COUNT {
            let (nr, ni) = (self.g[i] + self.h[i] * c1, -self.h[i] * s1);
            let (dr, di) = (1.0 - self.b[i] * c1 - self.c[i] * c2, self.b[i] * s1 + self.c[i] * s2);
            let d = dr * dr + di * di;
            re += (nr * dr + ni * di) / d;
            im += (ni * dr - nr * di) / d;
        }
        re * re + im * im
    }
}

/// 켜는 사람 하나.
struct Player {
    rng: Rng,
    phase: f32,
    /// 지금 음높이, 떠난 음높이, 향하는 음높이(MIDI).
    pitch: f32,
    from: f32,
    to: f32,
    /// 이 음이 시작한 뒤의 시간과 활이 줄에 닿은 뒤의 시간. 여럿이 켜면 조금씩 늦게 들어온다.
    since: f32,
    bow: f32,
    len: f32,
    /// 이 음의 세기와 지금 세기.
    want: f32,
    vel: f32,
    /// 이 사람의 음정 버릇(반음)과 떠도는 정도.
    own: f32,
    aim: f32,
    drift: f32,
    /// 비브라토의 자리, 빠르기와 깊이의 버릇, 지금 자란 정도.
    sway: f32,
    rate: f32,
    deep: f32,
    grown: f32,
    /// 이 음에서 떨기 시작하는 때(배수)와 이번 한 번의 깊이.
    wait: f32,
    turn: f32,
    /// 이 음이 가장 부푸는 자리와 물러나는 깊이.
    peak: f32,
    fall: f32,
    /// 활을 뒤집는 동안 남은 시간.
    flip: f32,
    /// 줄이 제 음에 걸릴 때까지 긁히는 시간(초)과 세기, 지금 긁히는 정도, 헛미끄러진 자리.
    snag: f32,
    harsh: f32,
    grit: f32,
    slip: f32,
    /// 이번 한 바퀴의 길이와 크기.
    long: f32,
    big: f32,
    /// 활이 닿는 자리(줄 길이의 비율)가 떠도는 정도. 두 겹이고, 각각 [지금, 향하는 곳].
    spot: [[f32; 2]; 2],
    dull: f32,
    /// 활 잡음의 지금 크기와 바로 앞 표본.
    rasp: f32,
    hair: f32,
    level: f32,
    even: f32,
    left: f32,
    right: f32,
}

/// 활을 뒤집는 데 걸리는 시간(초).
const FLIP: f32 = 0.026;

impl Player {
    /// 음마다 조금씩 다르게 켠다.
    fn mood(&mut self) {
        self.wait = 0.55 + 1.1 * self.rng.unit();
        self.deep = 0.65 + 0.6 * self.rng.unit();
        self.rate = 1.0 + 0.09 * self.rng.bipolar();
        self.peak = 0.28 + 0.4 * self.rng.unit();
        self.fall = 0.3 + 0.25 * self.rng.unit();
        // 높고 센 음일수록 오래 긁힌다. 짧은 음은 그 안에서 끝낸다.
        let high = ((self.to - 69.0) / 12.0).clamp(0.0, 1.5);
        self.snag = ((0.035 + 0.03 * high + 0.05 * self.rng.unit()) * (0.6 + 0.6 * self.want)).min(0.3 * self.len);
        self.harsh = (0.3 + 0.1 * high) * (0.75 + 0.5 * self.rng.unit()) * (0.4 + 0.7 * self.want);
    }
}

pub struct Bow {
    players: Vec<Player>,
    body: Vec<Body>,
}

/// 켜는 법. 음색에서 온다.
pub struct Touch {
    pub vib: f32,
    pub vibr: f32,
    pub vibd: f32,
    pub glide: f32,
    pub rise: f32,
    pub husk: f32,
    pub bite: f32,
    pub scrape: f32,
    /// 울림통의 크기.
    pub size: f32,
}

impl Bow {
    pub fn new(pitch: f32, vel: f32, hold: i64, size: f32, many: usize, det: f32, spread: f32, seed: u32) -> Bow {
        let mut rng = Rng(seed.wrapping_mul(747_796_405) | 1);
        rng.next_u32();
        let norm = 1.0 / (many as f32).sqrt();
        let players = (0..many)
            .map(|i| {
                let x = if many == 1 { 0.0 } else { 2.0 * i as f32 / (many - 1) as f32 - 1.0 };
                let side = if i % 2 == 0 { x } else { -x } * spread;
                let late = if many == 1 { 0.0 } else { 0.028 * rng.unit() };
                Player {
                    rng: Rng(rng.next_u32() | 1),
                    phase: rng.unit(),
                    pitch,
                    from: pitch,
                    to: pitch,
                    since: -late,
                    bow: -late,
                    len: length(hold),
                    want: vel,
                    vel,
                    own: if many == 1 { 0.0 } else { det * 0.01 * rng.bipolar() },
                    aim: 0.0,
                    drift: 0.0,
                    sway: rng.unit(),
                    rate: 1.0 + 0.07 * rng.bipolar(),
                    deep: 1.0 + 0.2 * rng.bipolar(),
                    grown: 0.0,
                    wait: 1.0,
                    turn: 1.0,
                    peak: 0.45,
                    fall: 0.35,
                    flip: 0.0,
                    snag: 0.0,
                    harsh: 0.0,
                    grit: 0.0,
                    slip: 0.4,
                    long: 1.0,
                    big: 1.0,
                    spot: [[rng.bipolar() * 0.5, 0.0], [rng.bipolar() * 0.5, 0.0]],
                    dull: 0.0,
                    rasp: 0.0,
                    hair: 0.0,
                    level: 0.0,
                    even: 1.0,
                    left: norm * cos1((side + 1.0) * 0.125) * 1.414,
                    right: norm * sin1((side + 1.0) * 0.125) * 1.414,
                }
            })
            .collect();
        let mut b = Bow { players, body: vec![Body::new(size)] };
        if many > 1 && spread > 0.0 {
            b.body.push(Body::new(size));
        }
        b.level(pitch);
        b.players.iter_mut().for_each(Player::mood);
        b
    }

    /// 몸통이 어떤 음은 크게, 어떤 음은 작게 울린다. 켜는 사람은 그 차이를 귀로 듣고 거의 메운다.
    fn level(&mut self, pitch: f32) {
        let inc = turn(pitch);
        let mut sum = 0.0;
        for k in 1..=16 {
            let hz = inc * k as f32;
            if hz < 0.45 {
                sum += self.body[0].power(hz) / (k * k) as f32;
            }
        }
        // 0.6 제곱쯤: 다 메우면 음마다 똑같아져 기계처럼 들린다.
        let even = exp2(-0.36 * crate::math::log2((sum / 0.3).max(1e-6) as f64) as f32).clamp(0.4, 2.5);
        self.players.iter_mut().for_each(|p| p.even = even);
    }

    /// 활을 떼지 않고 손가락만 옮긴다.
    pub fn say(&mut self, pitch: f32, vel: f32, hold: i64) {
        self.level(pitch);
        for p in self.players.iter_mut() {
            p.from = p.pitch;
            p.to = pitch;
            p.since = if self.body.len() == 1 { 0.0 } else { -0.015 * p.rng.unit() };
            p.len = length(hold);
            p.want = vel;
            p.mood();
            p.grown *= 0.3;
        }
    }

    /// 활을 뒤집어 새 음을 켠다. 소리가 잠깐 꺼졌다가 줄을 다시 문다.
    pub fn stroke(&mut self, pitch: f32, vel: f32, hold: i64) {
        self.level(pitch);
        let many = self.players.len();
        for p in self.players.iter_mut() {
            let late = if many == 1 { 0.0 } else { 0.022 * p.rng.unit() };
            p.from = p.pitch;
            p.to = pitch;
            p.since = -late;
            p.flip = FLIP + late;
            p.len = length(hold);
            p.want = vel;
            p.mood();
            p.grown = 0.0;
        }
    }

    /// `CONTROL` 표본을 좌우 번갈아 쓴다.
    pub fn play(&mut self, t: &Touch, out: &mut [f32; 2 * CONTROL]) {
        const DT: f32 = CONTROL as f32 / RATE;
        let wide = self.body.len() == 2;
        let mut raw = [0.0f32; 2 * CONTROL];
        let mut wind = [0.0f32; 2 * CONTROL];
        for p in self.players.iter_mut() {
            p.since += DT;
            p.bow += DT;
            if p.bow <= 0.0 {
                continue;
            }
            let since = p.since.max(0.0);
            // 손가락: 한두 칸은 짚고, 먼 데는 미끄러져 간다.
            let far = (p.to - p.from).abs();
            let slide = if far < 0.01 { 0.0 } else { t.glide * if far < 2.5 { 0.3 } else { (0.55 + 0.09 * far).min(1.6) } };
            // 활을 뒤집는 동안에는 손가락이 먼저 가 있다.
            let slide = if p.flip > 0.0 || p.bow < p.since + 0.001 { 0.012 } else { slide };
            let x = if slide > 0.0 { (since / slide).min(1.0) } else { 1.0 };
            p.pitch = p.from + (p.to - p.from) * x * x * (3.0 - 2.0 * x);
            // 비브라토: 짧은 음에는 거의 없고, 긴 음에서 늦게 시작해 자란다. 소리보다 아래쪽으로 더 깊다.
            let long = ((p.len - 0.16) * 3.0).clamp(0.0, 1.0);
            let go = if since > t.vibd * p.wait { long } else { p.grown.min(long) };
            p.grown += (go - p.grown) * (1.0 - decay(DT, if go > p.grown { 0.26 } else { 0.05 }));
            p.aim += (p.rng.bipolar() - p.aim) * 0.012;
            p.drift += (p.aim - p.drift) * 0.02;
            p.sway += DT * t.vibr * p.rate * (1.0 + 2.2 * p.drift) * (0.95 + 0.07 * since.min(1.5));
            if p.sway >= 1.0 {
                p.sway -= 1.0;
                p.turn = 1.0 + 0.22 * p.rng.bipolar();
                p.rate = (p.rate + 0.035 * p.rng.bipolar()).clamp(0.88, 1.12);
            }
            let wave = sin1(p.sway);
            let vib = t.vib * 0.01 * p.deep * p.turn * p.grown * (0.55 + 0.6 * p.vel) * (wave - 0.25);
            // 활이 줄을 무는 순간에는 음이 조금 높게 눌린다.
            let bite = 0.10 * p.want * decay(p.bow, 0.03);
            let inc = turn(p.pitch + p.own + vib + bite + 0.55 * p.drift).min(0.2);
            // 활의 힘: 긴 음은 부풀었다가 물러난다.
            let x = (since / p.len.max(0.05)).min(1.0);
            let k = if x < p.peak { 1.0 - x / p.peak } else { (x - p.peak) / (1.0 - p.peak) };
            let much = ((p.len - 0.2) * 1.6).clamp(0.0, 1.0);
            let arc = 1.0 - p.fall * much * k * k * if x < p.peak { 0.8 } else { 1.0 };
            p.vel += (p.want - p.vel) * (1.0 - decay(DT, 0.04));
            let force = p.vel * arc * (1.0 + 1.6 * p.drift + 0.0035 * t.vib * p.grown * p.turn * wave);
            // 짧게 끊는 음일수록 빨리 문다.
            let rise = (t.rise * (1.5 - 0.8 * p.want)).min(0.3 * p.len + 0.004);
            let start = 1.0 - decay(p.bow, rise);
            // 손가락이 옮겨 가는 동안 소리가 살짝 꺼진다.
            let dip = if far > 0.01 { 1.0 - 0.22 * decay(since, 0.02) } else { 1.0 };
            let mut level = force * start * dip * p.even;
            if p.flip > 0.0 {
                p.flip -= DT;
                if p.flip < FLIP {
                    level *= (p.flip / FLIP).max(0.0) * 0.8;
                }
                if p.flip <= 0.0 {
                    p.bow = 0.0;
                }
            }
            let dark = 1.0 - exp2(-9.064_72 * (900.0 * exp2(4.4 * force.min(1.1)) * (0.5 + 0.5 * start + 1.2 * p.grit) * exp2(-0.07 * (p.pitch - 76.0 + 26.0 * (1.0 - t.size)).max(0.0))) / RATE);
            // 처음에는 줄이 고르게 돌지 못하고 활 소리가 더 난다.
            let raw_start = decay(p.bow, 0.028);
            // 긁힘은 한동안 그대로 이어지다가 줄이 걸리면 뚝 그친다.
            let caught = p.bow > p.snag;
            let want = if p.flip > 0.0 { 0.5 * p.harsh } else if !caught { p.harsh } else if far > 0.01 && since < 0.022 { 0.3 * p.harsh } else { 0.0 };
            p.grit += (t.scrape * want - p.grit) * (1.0 - decay(DT, if want > 0.0 { 0.009 } else { 0.012 }));
            let grit = p.grit;
            let rough = 0.0007 + 0.03 * raw_start + 0.16 * grit;
            let turning = if p.flip > 0.0 { 1.5 } else { 0.0 };
            // 무는 순간의 잡음은 소리보다 먼저 온다. 줄이 짧고 가벼운 높은 음일수록 또렷하다.
            let high = ((p.pitch - 69.0) / 12.0).clamp(0.0, 2.0);
            let bite = t.bite * (0.25 + p.want) * (1.0 + 0.7 * high) * (2.0 * decay(p.bow, 0.016) + 0.7 * decay(p.bow, 0.055)) * (0.4 + 0.7 * p.want);
            let shift = if far > 0.01 && p.flip <= 0.0 { 0.8 * t.bite * decay(since, 0.02) } else { 0.0 };
            let quiet = if p.flip > 0.0 { 0.6 } else { 1.0 - decay(p.bow, 0.004) };
            let scratch = 0.55 * t.husk * p.even.sqrt().min(1.1) * force * quiet * (0.85 + turning + shift + bite + 4.0 * grit);
            let grow = (scratch - p.rasp) / CONTROL as f32;
            // 활이 닿는 자리의 마디에 걸린 배음은 약해진다. 자리가 떠돌면 배음마다 따로 오르내린다.
            for (k, s) in p.spot.iter_mut().enumerate() {
                if p.rng.unit() < DT * [3.0, 4.5][k] {
                    s[1] = p.rng.bipolar();
                }
                s[0] += (s[1] - s[0]) * (1.0 - decay(DT, 0.16));
            }
            let near = 0.115 + 0.022 * p.spot[0][0] - 0.02 * (force - 0.6);
            let away = 0.29 + 0.035 * p.spot[1][0];
            let step = (level - p.level) / CONTROL as f32;
            for i in 0..CONTROL {
                p.level += step;
                let inc = inc * p.long;
                p.phase += inc;
                if p.phase >= 1.0 {
                    p.phase -= 1.0;
                    p.long = 1.0 + rough * p.rng.bipolar();
                    p.big = 1.0 + (0.0056 + 0.24 * raw_start + 0.7 * grit) * p.rng.bipolar();
                    p.slip = 0.15 + 0.7 * p.rng.unit();
                }
                let x = (saw(p.phase, inc) - 0.55 * saw(p.phase + near, inc) - 0.3 * saw(p.phase + away, inc)) * p.big + grit * saw(p.phase + p.slip, inc);
                // 미끄러지는 순간에 몰려 나는 잡음.
                let rest = 1.0 - p.phase;
                let rest = rest * rest;
                p.rasp += grow;
                let hair = p.rng.bipolar() * p.rasp * (0.25 + rest * rest * rest);
                p.dull += (x - p.dull) * dark;
                let y = p.dull * p.level + hair;
                // 활털이 공기에 바로 내는 바람 소리.
                let air = 0.13 * (hair - p.hair);
                p.hair = hair;
                wind[2 * i] += air * p.left;
                wind[2 * i + 1] += air * p.right;
                raw[2 * i] += y * p.left;
                raw[2 * i + 1] += y * p.right;
            }
        }
        for (i, o) in out.chunks_exact_mut(2).enumerate() {
            let (l, r) = (raw[2 * i], raw[2 * i + 1]);
            if wide {
                o[0] = self.body[0].run(l + 1e-18) + wind[2 * i];
                o[1] = self.body[1].run(r + 1e-18) + wind[2 * i + 1];
            } else {
                o[0] = self.body[0].run(0.5 * (l + r) + 1e-18) + wind[2 * i];
                o[1] = o[0];
            }
        }
    }
}

#[inline]
fn saw(t: f32, dt: f32) -> f32 {
    let t = if t >= 1.0 { t - 1.0 } else { t };
    2.0 * t - 1.0 - blep(t, dt)
}

/// 음의 길이(초). 손으로 누른 음은 언제 끝날지 모른다.
fn length(hold: i64) -> f32 {
    (hold.clamp(0, 6 * RATE as i64) as f32) / RATE
}

/// 표본마다 도는 바퀴.
fn turn(pitch: f32) -> f32 {
    440.0 * exp2((pitch - 69.0) / 12.0) / RATE
}
