//! 성악가의 목소리. 가사 없이 모음으로 길게 노래한다.
//!
//! 녹음을 쓰지 않는다. 배음을 하나씩 더하고, 배음마다의 크기는 입과 목의 모양(주파수마다의 크기)에서 읽는다.
//! 그 모양은 성악을 배운 여성들의 녹음을 재서 얻은 식이다. 1 kHz 언저리와 3 kHz 언저리만 살고 그 사이는 깊이 꺼진다.
//! 음높이가 떨리면 배음들이 그 모양 위를 오르내려서, 비브라토마다 음색도 함께 흔들린다.

use crate::RATE;
use crate::act::Air;
use crate::math::{Rng, cos1, decay, exp2, gain, log2, sin1};
use crate::voice::{CONTROL, Coef, Svf};

/// 배음은 이 주파수(Hz)까지, 많아야 이만큼.
const TOP: f32 = 11000.0;
const MOST: usize = 48;
/// 모양을 펼쳐 두는 눈금(Hz).
const GRID: f32 = 50.0;
const CELLS: usize = 260;

const HZ: [f32; 20] = [200.0, 300.0, 430.0, 620.0, 800.0, 1000.0, 1150.0, 1300.0, 1500.0, 1800.0, 2150.0, 2550.0, 2800.0, 3050.0, 3400.0, 3700.0, 4100.0, 4600.0, 5500.0, 11000.0];
/// 우, 오, 아. 저마다 여리게와 세게(dB).
const SHAPE: [[[f32; 20]; 2]; 3] = [
    [
        [-1.0, 0.0, 0.0, -6.0, -15.0, -21.0, -23.0, -27.0, -36.0, -45.0, -50.0, -44.0, -42.0, -45.0, -46.0, -46.0, -51.0, -62.0, -63.0, -69.0],
        [-1.0, 0.0, 0.0, -5.0, -14.0, -20.0, -21.0, -24.0, -33.0, -42.0, -46.0, -40.0, -37.0, -33.0, -32.0, -33.0, -39.0, -54.0, -56.0, -63.0],
    ],
    [
        [-6.0, -4.0, -2.0, -1.0, -4.0, -9.0, -15.0, -20.0, -28.0, -37.0, -44.0, -44.0, -41.0, -30.0, -31.0, -32.0, -42.0, -56.0, -57.0, -65.0],
        [-7.0, -5.0, -3.0, -1.0, -3.0, -7.0, -13.0, -19.0, -27.0, -35.0, -41.0, -40.0, -34.0, -20.0, -22.0, -24.0, -34.0, -49.0, -51.0, -59.0],
    ],
    [
        [-10.0, -8.0, -7.0, -3.0, -2.0, -5.0, -9.0, -14.0, -22.0, -33.0, -42.0, -42.0, -38.0, -28.0, -27.0, -30.0, -39.0, -50.0, -53.0, -61.0],
        [-12.0, -9.0, -9.0, -4.0, -3.0, -4.0, -8.0, -15.0, -24.0, -31.0, -37.0, -37.0, -31.0, -22.0, -21.0, -24.0, -30.0, -45.0, -50.0, -57.0],
    ],
];

fn spread_out(v: &[f32; 20]) -> Vec<f32> {
    let mut k = 0;
    (0..CELLS)
        .map(|i| {
            let hz = (i as f32 * GRID).max(100.0);
            while k + 2 < HZ.len() && HZ[k + 1] < hz {
                k += 1;
            }
            let t = (log2((hz / HZ[k]) as f64) / log2((HZ[k + 1] / HZ[k]) as f64)) as f32;
            v[k] + (v[k + 1] - v[k]) * t.max(0.0)
        })
        .collect()
}

#[inline]
fn read(v: &[f32], hz: f32) -> f32 {
    let x = (hz / GRID).min((CELLS - 2) as f32);
    let k = x as usize;
    v[k] + (v[k + 1] - v[k]) * (x - k as f32)
}

/// 노래하는 법. 음색에서 온다.
pub struct Breath {
    /// 비브라토의 깊이(센트), 빠르기, 시작하는 때.
    pub vib: f32,
    pub vibr: f32,
    pub vibd: f32,
    pub glide: f32,
    pub rise: f32,
    /// 숨소리.
    pub husk: f32,
    /// 입을 벌린 정도 0(우)~0.5(오)~1(아).
    pub ah: f32,
    /// 목의 크기. 1보다 크면 어리다.
    pub throat: f32,
    /// 아직 부르고 있는가. 놓으면 높은 배음부터 꺼진다.
    pub held: bool,
}

struct Singer {
    rng: Rng,
    phase: f32,
    /// 지금 음높이, 떠난 음높이, 향하는 음높이(MIDI).
    pitch: f32,
    from: f32,
    to: f32,
    /// 이 음이 시작한 뒤의 시간과 숨을 내쉬기 시작한 뒤의 시간.
    since: f32,
    air: f32,
    /// 들이쉬는 숨의 길이(초).
    gasp: f32,
    len: f32,
    want: f32,
    vel: f32,
    /// 이 사람의 음정 버릇(반음)과 목의 크기.
    own: f32,
    throat: f32,
    aim: f32,
    drift: f32,
    sway: f32,
    rate: f32,
    deep: f32,
    grown: f32,
    wait: f32,
    turn: f32,
    peak: f32,
    fall: f32,
    /// 음을 옮길 때 소리가 잦아드는 깊이.
    dip: f32,
    long: f32,
    /// 입 모양: 지금 벌린 정도와, 두 언덕이 떠도는 정도 [지금, 향하는 곳].
    mouth: f32,
    roam: [[f32; 2]; 2],
    /// 배음마다의 크기(지금)와 저마다 흔들리는 정도(dB).
    amp: [f32; MOST],
    shake: [f32; MOST],
    breath: Air,
    next: usize,
    even: f32,
    dying: f32,
    band: [Svf; 3],
    left: f32,
    right: f32,
}

impl Singer {
    /// 음마다 조금씩 다르게 부른다.
    fn mood(&mut self) {
        self.wait = 0.6 + 0.9 * self.rng.unit();
        self.deep = 0.65 + 0.6 * self.rng.unit();
        self.rate = 1.0 + 0.05 * self.rng.bipolar();
        self.peak = 0.35 + 0.35 * self.rng.unit();
        self.fall = 0.22 + 0.22 * self.rng.unit();
    }
}

pub struct Vocal {
    singers: Vec<Singer>,
    shape: Vec<Vec<f32>>,
    /// 음절이 적혀 있으면 그 모음.
    vowel: Option<f32>,
}

impl Vocal {
    /// `breath`초 동안 숨을 들이쉬고 시작한다.
    pub fn new(pitch: f32, vel: f32, hold: i64, breath: f32, many: usize, det: f32, spread: f32, seed: u32) -> Vocal {
        let mut rng = Rng(seed.wrapping_mul(747_796_405) | 1);
        rng.next_u32();
        let norm = 1.0 / (many as f32).sqrt();
        let mut singers: Vec<Singer> = (0..many)
            .map(|i| {
                let x = if many == 1 { 0.0 } else { 2.0 * i as f32 / (many - 1) as f32 - 1.0 };
                let side = if i % 2 == 0 { x } else { -x } * spread;
                let late = if many == 1 { 0.0 } else { 0.05 * rng.unit() };
                Singer {
                    rng: Rng(rng.next_u32() | 1),
                    phase: rng.unit(),
                    pitch,
                    from: pitch,
                    to: pitch,
                    since: -late - breath,
                    air: -late - breath,
                    gasp: breath,
                    len: (length(hold) - breath).max(0.05),
                    want: vel,
                    vel,
                    own: if many == 1 { 0.0 } else { det * 0.01 * rng.bipolar() },
                    throat: if many == 1 { 1.0 } else { 1.0 + 0.07 * rng.bipolar() },
                    aim: 0.0,
                    drift: 0.0,
                    sway: rng.unit(),
                    rate: 1.0,
                    deep: 1.0,
                    grown: 0.0,
                    wait: 1.0,
                    turn: 1.0,
                    peak: 0.45,
                    fall: 0.3,
                    dip: 0.0,
                    long: 1.0,
                    mouth: -1.0,
                    roam: [[0.0; 2]; 2],
                    amp: [0.0; MOST],
                    shake: [0.0; MOST],
                    breath: Air::default(),
                    next: 0,
                    even: 0.0,
                    dying: 0.0,
                    band: [Svf::default(); 3],
                    left: norm * cos1((side + 1.0) * 0.125) * 1.414,
                    right: norm * sin1((side + 1.0) * 0.125) * 1.414,
                }
            })
            .collect();
        singers.iter_mut().for_each(Singer::mood);
        Vocal { singers, shape: SHAPE.iter().flatten().map(spread_out).collect(), vowel: None }
    }

    /// 이 음의 모음. 없으면 음색의 `ah`를 따른다.
    pub fn vowel(&mut self, syl: Option<u8>) {
        self.vowel = match syl.map(|s| s % 8) {
            Some(0) => Some(1.0),
            Some(4 | 5) => Some(0.5),
            Some(2 | 6) => Some(0.0),
            _ => None,
        };
    }

    /// 숨을 끊지 않고 다음 음으로 옮겨 간다.
    pub fn say(&mut self, pitch: f32, vel: f32, hold: i64) {
        let many = self.singers.len();
        for p in self.singers.iter_mut() {
            p.from = p.pitch;
            p.to = pitch;
            p.since = if many == 1 { 0.0 } else { -0.03 * p.rng.unit() };
            p.len = length(hold);
            p.want = vel;
            // 같은 음을 다시 부를 때는 목을 살짝 고쳐 연다.
            p.dip = if (p.to - p.from).abs() < 0.5 { 0.75 } else { 0.2 };
            p.mood();
            p.grown *= 0.6;
        }
    }

    /// `CONTROL` 표본을 좌우 번갈아 쓴다.
    pub fn play(&mut self, t: &Breath, out: &mut [f32; 2 * CONTROL]) {
        const DT: f32 = CONTROL as f32 / RATE;
        // 숨은 목의 두 언덕과, 이 사이로 새는 높은 바람이다.
        let bands = [Coef::new(1100.0, 0.55), Coef::new(3400.0, 0.5), Coef::new(8500.0, 0.0)];
        let air = Air::coefs();
        for p in self.singers.iter_mut() {
            p.since += DT;
            p.air += DT;
            if p.air <= 0.0 {
                // 들이쉬는 숨: 부풀다가 노래 바로 앞에서 그친다.
                let x = 1.0 + p.air / p.gasp.max(0.01);
                if p.gasp > 0.0 && x > 0.0 {
                    let loud = t.husk * (0.05 + 0.07 * p.want) * sin1(0.5 * x.min(1.0) * x.min(1.0));
                    for frame in out.chunks_exact_mut(2) {
                        let n = p.rng.bipolar() * loud;
                        let y: f32 = p.band.iter_mut().zip(bands.iter().zip([0.8, 0.8, 0.3])).map(|(b, (c, g))| b.run(c, n).1 * g).sum();
                        frame[0] += y * p.left;
                        frame[1] += y * p.right;
                    }
                }
                continue;
            }
            let since = p.since.max(0.0);
            // 음 사이는 끊지 않고 미끄러져 간다. 먼 음일수록 오래 걸린다.
            let far = (p.to - p.from).abs();
            let slide = t.glide * (0.75 + 0.06 * far).min(1.5);
            let x = if far > 0.01 && slide > 0.0 { (since / slide).min(1.0) } else { 1.0 };
            p.pitch = p.from + (p.to - p.from) * x * x * (3.0 - 2.0 * x);
            // 비브라토는 긴 음에서 자라고, 음을 옮겨도 이어진다.
            let long = ((p.len - 0.2) * 3.0).clamp(0.0, 1.0);
            let go = if since > t.vibd * p.wait { long } else { p.grown.min(long) };
            p.grown += (go - p.grown) * (1.0 - decay(DT, if go > p.grown { 0.2 } else { 0.07 }));
            p.aim += (p.rng.bipolar() - p.aim) * 0.012;
            p.drift += (p.aim - p.drift) * 0.02;
            p.sway += DT * t.vibr * p.rate * (1.0 + 1.8 * p.drift) * (0.97 + 0.05 * since.min(1.5));
            if p.sway >= 1.0 {
                p.sway -= 1.0;
                p.turn = 1.0 + 0.24 * p.rng.bipolar();
                p.rate = (p.rate + 0.05 * p.rng.bipolar()).clamp(0.86, 1.13);
            }
            let wave = sin1(p.sway);
            let vib = t.vib * 0.01 * p.deep * p.turn * p.grown * (0.55 + 0.6 * p.vel) * wave;
            // 첫소리는 살짝 아래에서 올라붙는다.
            let scoop = -0.7 * decay(p.air, 0.045);
            let inc = (440.0 * exp2((p.pitch + p.own + vib + scoop + 0.7 * p.drift - 69.0) / 12.0) / RATE).min(0.2);
            let hz = inc * RATE;
            // 숨의 힘: 긴 음은 부풀었다가 물러난다.
            let x = (since / p.len.max(0.05)).min(1.0);
            let k = if x < p.peak { 1.0 - x / p.peak } else { (x - p.peak) / (1.0 - p.peak) };
            let much = ((p.len - 0.25) * 1.4).clamp(0.0, 1.0);
            let arc = 1.0 - p.fall * much * k * k;
            p.vel += (p.want - p.vel) * (1.0 - decay(DT, 0.07));
            let start = 1.0 - decay(p.air, t.rise);
            let start = start * start;
            let hush = 1.0 - p.dip * decay((since - 0.03).abs(), 0.03);
            let force = (p.vel * arc * (1.0 + 1.5 * p.drift)).clamp(0.02, 1.1);
            p.dying = if t.held { 0.0 } else { p.dying + DT };
            // 여리게 부르면 어둡다. 소리가 설 때와 꺼질 때도 높은 배음이 늦게 오고 먼저 간다.
            let clear = 1.35 * force - 0.2 - 0.9 * (1.0 - start) - 0.5 * (1.0 - hush) - (6.0 * p.dying).min(1.0);
            // 입: 음마다 조금씩 다르게 벌리고, 높이 오를수록 더 벌린다.
            for (k, r) in p.roam.iter_mut().enumerate() {
                if p.rng.unit() < DT * [2.5, 3.5][k] {
                    r[1] = p.rng.bipolar();
                }
                r[0] += (r[1] - r[0]) * (1.0 - decay(DT, 0.18));
            }
            // 높은 음은 입 안을 둥글게 모아 덮는다.
            let want = (self.vowel.unwrap_or(t.ah) - 0.02 * (p.to - 74.0).clamp(0.0, 14.0)).max(0.0);
            if p.mouth < 0.0 {
                p.mouth = want - 0.25;
            }
            p.mouth += (want - p.mouth) * (1.0 - decay(DT, 0.08));
            let open = 2.0 * (p.mouth + 0.05 * p.roam[0][0]).clamp(0.0, 1.0);
            let which = (open as usize).min(1);
            let open = open - which as f32;
            let size = t.throat * p.throat;
            // 첫 언덕은 음높이를 따라 올라간다. 기음이 언덕을 넘으면 언덕째 끌고 간다.
            let note = p.pitch + p.own;
            let low = size * (1.0 + 0.04 * p.roam[0][0]) * (1.0 + 0.013 * (note - 62.0).clamp(-4.0, 24.0));
            let low = low.max(440.0 * exp2((note - 69.0) / 12.0) / (850.0 - 200.0 * (1.0 - p.mouth.clamp(0.0, 1.0))));
            let high = size * (1.0 + 0.025 * p.roam[1][0]);
            let count = ((TOP / hz) as usize).clamp(1, MOST);
            let mut to = [0.0f32; MOST];
            let mut power = 0.0;
            for (k, to) in to[..count].iter_mut().enumerate() {
                let f = hz * (k + 1) as f32;
                // 두 언덕 사이에서 낮은 자와 높은 자를 갈아탄다.
                let x = ((f - 1500.0) / 1100.0).clamp(0.0, 1.0);
                let f = f / (low + (high - low) * x);
                let at = |v: usize| read(&self.shape[2 * v], f) + (read(&self.shape[2 * v + 1], f) - read(&self.shape[2 * v], f)) * clear.max(-1.4);
                let db = at(which) + (at(which + 1) - at(which)) * open + p.shake[k];
                *to = gain(db);
                power += *to * *to;
            }
            // 음마다 크기가 널뛰지 않게 고른다. 떨림에 따라 출렁이는 것은 남긴다.
            let even = 1.0 / power.max(1e-6).sqrt();
            p.even += (even - p.even) * if p.even == 0.0 { 1.0 } else { 1.0 - decay(DT, 0.12) };
            let level = p.even * start * hush * force * (0.45 + 0.55 * force) * (1.0 + 0.02 * (note - 72.0).clamp(-12.0, 12.0)) * 0.8;
            p.shake[p.next] += (1.6 * p.rng.bipolar() - p.shake[p.next]) * 0.35;
            p.next = (p.next + 1) % count;
            let step = 1.0 / CONTROL as f32;
            let mut move_by = [0.0f32; MOST];
            // 숨은 그 순간의 배음을 따라 크고, 성대가 열릴 때마다 터진다. 위로 갈수록, 여릴수록 많고, 첫소리는 "하" 하고 숨이 먼저 나온다.
            let airy = t.husk * 1.6 * (1.3 - 0.6 * force) * (1.0 + p.dip * decay((since - 0.03).abs(), 0.05));
            let sigh = t.husk * 1.1 * (0.4 + 0.6 * p.want) * decay(p.air, 0.05) * (1.0 - decay(p.air, 0.015)) * p.even * 0.8 * p.want;
            for k in 0..count {
                let f = hz * (k + 1) as f32;
                let x = f / 5200.0;
                let h = (x * x * x).min(1.3) * airy;
                let part = 1.0 / (1.0 + h * h).sqrt();
                // 이 사이로 흩어지는 숨은 입 모양과 상관없이 얇게 남는다.
                let thin = 0.0006 * airy * ((f - 3000.0) / 2500.0).clamp(0.0, 1.0);
                p.breath.gather(f, to[k] * h * part * level + thin * level + to[k] * (f / 3500.0).min(1.0) * sigh);
                move_by[k] = (to[k] * level * part - p.amp[k]) * step;
            }
            p.breath.ready();
            for k in count..MOST {
                move_by[k] = -p.amp[k] * step;
            }
            let live = if power > 0.0 { MOST.min(count + 4) } else { 0 };
            for i in 0..CONTROL {
                p.phase += inc * p.long;
                if p.phase >= 1.0 {
                    p.phase -= 1.0;
                    p.long = 1.0 + 0.0022 * p.rng.bipolar();
                    p.breath.open(&mut p.rng);
                }
                // 배음을 차례로: sin(k+1) = 2cos·sin(k) - sin(k-1)
                let (mut s, mut was) = (sin1(p.phase), 0.0f32);
                let two = 2.0 * cos1(p.phase);
                let mut y = 0.0;
                for (a, m) in p.amp[..live].iter_mut().zip(&move_by) {
                    *a += m;
                    y += *a * s;
                    let next = two * s - was;
                    was = s;
                    s = next;
                }
                y += p.breath.run(&air, p.phase, start, &mut p.rng);
                out[2 * i] += y * p.left;
                out[2 * i + 1] += y * p.right;
            }
            for a in p.amp[live..].iter_mut() {
                *a = 0.0;
            }
        }
    }
}

/// 음의 길이(초). 손으로 누른 음은 언제 끝날지 모른다.
fn length(hold: i64) -> f32 {
    (hold.clamp(0, 6 * RATE as i64) as f32) / RATE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sung(pitch: f32, vel: f32, ah: f32) -> Vec<f32> {
        let mut v = Vocal::new(pitch, vel, 2 * RATE as i64, 0.0, 1, 0.0, 0.0, 7);
        let t = Breath { vib: 0.0, vibr: 5.6, vibd: 0.2, glide: 0.12, rise: 0.03, husk: 0.2, ah, throat: 1.0, held: true };
        let mut all = Vec::new();
        for _ in 0..3000 {
            let mut b = [0.0; 2 * CONTROL];
            v.play(&t, &mut b);
            all.extend(b.iter().step_by(2));
        }
        all
    }

    fn power(x: &[f32], hz: f32) -> f32 {
        // 두 번 걸러 이웃 언덕이 새어 들지 않게 한다.
        let (c, mut v) = (Coef::new(hz, 0.9), [Svf::default(); 3]);
        x[12000..].iter().map(|x| v.iter_mut().fold(*x, |x, v| v.run(&c, x).1)).map(|y| y * y).sum()
    }

    #[test]
    fn the_voice_has_two_hills() {
        let a = sung(62.0, 0.9, 1.0);
        assert!(a.iter().all(|x| x.is_finite() && x.abs() < 3.0));
        assert!(power(&a, 3200.0) > 4.0 * power(&a, 2200.0));
        assert!(power(&a, 900.0) > 4.0 * power(&a, 3200.0));
        // 우는 가운데가 비고, 여리게 부르면 위쪽 언덕이 낮아진다.
        let u = sung(62.0, 0.9, 0.0);
        assert!(power(&a, 900.0) / power(&a, 300.0) > 5.0 * power(&u, 900.0) / power(&u, 300.0));
        let soft = sung(62.0, 0.3, 1.0);
        assert!(power(&a, 3200.0) / power(&a, 900.0) > 1.5 * power(&soft, 3200.0) / power(&soft, 900.0));
    }

    #[test]
    fn it_is_calm_everywhere() {
        for pitch in [48.0, 60.0, 72.0, 84.0, 96.0] {
            for ah in [0.0, 0.5, 1.0] {
                assert!(sung(pitch, 1.0, ah).iter().all(|x| x.is_finite() && x.abs() < 3.0), "{pitch} {ah}");
            }
        }
    }
}
