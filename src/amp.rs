//! 기타 앰프와 스피커 통. 튕긴 줄들을 한데 모아 두 번 일그러뜨리고, 종이 스피커가 못 내는 높은 소리를 깎는다.
//!
//! 음마다 따로 일그러뜨리면 화음이 신스처럼 들린다. 전기 기타의 두께는 두 음이 한 앰프 안에서 부딪쳐 생긴다.

use crate::math::soft;
use crate::voice::{Coef, Svf};

pub struct Amp {
    tight: (Coef, Svf),
    honk: (Coef, Svf),
    /// 스피커 통: 울리는 낮은 데, 비는 가운데, 튀는 위쪽, 그리고 그 위를 두 번 깎는다.
    box_: [(Coef, Svf); 5],
    last: f32,
    /// 픽업이 못 잡는 높은 소리.
    dull: f32,
    dc: f32,
    mid: f32,
}

impl Amp {
    pub fn new() -> Amp {
        let at = |hz, res| (Coef::new(hz, res), Svf::default());
        Amp { tight: at(75.0, 0.0), honk: at(520.0, 0.2), box_: [at(125.0, 0.4), at(480.0, 0.3), at(2500.0, 0.4), at(3900.0, 0.3), at(4600.0, 0.1)], last: 0.0, dull: 0.0, dc: 0.0, mid: 0.0 }
    }

    /// `much`는 0(거의 맑음)~1(꽉 찬 디스토션).
    pub fn run(&mut self, x: f32, much: f32) -> f32 {
        // 낮은 데를 먼저 덜어야 뭉개지지 않는다.
        self.dull += (x - self.dull) * 0.16;
        let x = self.tight.1.run(&self.tight.0, self.dull).2;
        let x = x + (0.5 + much) * self.honk.1.run(&self.honk.0, x).1;
        let one = 2.0 + 60.0 * much * much;
        let mut sum = 0.0;
        // 두 배로 촘촘하게 셈해 접히는 소리를 줄인다.
        for x in [0.5 * (self.last + x), x] {
            // 위아래를 다르게 눌러야 짝수 배음이 생긴다.
            let a = soft(x * one + 0.18) - 0.18;
            self.dc += (a - self.dc) * 0.0012;
            self.mid += (a - self.dc - self.mid) * 0.13;
            sum += soft(self.mid * (1.4 + 2.2 * much));
        }
        self.last = x;
        let x = 0.5 * sum;
        let [low, dip, bite, top, end] = &mut self.box_;
        let l = low.1.run(&low.0, x);
        let x = x - 0.6 * l.0 + 1.1 * l.1;
        let x = x - 0.15 * dip.1.run(&dip.0, x).1;
        let x = x + 0.35 * bite.1.run(&bite.0, x).1;
        let x = top.1.run(&top.0, x).0;
        end.1.run(&end.0, x).0 * (0.9 - 0.45 * much)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;
    use crate::math::sin1;

    #[test]
    fn two_notes_meet_inside_the_amp() {
        // 근음과 5음을 함께 넣으면 한 옥타브 아래의 소리가 생긴다.
        let (mut a, c, mut v) = (Amp::new(), Coef::new(110.0, 0.9), [Svf::default(); 2]);
        let mut out = [0.0f32; 2];
        for (k, out) in out.iter_mut().enumerate() {
            for i in 0..24000 {
                let t = i as f32 / RATE;
                let x = 0.2 * sin1((220.0 * t).fract()) + if k == 1 { 0.2 * sin1((330.0 * t).fract()) } else { 0.0 };
                let y = a.run(x, 0.8);
                assert!(y.is_finite() && y.abs() < 4.0);
                let y = v.iter_mut().fold(y, |y, v| v.run(&c, y).1);
                if i > 8000 {
                    *out += y * y;
                }
            }
        }
        assert!(out[1] > 5.0 * out[0], "{out:?}");
    }
}
