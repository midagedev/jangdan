//! 타악은 시작할 때 한 번 만들어 두고 되풀이해 튼다.

use crate::RATE;
use crate::math::{Rng, decay, exp2, sin1, soft};
use crate::patch::Drum;
use crate::voice::{Coef, Svf};

/// 한 대를 치는 손: 음높이 배율, 시간 배율, 잡음의 씨앗.
pub struct Touch {
    pub high: f32,
    pub fast: f32,
    pub seed: u32,
}

pub const PLAIN: Touch = Touch { high: 1.0, fast: 1.0, seed: 0x1234_5671 };

/// 칠 때마다 조금씩 다른 한 대. 여리게 치면 어둡다.
pub fn hit(kind: Drum, bar: f32, vel: f32, live: f32, tune: f32, rng: &mut Rng) -> Vec<f32> {
    let touch = Touch { high: exp2((tune + 0.14 * live * rng.bipolar()) / 12.0), fast: 1.0 + 0.09 * live * rng.bipolar(), seed: rng.next_u32() | 1 };
    let mut out = make(kind, bar, &touch);
    // 세기 1에서는 그대로, 약할수록 두 옥타브까지 어두워진다.
    let dark = live * (1.0 - vel).clamp(0.0, 1.0);
    if dark > 0.02 {
        let top = if matches!(kind, Drum::Metal | Drum::Metalo | Drum::Hat | Drum::Open | Drum::Ride | Drum::Shaker) { 15000.0 } else { 11000.0 };
        let (mut f, c) = (Svf::default(), Coef::new(top * exp2(-2.2 * dark), 0.0));
        for x in out.iter_mut() {
            *x = f.run(&c, *x).0;
        }
    }
    out
}

/// 한 대의 소리(모노). `bar`는 한 마디의 초(상승음의 길이).
pub fn make(kind: Drum, bar: f32, touch: &Touch) -> Vec<f32> {
    let seconds = match kind {
        Drum::Kick => 0.42,
        Drum::Snare => 0.36,
        Drum::Clap => 0.34,
        Drum::Hat => 0.09,
        Drum::Open => 0.42,
        Drum::Crash => 2.2,
        Drum::Tom => 0.5,
        Drum::Shaker => 0.1,
        Drum::Riser | Drum::Swell => bar,
        Drum::Stomp => 0.4,
        Drum::Smack => 0.55,
        Drum::Thud => 0.45,
        Drum::Dust => 0.32,
        Drum::Tick => 0.2,
        Drum::Rim => 0.12,
        Drum::Bang => 0.45,
        Drum::Crunch => 0.42,
        Drum::Snap => 0.4,
        Drum::Metal => 0.11,
        Drum::Metalo => 0.5,
        Drum::Ride => 1.6,
        Drum::Cow => 0.35,
        Drum::Conga => 0.4,
        Drum::Chipk => 0.14,
        Drum::Chips => 0.18,
        Drum::Chiph => 0.05,
        Drum::Boom => 2.4,
        Drum::Knock => 0.34,
        Drum::Fat => 0.42,
        Drum::Skin => 0.38,
    };
    let n = (seconds * RATE) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng(touch.seed);
    let mut a = Svf::default();
    let mut b = Svf::default();
    let mut ph = [0.0f32; 12];
    let mut stair = (0.0f32, 0.0f32);
    let mut next = |k: usize, hz: f32| {
        ph[k] += hz * touch.high / RATE;
        if ph[k] >= 1.0 {
            ph[k] -= 1.0;
        }
        ph[k]
    };
    let snare = Coef::new(1900.0, 0.1);
    let clap = Coef::new(1250.0, 0.55);
    let hat = Coef::new(7600.0, 0.2);
    let crash = Coef::new(4200.0, 0.1);
    let top = Coef::new(13500.0, 0.0);
    let dull = Coef::new(3000.0, 0.0);
    let felt = Coef::new(500.0, 0.0);
    let silk = Coef::new(8500.0, 0.0);
    let beat = Coef::new(2700.0, 0.35);
    let mid = Coef::new(1500.0, 0.2);
    for i in 0..n {
        let t = i as f32 / RATE * touch.fast;
        let noise = rng.bipolar();
        let x = match kind {
            Drum::Kick => {
                let hz = 47.0 + 95.0 * decay(t, 0.03) + 230.0 * decay(t, 0.007);
                let body = sin1(next(0, hz)) * decay((t - 0.05).max(0.0), 0.1);
                let click = a.run(&hat, noise).1 * decay(t, 0.003);
                soft(body * 1.7 + click * 0.5)
            }
            Drum::Snare => {
                let bend = 1.0 + 0.5 * decay(t, 0.01);
                let tone = sin1(next(0, 192.0 * bend)) * decay(t, 0.05) + 0.5 * sin1(next(1, 338.0 * bend)) * decay(t, 0.03);
                let wires = a.run(&snare, noise);
                let wires = (wires.2 * 0.6 + wires.1 * 0.5) * (0.75 * decay(t, 0.075) + 0.25 * decay(t, 0.018));
                soft((tone * 0.75 + b.run(&top, wires).0) * 1.3)
            }
            Drum::Stomp => {
                let hz = 48.0 + 130.0 * decay(t, 0.022) + 700.0 * decay(t, 0.004);
                let body = sin1(next(0, hz)) * decay((t - 0.07).max(0.0), 0.07);
                soft(body * 2.4 + a.run(&hat, noise).1 * decay(t, 0.004) * 0.7)
            }
            Drum::Smack => {
                // 200Hz 주먹과 넓은 잡음이 함께 터지고, 잡음만 길게 남는다.
                let punch = sin1(next(0, 195.0 * (1.0 + 0.9 * decay(t, 0.009)))) * decay(t, 0.055);
                let v = a.run(&snare, noise);
                let wires = b.run(&top, v.1 * 0.6 + v.2 * 0.5).0 * (0.7 * decay(t, 0.06) + 0.3 * decay(t, 0.16));
                soft(punch * 1.7 + wires * 1.5)
            }
            Drum::Thud => {
                // 딱 소리 없이 둥글게 눌리는 킥. 시작을 2밀리초에 걸쳐 올린다.
                let hz = 50.0 + 38.0 * decay(t, 0.03);
                let body = sin1(next(0, hz)) * decay((t - 0.05).max(0.0), 0.1);
                let felted = a.run(&felt, noise).0 * decay(t, 0.012);
                (body * 0.95 + felted * 0.5) * (t / 0.002).min(1.0)
            }
            Drum::Dust => {
                // 마른 "툭". 통 울림은 짧게 스치기만 하고(길면 탐처럼 통통거린다) 잡음이 몸통이다.
                let tone = sin1(next(0, 205.0 * (1.0 + 0.3 * decay(t, 0.008)))) * decay(t, 0.016);
                let brush = (t / 0.0015).min(1.0) * (0.8 * decay(t, 0.032) + 0.2 * decay(t, 0.07));
                let v = a.run(&snare, noise);
                let wires = b.run(&dull, v.1 + v.0 * 0.15).0 * brush;
                (tone * 0.18 + wires * 1.5) * (t / 0.001).min(1.0)
            }
            Drum::Tick => {
                let e = (t / 0.0015).min(1.0) * (0.8 * decay(t, 0.02) + 0.2 * decay(t, 0.05));
                b.run(&silk, a.run(&hat, noise).2).0 * e
            }
            Drum::Rim => {
                let ring = sin1(next(0, 1680.0)) * 0.6 + sin1(next(1, 1120.0)) * 0.5;
                b.run(&dull, soft((ring * decay(t, 0.011) + a.run(&clap, noise).1 * decay(t, 0.004)) * 1.4)).0
            }
            Drum::Clap => {
                let mut e = 0.0;
                for (at, tau, size) in [(0.0, 0.004, 0.8), (0.011, 0.004, 0.7), (0.021, 0.004, 0.8), (0.031, 0.06, 0.9)] {
                    if t >= at {
                        e += size * decay(t - at, tau);
                    }
                }
                let v = a.run(&clap, noise);
                soft((v.1 * 1.5 + v.2 * 0.25) * e * 1.2)
            }
            Drum::Hat | Drum::Open | Drum::Crash => {
                let mut metal = 0.0;
                for (k, hz) in [3170.0, 4230.0, 5410.0, 6190.0, 7430.0, 8870.0].iter().enumerate() {
                    metal += if next(k, *hz) < 0.5 { 0.16 } else { -0.16 };
                }
                let (tau, c, mix) = match kind {
                    Drum::Hat => (0.018, &hat, 0.6),
                    Drum::Open => (0.11, &hat, 0.6),
                    _ => (0.5, &crash, 0.25),
                };
                let x = a.run(c, metal * mix + noise * (1.0 - mix)).2;
                b.run(&top, x).0 * decay(t, tau) * 1.6
            }
            Drum::Bang => {
                // 길게 버티는 몸통, 짧은 딱 소리.
                let hz = 51.0 + 150.0 * decay(t, 0.017) + 620.0 * decay(t, 0.0035);
                let body = sin1(next(0, hz)) * decay((t - 0.075).max(0.0), 0.07);
                let click = a.run(&hat, noise).1 * decay(t, 0.0022);
                soft(body * 2.1 + click * 0.6)
            }
            Drum::Crunch => {
                let hz = 54.0 + 210.0 * decay(t, 0.03) + 900.0 * decay(t, 0.005);
                let body = sin1(next(0, hz)) * decay((t - 0.09).max(0.0), 0.08);
                let raw = soft(body * 9.0 + 0.35) * 0.9 - 0.3 * decay(t, 0.2);
                b.run(&dull, a.run(&felt, raw).0 * 0.7 + raw * 0.6).0 * decay((t - 0.2).max(0.0), 0.05)
            }
            Drum::Snap => {
                let bend = 1.0 + 0.7 * decay(t, 0.012);
                let shell = sin1(next(0, 182.0 * bend)) * decay(t, 0.085) + 0.5 * sin1(next(1, 331.0 * bend)) * decay(t, 0.04);
                let v = a.run(&snare, noise);
                let wires = b.run(&top, v.1 * 0.45 + v.2 * 0.6).0 * (0.6 * decay(t, 0.05) + 0.4 * decay(t, 0.13));
                soft(shell * 1.75 + wires * 1.35)
            }
            Drum::Metal | Drum::Metalo => {
                // 낮은 네모파 여섯의 촘촘한 윗배음만 남긴다.
                let mut metal = 0.0;
                for (k, hz) in [205.3, 304.4, 369.6, 522.7, 540.0, 800.0].iter().enumerate() {
                    metal += if next(k, *hz * 1.35) < 0.5 { 0.3 } else { -0.3 };
                }
                let x = b.run(&hat, a.run(&hat, metal + noise * 0.35).2).2;
                let e = if kind == Drum::Metal { 0.75 * decay(t, 0.014) + 0.25 * decay(t, 0.035) } else { 0.6 * decay(t, 0.14) + 0.4 * decay(t, 0.05) };
                soft(x * 2.2) * e * 1.1
            }
            Drum::Ride => {
                let mut ring = 0.0;
                for (k, hz) in [417.0, 943.0, 1571.0, 2417.0, 3329.0, 4127.0, 5231.0, 6173.0, 7411.0, 8387.0, 9391.0, 10853.0].iter().enumerate() {
                    ring += sin1(next(k, *hz)) * if k < 3 { 0.05 } else { 0.1 };
                }
                let ping = a.run(&crash, noise).1 * decay(t, 0.012);
                let wash = b.run(&hat, noise).2 * 0.16;
                (ring * (0.6 * decay(t, 0.09) + 0.4 * decay(t, 0.45)) + wash * decay(t, 0.4) + ping * 0.8) * (t / 0.0005).min(1.0)
            }
            Drum::Cow => {
                let x = if next(0, 540.0) < 0.5 { 0.5 } else { -0.5 } + if next(1, 800.0) < 0.5 { 0.5 } else { -0.5 };
                a.run(&clap, x).1 * (0.6 * decay(t, 0.012) + 0.4 * decay(t, 0.09)) * 1.6
            }
            Drum::Conga => {
                let bend = 1.0 + 0.06 * decay(t, 0.02);
                let mut x = 0.0;
                for (k, (m, tau, g)) in [(1.0, 0.09, 1.0), (1.5, 0.05, 0.45), (2.0, 0.035, 0.3), (2.9, 0.02, 0.2)].iter().enumerate() {
                    x += sin1(next(k, 210.0 * m * bend)) * decay(t, *tau) * g;
                }
                soft((x + a.run(&crash, noise).1 * decay(t, 0.004) * 0.5) * 1.1)
            }
            Drum::Chipk => {
                // 계단진 삼각파가 뚝 떨어진다. 값은 1/60초마다만 바뀐다.
                let step = (t * 60.0) as i32 as f32 / 60.0;
                let p = next(0, 60.0 + 340.0 * decay(step, 0.028));
                let x = 1.0 - 4.0 * (p - 0.5).abs();
                ((x * 7.5) as i32 as f32 / 7.5) * if step < 0.1 { 1.0 } else { 0.5 }
            }
            Drum::Chips | Drum::Chiph => {
                // 느리게 바뀌는 잡음과 16단 음량.
                let rate = if kind == Drum::Chips { 9000.0 } else { 24000.0 };
                stair.0 += rate / RATE;
                if stair.0 >= 1.0 {
                    stair.0 -= 1.0;
                    stair.1 = if noise > 0.0 { 1.0 } else { -1.0 };
                }
                let step = (t * 60.0) as i32 as f32 / 60.0;
                let e = decay(step, if kind == Drum::Chips { 0.045 } else { 0.012 });
                stair.1 * ((e * 15.0) as i32 as f32 / 15.0) * 0.8
            }
            Drum::Boom => {
                let hz = 34.0 + 60.0 * decay(t, 0.35);
                let body = sin1(next(0, hz)) * decay(t, 0.7);
                let wash = b.run(&dull, noise).0 * decay(t, 0.3) * 0.35;
                soft(body * 1.6 + wash) * (t / 0.002).min(1.0)
            }
            Drum::Knock => {
                // 낮은 몸통은 짧게 버티고, 200 Hz의 '툭'과 2.7 kHz의 채 소리가 앞머리를 맡는다.
                let hz = 50.0 + 120.0 * decay(t, 0.014) + 500.0 * decay(t, 0.003);
                let body = sin1(next(0, hz)) * decay((t - 0.045).max(0.0), 0.055);
                let knock = sin1(next(1, 205.0 + 90.0 * decay(t, 0.008))) * decay(t, 0.016);
                let stick = a.run(&beat, noise).1 * decay(t, 0.006) + b.run(&hat, noise).1 * decay(t, 0.002);
                soft(body * 1.75 + knock * 0.55) + stick * 0.5
            }
            Drum::Fat => {
                // 몸통, 갈라지는 소리, 넓은 잡음이 겹치고 0.13초에 걷힌다.
                let bend = 1.0 + 0.8 * decay(t, 0.01);
                let shell = sin1(next(0, 188.0 * bend)) * decay(t, 0.06) + 0.4 * sin1(next(1, 402.0 * bend)) * decay(t, 0.03);
                let v = a.run(&mid, noise);
                let split = v.1 * (decay(t, 0.02) + if t > 0.009 { 0.7 * decay(t - 0.009, 0.03) } else { 0.0 });
                let wires = b.run(&top, v.2).0 * (0.65 * decay(t, 0.055) + 0.35 * decay((t - 0.04).max(0.0), 0.05));
                soft(shell * 1.6 + split * 1.5 + wires * 0.85)
            }
            Drum::Skin => {
                let bend = 1.0 + 0.12 * decay(t, 0.015);
                let mut shell = 0.0;
                for (k, (hz, tau, g)) in [(186.0, 0.055, 0.8), (284.0, 0.042, 0.45), (331.0, 0.05, 0.4), (467.0, 0.026, 0.28), (623.0, 0.018, 0.2)].iter().enumerate() {
                    shell += sin1(next(k, hz * bend)) * decay(t, *tau) * g;
                }
                let stick = a.run(&beat, noise);
                // 쇠줄은 가죽이 떨린 뒤에 조금 늦게 따라온다.
                let wires = b.run(&top, stick.2 * 0.5 + stick.1 * 0.35).0 * (t / 0.003).min(1.0) * (0.7 * decay(t, 0.05) + 0.3 * decay(t, 0.11));
                soft(shell * 0.95 + wires * 1.25 + stick.1 * decay(t, 0.004) * 0.7)
            }
            Drum::Tom => soft(sin1(next(0, 98.0 + 80.0 * decay(t, 0.05))) * decay(t, 0.13) * 1.5 + noise * 0.1 * decay(t, 0.01)),
            Drum::Shaker => {
                let e = if t < 0.018 { t / 0.018 } else { decay(t - 0.018, 0.02) };
                a.run(&hat, noise).2 * e
            }
            Drum::Swell => {
                // 심벌의 꼬리를 뒤집은 꼴. 끝에서 뚝 끊긴다.
                let x = t / seconds;
                let mut metal = 0.0;
                for (k, hz) in [3170.0, 4230.0, 5410.0, 6190.0, 7430.0, 8870.0].iter().enumerate() {
                    metal += if next(k, *hz) < 0.5 { 0.1 } else { -0.1 };
                }
                let c = Coef::new(1800.0 + 5200.0 * x, 0.0);
                let y = a.run(&c, metal + noise * 0.7).2;
                y * decay((1.0 - x) * seconds, 0.32) * 0.8
            }
            Drum::Riser => {
                let x = t / seconds;
                let c = Coef::new(400.0 + 7000.0 * x * x, 0.6);
                a.run(&c, noise).1 * x * x * 1.6
            }
        };
        // 끝을 0으로 붙여 딱 소리를 막는다.
        let tail = ((n - i) as f32 / 240.0).min(1.0);
        out.push(x * tail);
    }
    out
}
