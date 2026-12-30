//! 노래하는 목소리. 성대의 파형을 공명 다섯 개에 차례로 통과시키고, 음절마다 입 모양을 옮긴다.
//!
//! 녹음도 모델도 쓰지 않는다. 자음은 닫힘 → 바람 → 열림의 순서로 만들고, 공명은 끊기지 않고 미끄러진다.
//! 그래서 앞 음절의 모음과 다음 자음이 저절로 이어진다.

use crate::RATE;
use crate::act::{Act, Mouth, PLACE};
use crate::math::{Rng, cos1, decay, exp2, soft};
use crate::voice::{CONTROL, Coef, Svf};

/// 음절 = 자음 * 8 + 모음.
pub type Syllable = u8;

/// 자음 없이 앞 모음을 끈다(로마자 `-`, 한글 `ー`).
pub const HOLD: Syllable = 255;

/// 모음의 공명(Hz) 다섯. 젊은 여성 목소리. 아 이 우 에 오 어 으, 그리고 콧소리 ㄴ.
const VOWELS: [[f32; 5]; 8] = [
    [880.0, 1420.0, 2950.0, 4150.0, 5200.0],
    [340.0, 2750.0, 3450.0, 4300.0, 5400.0],
    [390.0, 1350.0, 2700.0, 4000.0, 5200.0],
    [540.0, 2300.0, 3050.0, 4200.0, 5300.0],
    [500.0, 880.0, 2850.0, 4050.0, 5200.0],
    [640.0, 1100.0, 2900.0, 4100.0, 5200.0],
    [400.0, 1550.0, 2800.0, 4050.0, 5200.0],
    [280.0, 1350.0, 2500.0, 3700.0, 5000.0],
];

struct Way {
    names: &'static [&'static str],
    /// 모음이 열리기 전의 길이(초)와 그 가운데 입을 다문 부분.
    len: f32,
    shut: f32,
    /// 그동안 성대가 울리는 크기.
    hum: f32,
    /// 입이 향하는 둘째, 셋째 공명과 첫째 공명.
    place: [f32; 3],
    /// 바람의 크기와 가운데 주파수, 모음으로 새는 숨.
    wind: f32,
    at: f32,
    puff: f32,
    /// 모음으로 옮겨 가는 데 걸리는 시정수(초).
    open: f32,
}

const fn way(names: &'static [&'static str], len: f32, shut: f32, hum: f32, place: [f32; 3], wind: f32, at: f32, puff: f32, open: f32) -> Way {
    Way { names, len, shut, hum, place, wind, at, puff, open }
}

/// 자음. 로마자(일본어 음절)와 한글 첫소리의 이름.
const WAYS: [Way; 20] = [
    way(&["", "ㅇ"], 0.0, 0.0, 1.0, [0.0, 0.0, 0.0], 0.0, 2000.0, 0.0, 0.018),
    way(&["k", "ㅋ", "ㄲ"], 0.075, 0.6, 0.0, [330.0, 2100.0, 2700.0], 0.8, 2400.0, 0.55, 0.014),
    way(&["g", "ㄱ"], 0.055, 0.72, 0.3, [280.0, 2050.0, 2650.0], 0.42, 2200.0, 0.1, 0.014),
    way(&["s", "ㅅ", "ㅆ"], 0.105, 0.08, 0.0, [340.0, 1750.0, 2850.0], 0.55, 7800.0, 0.2, 0.016),
    way(&["sh"], 0.105, 0.08, 0.0, [320.0, 2150.0, 2900.0], 0.6, 4300.0, 0.2, 0.018),
    way(&["z", "ㅈ"], 0.07, 0.25, 0.35, [290.0, 1800.0, 2800.0], 0.32, 6200.0, 0.05, 0.015),
    way(&["j"], 0.07, 0.3, 0.3, [280.0, 2200.0, 2900.0], 0.38, 4200.0, 0.05, 0.016),
    way(&["t", "ㅌ", "ㄸ"], 0.065, 0.68, 0.0, [330.0, 1850.0, 2850.0], 0.85, 5200.0, 0.4, 0.012),
    way(&["ch", "ㅊ", "ㅉ"], 0.095, 0.35, 0.0, [300.0, 2200.0, 2950.0], 0.6, 4500.0, 0.25, 0.015),
    way(&["ts"], 0.095, 0.35, 0.0, [330.0, 1750.0, 2850.0], 0.55, 7200.0, 0.2, 0.014),
    way(&["d", "ㄷ"], 0.05, 0.72, 0.32, [280.0, 1800.0, 2800.0], 0.4, 4800.0, 0.05, 0.013),
    way(&["n", "ㄴ"], 0.075, 1.0, 0.6, [270.0, 1750.0, 2700.0], 0.0, 2000.0, 0.0, 0.011),
    way(&["h", "ㅎ"], 0.075, 0.0, 0.0, [0.0, 0.0, 0.0], 0.05, 3000.0, 1.0, 0.02),
    way(&["f"], 0.075, 0.0, 0.0, [350.0, 1100.0, 2500.0], 0.2, 3200.0, 0.7, 0.02),
    way(&["b", "ㅂ"], 0.045, 0.85, 0.32, [270.0, 950.0, 2350.0], 0.12, 1300.0, 0.05, 0.013),
    way(&["p", "ㅍ", "ㅃ"], 0.06, 0.75, 0.0, [320.0, 950.0, 2350.0], 0.3, 1400.0, 0.4, 0.013),
    way(&["m", "ㅁ"], 0.08, 1.0, 0.6, [260.0, 900.0, 2250.0], 0.0, 1500.0, 0.0, 0.011),
    way(&["y"], 0.06, 0.0, 0.8, [320.0, 2650.0, 3300.0], 0.0, 3000.0, 0.0, 0.03),
    way(&["r", "l", "ㄹ"], 0.03, 1.0, 0.38, [380.0, 1550.0, 2350.0], 0.0, 3000.0, 0.0, 0.012),
    way(&["w"], 0.055, 0.0, 0.7, [330.0, 750.0, 2500.0], 0.0, 1500.0, 0.0, 0.028),
];

const LETTERS: [&str; 7] = ["a", "i", "u", "e", "o", "eo", "eu"];

/// `ra`, `shi`, `tsu`, `n`, `라`, `-` 같은 음절 하나.
pub fn syllable(word: &str) -> Option<Syllable> {
    if word == "-" || word == "ー" {
        return Some(HOLD);
    }
    if word == "n" || word == "응" {
        return Some(7);
    }
    let find = |c: &str| WAYS.iter().position(|w| w.names.contains(&c));
    if word == "mm" || word == "음" {
        // 입을 다문 허밍. 음마다 입술을 살짝 고쳐 문다.
        return Some(find("m")? as u8 * 8 + 7);
    }
    let mut letters = word.chars();
    if let (Some(c), None) = (letters.next(), letters.next()) {
        let code = c as u32;
        if (0xAC00..0xD7A4).contains(&code) {
            const FIRST: [&str; 19] = ["ㄱ", "ㄲ", "ㄴ", "ㄷ", "ㄸ", "ㄹ", "ㅁ", "ㅂ", "ㅃ", "ㅅ", "ㅆ", "ㅇ", "ㅈ", "ㅉ", "ㅊ", "ㅋ", "ㅌ", "ㅍ", "ㅎ"];
            // ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣ. 겹모음은 마지막 소리로, 받침은 부르지 않는다.
            const MIDDLE: [u8; 21] = [0, 3, 0, 3, 5, 3, 5, 3, 4, 0, 3, 3, 4, 2, 5, 3, 1, 2, 6, 1, 1];
            let n = code - 0xAC00;
            let mid = (n / 28 % 21) as usize;
            let mut way = find(FIRST[(n / 588) as usize])?;
            if way == 0 {
                // 첫소리가 없으면 겹모음의 앞소리를 자음으로 쓴다.
                way = match mid {
                    2 | 3 | 6 | 7 | 12 | 17 => find("y")?,
                    9 | 10 | 11 | 14 | 15 | 16 => find("w")?,
                    _ => 0,
                };
            } else if way == find("s")? && matches!(mid, 2 | 3 | 6 | 7 | 12 | 16 | 17 | 20) {
                way = find("sh")?;
            }
            return Some(way as u8 * 8 + MIDDLE[mid]);
        }
    }
    let (at, vowel) = LETTERS.iter().enumerate().filter(|(_, v)| word.ends_with(**v)).max_by_key(|(_, v)| v.len())?;
    // 치 → chi 처럼 이미 적힌 소리만 받는다.
    Some(find(&word[..word.len() - vowel.len()])? as u8 * 8 + at as u8)
}

/// 이 음절이 박보다 얼마나 먼저 시작해야 하는가(초). 모음이 박에 열린다.
pub fn lead(s: Syllable) -> f32 {
    if s == HOLD { 0.0 } else { WAYS[(s / 8) as usize].len }
}

/// 두 극의 공명 하나. 0 Hz에서 1배다.
#[derive(Clone, Copy, Default)]
struct Pole {
    a: f32,
    b: f32,
    c: f32,
    one: f32,
    two: f32,
}

impl Pole {
    fn set(&mut self, hz: f32, wide: f32) {
        self.c = -exp2(-9.064_72 * wide / RATE);
        self.b = 2.0 * exp2(-4.532_36 * wide / RATE) * cos1(hz / RATE);
        self.a = 1.0 - self.b - self.c;
    }

    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.a * x + self.b * self.one + self.c * self.two;
        self.two = self.one;
        self.one = y + 1e-20;
        y
    }
}

pub struct Singer {
    rng: Rng,
    /// 지금 공명과 향하는 공명.
    now: [f32; 5],
    vowel: usize,
    way: usize,
    /// 음절이 시작한 뒤의 시간. 자음이 끝나면 `len`을 넘는다.
    since: f32,
    poles: [Pole; 5],
    phase: f32,
    /// 목소리·숨·바람의 크기(지금 값).
    hum: f32,
    puff: f32,
    wind: f32,
    vel: f32,
    want: f32,
    /// 음높이의 잔떨림.
    drift: f32,
    aim: f32,
    tilt: f32,
    blow: Svf,
    air: Svf,
    hole: Svf,
    /// 고르게 부르게 하는 크기 재기.
    size: f32,
    even: f32,
    last: f32,
    warm: f32,
    talk: bool,
    /// 성우처럼 부르는 입.
    act: Option<Box<Act>>,
}

impl Singer {
    pub fn new(syl: Option<Syllable>, vel: f32, seed: u32) -> Singer {
        let mut s = Singer {
            rng: Rng(seed.wrapping_mul(747_796_405) | 1),
            now: VOWELS[0],
            vowel: 0,
            way: 0,
            since: 0.0,
            poles: [Pole::default(); 5],
            phase: 0.0,
            hum: 0.0,
            puff: 0.0,
            wind: 0.0,
            vel,
            want: vel,
            drift: 0.0,
            aim: 0.0,
            tilt: 0.0,
            blow: Svf::default(),
            air: Svf::default(),
            hole: Svf::default(),
            size: 0.0,
            even: 1.0,
            last: 0.0,
            warm: 0.0,
            talk: false,
            act: None,
        };
        s.rng.next_u32();
        s.say(syl.filter(|s| *s != HOLD).or(Some(18 * 8)), vel);
        // 첫 음절은 그 자음의 입 모양에서 시작한다.
        s.now = s.shape();
        s
    }

    /// 성우처럼 부르게 한다.
    pub fn acting(mut self) -> Singer {
        self.act = Some(Box::new(Act::new(self.vowel)));
        self.now = self.shape();
        self
    }

    /// 다음 음절. 없거나 `HOLD`면 모음을 끈다.
    pub fn say(&mut self, syl: Option<Syllable>, vel: f32) {
        self.want = vel;
        let Some(s) = syl.filter(|s| *s != HOLD) else { return };
        self.vowel = (s % 8) as usize;
        self.way = ((s / 8) as usize).min(WAYS.len() - 1);
        self.since = 0.0;
        self.talk = true;
    }

    /// 지금 향하는 입 모양.
    fn shape(&self) -> [f32; 5] {
        let (w, mut to) = (&WAYS[self.way], if self.act.is_some() { PLACE[self.vowel] } else { VOWELS[self.vowel] });
        if self.since < w.len && w.place[0] > 0.0 {
            // 자음의 자리는 뒤따르는 모음 쪽으로 조금 끌린다.
            for k in 0..3 {
                to[k] = w.place[k] + 0.25 * (to[k] - w.place[k]);
            }
            to[0] = w.place[0];
        }
        to
    }

    /// `CONTROL` 표본. `inc`는 표본마다 도는 바퀴(음높이), `husk`는 숨소리, `throat`는 목의 크기(1보다 크면 어리다).
    pub fn sing(&mut self, inc: f32, husk: f32, throat: f32, out: &mut [f32; CONTROL]) {
        const DT: f32 = CONTROL as f32 / RATE;
        let w = &WAYS[self.way];
        let consonant = self.talk && self.since < w.len;
        let shut = consonant && self.since < w.len * w.shut;
        // 입
        let tau = if consonant { 0.012 } else if self.since < w.len + 0.09 { w.open } else { 0.03 };
        let go = 1.0 - decay(DT, tau);
        let to = self.shape();
        for (now, to) in self.now.iter_mut().zip(to) {
            *now += (to - *now) * go;
        }
        let hz = inc * RATE;
        let nasal = shut && matches!(w.names[0], "n" | "m") || self.vowel == 7 && !consonant;
        let loud = 0.35 + 0.65 * self.vel;
        for (k, pole) in self.poles.iter_mut().enumerate() {
            let mut f = self.now[k] * throat;
            if k == 0 {
                // 소프라노처럼 첫 공명을 음높이 위로 연다.
                f = f.max(hz * 1.03);
            } else if k == 1 {
                f = f.max(self.now[0] * throat + 250.0).max(hz * 1.5);
            }
            // 높이 부를수록 넓힌다. 뾰족하면 배음 하나만 튀어 콧소리가 된다.
            let wide = [110.0, 150.0, 230.0, 330.0, 420.0][k] * if nasal { 2.6 } else { 1.0 } + [0.42, 0.3, 0.2, 0.1, 0.1][k] * hz;
            pole.set(f.min(9000.0), wide);
        }
        // 성대와 바람
        let hum = if consonant { w.hum } else { 1.0 };
        let puff = if !consonant { 0.0 } else if shut { 0.0 } else { w.puff };
        // 성우는 모음이 서기 조금 전에 바람을 거둔다.
        let early = if self.act.is_some() && w.len > 0.08 { 0.016 } else { 0.0 };
        let wind = if consonant && !shut && self.since < w.len - early { w.wind } else { 0.0 };
        let (rise, fall) = (1.0 - decay(DT, 0.009), 1.0 - decay(DT, 0.006));
        let ease = |now: f32, to: f32| now + (to - now) * if to > now { rise } else { fall };
        let hum = ease(self.hum, hum);
        let puff = ease(self.puff, puff);
        let gentle = if w.shut < 0.2 { 0.022 } else { 0.004 };
        let wind = self.wind + (wind - self.wind) * (1.0 - decay(DT, if wind > self.wind { gentle } else { 0.012 }));
        self.vel += (self.want - self.vel) * (1.0 - decay(DT, 0.03));
        // 음높이: 느린 떠돎과 빠른 떨림, 그리고 음절 머리에서 아래로부터 올라붙기
        self.aim += (self.rng.bipolar() - self.aim) * 0.012;
        self.drift += (self.aim - self.drift) * 0.02;
        let scoop = if self.talk { -0.45 * decay(self.since, 0.035) } else { 0.0 };
        let bend = exp2((self.drift * 1.6 + 0.05 * self.rng.bipolar() + scoop) / 12.0);
        let inc = (inc * bend).min(0.2);
        // 세게 부를수록 성대가 빨리 닫혀 밝다.
        let open = 0.88 - 0.14 * self.vel;
        let dark = 1.0 - exp2(-9.064_72 * (1300.0 + 2600.0 * self.vel) / RATE);
        let band = Coef::new(w.at, 0.45);
        let top = Coef::new(6200.0, 0.0);
        let dip = Coef::new(if w.names[0] == "m" { 900.0 } else { 1900.0 }, 0.3);
        let step = 1.0 / CONTROL as f32;
        let alive = 1.0 + 1.2 * self.drift - 0.22 * decay((self.since - w.len).max(0.0), 0.07);
        let (h0, p0, w0) = (self.hum, self.puff, self.wind);
        if let Some(act) = self.act.as_mut() {
            let closed = consonant && w.hum > 0.0 && (w.shut > 0.2 && self.since < w.len * w.shut);
            let mouth = Mouth { inc, now: &self.now, vowel: self.vowel, shut: closed, open: tau, throat, vel: self.vel * alive.clamp(0.6, 1.3), hum, puff, husk, since: (self.since - w.len).max(0.0) };
            act.play(&mouth, &mut self.rng, out);
            // 이 사이로 새는 바람. ㅅ은 9 kHz 위에만, 시와 치는 4 kHz부터 선다. 터지는 소리는 거의 숨이다.
            let (mid, top) = match w.names[0] {
                "s" | "z" | "ts" => (0.03, 0.40),
                "sh" | "ch" | "j" => (0.38, 0.26),
                _ => (0.02, 0.05),
            };
            let (teeth, edge) = (Coef::new(4700.0, 0.35), Coef::new(9000.0, 0.3));
            for (i, o) in out.iter_mut().enumerate() {
                let x = (i + 1) as f32 * step;
                let n = self.rng.bipolar() * (w0 + (wind - w0) * x) * (0.35 + 0.65 * self.vel);
                let high = self.hole.run(&edge, self.air.run(&edge, n).2).2;
                *o += self.blow.run(&teeth, n).1 * mid + high * top;
            }
            (self.hum, self.puff, self.wind) = (hum, puff, wind);
            self.since += DT;
            return;
        }
        let even = self.even;
        let mut power = 0.0;
        for (i, o) in out.iter_mut().enumerate() {
            let x = (i + 1) as f32 * step;
            let (hum_now, puff_now, wind_now) = (h0 + (hum - h0) * x, p0 + (puff - p0) * x, w0 + (wind - w0) * x);
            self.phase += inc;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            let t = self.phase;
            // 열린 동안의 흐름을 미분한 모양. 닫히는 순간의 턱을 부드럽게 다듬는다.
            let mut g = if t < open { t / open * (2.0 - 3.0 * t / open) } else { 0.0 };
            let past = (t - open) / inc;
            if past > -1.0 && past < 0.0 {
                g += 0.5 * (past + 1.0) * (past + 1.0);
            } else if (0.0..1.0).contains(&past) {
                g -= 0.5 * (1.0 - past) * (1.0 - past);
            }
            self.tilt += (g - self.tilt) * dark;
            let noise = self.rng.bipolar();
            // 숨은 성대가 열려 있을 때 더 많이 샌다.
            let leak = husk * hum_now * if t < open { 1.0 } else { 0.35 } * 0.3 + 0.32 * puff_now;
            let mut y = self.tilt * hum_now * loud * alive + noise * leak;
            for p in self.poles.iter_mut() {
                y = p.run(y);
            }
            // 공명을 차례로 지나면 고음이 너무 깎인다. 입술에서 퍼지는 만큼 되돌린다.
            if nasal {
                let hole = self.hole.run(&dip, y);
                y = hole.0 + hole.2;
            }
            let lip = y + 3.4 * (y - self.last);
            self.last = y;
            power += lip * lip;
            let hiss = self.blow.run(&band, noise).1 * wind_now * 0.9;
            let breath = self.air.run(&top, noise).2 * hum_now * husk * 0.09 * if t < open { 1.0 } else { 0.4 };
            self.warm += (lip * even - self.warm) * 0.75;
            *o = 2.4 * soft(self.warm * 0.375) + (hiss + breath) * (0.5 + 0.5 * self.vel);
        }
        (self.hum, self.puff, self.wind) = (hum, puff, wind);
        // 음높이와 모음이 바뀔 때마다 크기가 널뛰지 않게 고른다.
        if !consonant && hum > 0.8 {
            let p = power * step;
            self.size += (p - self.size) * if self.size == 0.0 { 1.0 } else { 0.025 };
            let want = (0.22 / (self.size.sqrt() + 0.01)).clamp(0.15, 9.0) * (0.45 + 0.55 * self.vel) * if self.vowel == 7 { 1.6 } else { 1.0 };
            self.even += (want - self.even) * 0.05;
        }
        self.since += DT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syllables_are_read() {
        for (word, same) in [("ra", "라"), ("shi", "시"), ("n", "응"), ("yu", "유"), ("wa", "와"), ("ko", "코"), ("mm", "음"), ("-", "ー")] {
            assert_eq!(syllable(word).unwrap(), syllable(same).unwrap(), "{word}");
        }
        assert!(syllable("xq").is_none() && syllable("").is_none());
        assert_eq!(syllable("tsu").unwrap() % 8, 2);
        assert!(lead(syllable("sa").unwrap()) > lead(syllable("a").unwrap()));
    }

    /// 한 음절을 길게 불러 두 대역의 크기를 견준다.
    fn power(word: &str, hz: f32) -> impl Fn(f32) -> f32 {
        let mut s = Singer::new(syllable(word), 0.8, 7);
        let mut all = Vec::new();
        let mut buf = [0.0; CONTROL];
        for _ in 0..1500 {
            s.sing(hz / RATE, 0.1, 1.0, &mut buf);
            all.extend_from_slice(&buf);
        }
        assert!(all.iter().all(|x| x.is_finite() && x.abs() < 3.0), "{word} {hz}: {}", all.iter().fold(0.0f32, |a, b| a.max(b.abs())));
        let tail = all[8000..].to_vec();
        move |f: f32| {
            let c = Coef::new(f, 0.9);
            let mut v = Svf::default();
            tail.iter().map(|x| v.run(&c, *x).1).map(|y| y * y).sum::<f32>()
        }
    }

    #[test]
    fn vowels_have_their_own_colour() {
        let (a, i) = (power("a", 300.0), power("i", 300.0));
        // 이는 첫 공명이 낮고 둘째가 높다. 아는 가운데가 찬다.
        assert!(a(1200.0) / a(2850.0) > 4.0 * i(1200.0) / i(2850.0));
    }

    #[test]
    fn the_actor_is_clear_and_calm() {
        let ring = |word: &str, hz: f32, lo: f32, hi: f32| {
            let mut s = Singer::new(syllable(word), 0.8, 7).acting();
            let (a, b) = (Coef::new(lo, 0.9), Coef::new(hi, 0.9));
            let (mut va, mut vb, mut sum) = ([Svf::default(); 2], [Svf::default(); 2], [0.0f32; 2]);
            let mut buf = [0.0; CONTROL];
            for i in 0..1500 {
                s.sing(hz / RATE, 0.5, 1.0, &mut buf);
                for x in buf {
                    assert!(x.is_finite() && x.abs() < 3.0, "{word} {hz}: {x}");
                    let y = [va.iter_mut().fold(x, |x, v| v.run(&a, x).1), vb.iter_mut().fold(x, |x, v| v.run(&b, x).1)];
                    if i > 500 {
                        sum[0] += y[0] * y[0];
                        sum[1] += y[1] * y[1];
                    }
                }
            }
            sum[0] / sum[1]
        };
        // 이의 둘째 공명은 3 kHz에, 오의 둘째 공명은 1.1 kHz에 있다.
        assert!(ring("i", 300.0, 1100.0, 3000.0) < ring("o", 300.0, 1100.0, 3000.0) * 0.05);
        for w in ["ka", "sa", "shi", "ta", "chi", "tsu", "na", "ha", "fu", "ma", "ya", "ra", "wa", "ga", "za", "n", "mm"] {
            for hz in [180.0, 440.0, 1050.0] {
                ring(w, hz, 1000.0, 3000.0);
            }
        }
    }

    #[test]
    fn every_syllable_stays_calm() {
        for w in ["ka", "sa", "shi", "ta", "chi", "tsu", "na", "ha", "fu", "ma", "ya", "ra", "wa", "ga", "za", "ji", "da", "ba", "pa", "n", "reo"] {
            for hz in [180.0, 440.0, 900.0] {
                power(w, hz);
            }
        }
    }
}
