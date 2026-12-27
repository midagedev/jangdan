//! 초월함수. libm을 부르지 않으므로 네이티브와 wasm의 결과가 비트까지 같다. `mul_add`도 쓰지 않는다.

/// 한 바퀴를 1로 센 사인.
#[inline]
pub fn sin1(turn: f32) -> f32 {
    let mut x = turn - (turn as i32) as f32;
    if x < 0.0 {
        x += 1.0;
    }
    // -0.25..0.25 로 접는다.
    let x = if x < 0.25 {
        x
    } else if x < 0.75 {
        0.5 - x
    } else {
        x - 1.0
    };
    let y = x * x;
    x * (6.283_185_3 + y * (-41.341_7 + y * (81.605_25 + y * (-76.704_3 + y * 42.058_7 - y * y * 15.0))))
}

#[inline]
pub fn cos1(turn: f32) -> f32 {
    sin1(turn + 0.25)
}

/// 2의 거듭제곱.
#[inline]
pub fn exp2(x: f32) -> f32 {
    let x = x.clamp(-120.0, 120.0);
    let mut i = x as i32;
    if (i as f32) > x {
        i -= 1;
    }
    let f = x - i as f32;
    let p = 1.0 + f * (0.693_147_2 + f * (0.240_226_5 + f * (0.055_504_1 + f * (0.009_618_1 + f * (0.001_333_36 + f * (0.000_154_04 + f * 0.000_015_25))))));
    p * f32::from_bits(((i + 127) as u32) << 23)
}

pub fn log2(x: f64) -> f64 {
    if x <= 1e-300 {
        return -996.0;
    }
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | (1023u64 << 52));
    if m > 1.414_213_562_373_095 {
        m *= 0.5;
        e += 1;
    }
    let t = (m - 1.0) / (m + 1.0);
    let y = t * t;
    let s = 1.0 + y * (1.0 / 3.0 + y * (0.2 + y * (1.0 / 7.0 + y * (1.0 / 9.0 + y / 11.0))));
    e as f64 + 2.885_390_081_777_927 * t * s
}

/// 에너지 비 → dB.
pub fn power_db(x: f64) -> f64 {
    3.010_299_956_639_812 * log2(x)
}

/// dB → 진폭.
#[inline]
pub fn gain(db: f32) -> f32 {
    exp2(db * 0.166_096_4)
}

/// `t`초가 지났을 때 시정수 `tau`인 지수 감쇠.
#[inline]
pub fn decay(t: f32, tau: f32) -> f32 {
    exp2(-1.442_695 * t / tau)
}

/// tan(πx), 0 ≤ x < 0.5.
#[inline]
pub fn tan_pi(x: f32) -> f32 {
    sin1(x * 0.5) / cos1(x * 0.5)
}

/// 부드러운 포화(±1에 붙는다).
#[inline]
pub fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    let y = x * x;
    x * (27.0 + y) / (27.0 + 9.0 * y)
}

/// 작고 결정적인 난수.
#[derive(Clone, Copy)]
pub struct Rng(pub u32);

impl Rng {
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// -1..1
    #[inline]
    pub fn bipolar(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    }

    /// 0..1
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_to_libm() {
        for i in -2000..2000 {
            let x = i as f32 * 0.0037;
            let want = (x as f64 * std::f64::consts::TAU).sin() as f32;
            assert!((sin1(x) - want).abs() < 2e-5, "sin {x}: {} {want}", sin1(x));
            let want = (x as f64).exp2() as f32;
            assert!((exp2(x) / want - 1.0).abs() < 2e-6, "exp2 {x}");
        }
        for i in 1..450 {
            let x = i as f32 / 1000.0;
            let want = (x as f64 * std::f64::consts::PI).tan() as f32;
            assert!((tan_pi(x) / want - 1.0).abs() < 1e-4, "tan {x}");
        }
        for x in [1e-9, 0.3, 0.99, 1.5, 7.0, 1e6] {
            assert!((log2(x) - f64::log2(x)).abs() < 1e-6, "log2 {x}");
        }
    }
}
