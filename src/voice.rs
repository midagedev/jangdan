//! 한 음을 내는 목소리.

use crate::RATE;
use crate::bow::{Bow, Touch};
use crate::hammer::{Hammer, Key};
use crate::vocal::{Breath, Vocal};
use crate::math::{Rng, cos1, exp2, sin1, soft, tan_pi};
use crate::patch::{Filter, Osc, Patch};
use crate::sing::{Singer, Syllable};

/// 엔벌로프와 필터 계수를 다시 셈하는 간격(표본).
pub const CONTROL: usize = 16;
const MAX: usize = 8;

/// 톱니파의 모서리를 둥글려 계단 잡음을 줄인다(polyBLEP).
#[inline]
pub fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// 상태 변수 필터(사다리꼴 적분).
#[derive(Clone, Copy, Default)]
pub struct Svf {
    s1: f32,
    s2: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Coef {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl Coef {
    pub fn new(hz: f32, res: f32) -> Coef {
        let g = tan_pi((hz / RATE).clamp(0.0002, 0.44));
        let k = 1.42 - 1.34 * res.clamp(0.0, 1.0);
        let a1 = 1.0 / (1.0 + g * (g + k));
        Coef { k, a1, a2: g * a1, a3: g * g * a1 }
    }
}

impl Svf {
    /// (저역, 대역, 고역)
    #[inline]
    pub fn run(&mut self, c: &Coef, x: f32) -> (f32, f32, f32) {
        let v3 = x - self.s2;
        let v1 = c.a1 * self.s1 + c.a2 * v3;
        let v2 = self.s2 + c.a2 * self.s1 + c.a3 * v3;
        self.s1 = 2.0 * v1 - self.s1;
        self.s2 = 2.0 * v2 - self.s2;
        (v2, v1, x - c.k * v1 - v2)
    }
}

/// 다이오드 사다리의 네 단. 되먹임을 표본 하나 늦추지 않고 푼다(17에서 스스로 운다).
#[derive(Clone, Copy, Default)]
struct Diode {
    s: [f32; 4],
}

#[derive(Clone, Copy, Default)]
struct Rungs {
    g: f32,
    k: f32,
    b: [f32; 4],
    a: [f32; 4],
}

impl Rungs {
    fn new(hz: f32, res: f32) -> Rungs {
        let g = tan_pi((hz / RATE * 0.707).clamp(0.0002, 0.4));
        let whole = 1.0 + 2.0 * g;
        let a4 = 1.0 / whole;
        let b4 = 2.0 * g * a4;
        let a3 = 1.0 / (whole - g * b4);
        let b3 = g * a3;
        let a2 = 1.0 / (whole - g * b3);
        let b2 = g * a2;
        Rungs { g, k: 16.4 * res.clamp(0.0, 1.0), b: [0.0, b2, b3, b4], a: [1.0 / (whole - g * b2), a2, a3, a4] }
    }
}

impl Diode {
    #[inline]
    fn run(&mut self, c: &Rungs, x: f32) -> f32 {
        let s = &mut self.s;
        // 되먹임이 저음을 깎으므로 조금 되돌린다.
        let x = x * (1.0 + 0.22 * c.k);
        let p4 = s[3] * c.a[3];
        let p3 = (s[2] + c.g * p4) * c.a[2];
        let p2 = (s[1] + c.g * p3) * c.a[1];
        // y4 = p + q * y1
        let p = p4 + c.b[3] * (p3 + c.b[2] * p2);
        let q = c.b[3] * c.b[2] * c.b[1];
        let y1 = (s[0] + c.g * (p2 + x - c.k * p)) / (1.0 / c.a[0] + c.g * c.k * q);
        // 되먹임까지 더한 입력을 둥글게 누르고 한 번 더 푼다.
        let u = 3.0 * soft((x - c.k * (p + q * y1)) / 3.0);
        let y1 = (s[0] + c.g * (p2 + u)) * c.a[0];
        let y2 = p2 + c.b[1] * y1;
        let y3 = p3 + c.b[2] * y2;
        let y4 = p4 + c.b[3] * y3;
        for (s, y) in s.iter_mut().zip([y1, y2, y3, y4]) {
            *s = 2.0 * y - *s;
        }
        y4
    }
}

/// 모음 다섯의 봉우리(Hz)와 크기. 높은 목소리 쪽으로 조금 올려 잡았다. 아 이 우 에 오.
const VOWELS: [[(f32, f32); 5]; 5] = [
    [(860.0, 1.0), (1340.0, 0.62), (3050.0, 0.26), (4100.0, 0.2), (5200.0, 0.1)],
    [(340.0, 1.0), (2650.0, 0.4), (3350.0, 0.32), (4300.0, 0.2), (5400.0, 0.1)],
    [(390.0, 1.0), (1420.0, 0.36), (2800.0, 0.2), (4000.0, 0.13), (5200.0, 0.06)],
    [(560.0, 1.0), (2250.0, 0.46), (3050.0, 0.3), (4200.0, 0.2), (5300.0, 0.1)],
    [(540.0, 1.0), (980.0, 0.7), (2850.0, 0.18), (4000.0, 0.14), (5200.0, 0.06)],
];

/// 입: 지금 봉우리들과 향하는 봉우리들.
struct Mouth {
    now: [(f32, f32); 5],
    aim: usize,
    /// 0 없음, 1 콧소리(ㄴㅁ), 2 바람(ㅅ), 3 터짐(ㅋㅌ).
    start: u32,
    since: f32,
    bank: [Svf; 10],
    dull: [f32; 2],
    hiss: [Svf; 2],
    rng: Rng,
}

impl Mouth {
    fn new(seed: u32) -> Mouth {
        let mut rng = Rng(seed.wrapping_mul(747_796_405) | 1);
        rng.next_u32();
        let aim = [0, 0, 1, 2, 3, 3, 4, 4][(rng.next_u32() >> 13) as usize % 8];
        let start = [0, 1, 1, 2, 3, 3][(rng.next_u32() >> 13) as usize % 6];
        let mut now = VOWELS[aim];
        // 콧소리는 입을 다문 데서 열린다.
        if start == 1 {
            now = [(280.0, 0.9), (1100.0, 0.12), (2500.0, 0.08), (3600.0, 0.04), (5000.0, 0.0)];
        }
        Mouth { now, aim, start, since: 0.0, bank: [Svf::default(); 10], dull: [0.0; 2], hiss: [Svf::default(); 2], rng }
    }

    /// 이어 부를 때는 자음 없이 모음만 바꾼다.
    fn turn(&mut self) {
        self.aim = (self.aim + 1 + (self.rng.next_u32() >> 13) as usize % 4) % 5;
        self.start = 0;
    }
}

/// 파형표의 틀 수와 한 틀의 길이.
const FRAMES: usize = 8;
const SIZE: usize = 1024;
/// 옥타브마다 배음을 반으로 줄인 벌. 높은 음에서도 접히지 않는다.
const SETS: usize = 9;

/// 파형표를 셈으로 만든다. 그래서 파일이 필요 없다.
pub fn table() -> Vec<f32> {
    let mut wave = [0.0f32; SIZE];
    for (i, x) in wave.iter_mut().enumerate() {
        *x = sin1(i as f32 / SIZE as f32);
    }
    let mut out = Vec::with_capacity(SETS * FRAMES * SIZE);
    for set in 0..SETS {
        for frame in 0..FRAMES {
            let mut sum = vec![0.0f32; SIZE];
            for h in 1..=(256usize >> set) {
                let n = h as f32;
                let odd = h % 2 == 1;
                let near = |c: f32, w: f32| 1.0 / (1.0 + (n - c) * (n - c) / (w * w));
                let a = match frame {
                    0 => if h == 1 { 1.0 } else { 0.0 },
                    1 => if odd { (if h % 4 == 1 { 1.0 } else { -1.0 }) / (n * n) } else { 0.0 },
                    2 => if odd { 1.0 / n } else { 0.0 },
                    3 => 1.0 / n,
                    4 => (0.25 + 2.5 * near(4.0, 1.2) + 1.6 * near(7.0, 1.5)) / n,
                    5 => (0.35 + 2.0 * near(2.0, 0.8) + 5.0 * near(15.0, 2.5)) / n,
                    6 => if matches!(h, 1 | 4 | 7 | 11 | 16) { 1.0 / n.sqrt() } else { 0.0 },
                    _ => if h % 5 == 1 || h % 7 == 3 { 1.0 / n.sqrt() } else { 0.0 },
                };
                if a != 0.0 {
                    for (i, x) in sum.iter_mut().enumerate() {
                        *x += a * wave[i * h % SIZE];
                    }
                }
            }
            let power = sum.iter().map(|x| x * x).sum::<f32>() / SIZE as f32;
            let g = 0.55 / power.sqrt().max(1e-6);
            out.extend(sum.iter().map(|x| x * g));
        }
    }
    out
}

/// 표에서 `t`(0~1) 자리의 값. 이웃한 두 틀을 섞는다.
#[inline]
fn look(table: &[f32], set: usize, pos: f32, t: f32) -> f32 {
    let place = pos.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
    let f = (place as usize).min(FRAMES - 2);
    let x = t * SIZE as f32;
    let i = x as usize;
    let part = x - i as f32;
    let (i, j) = (i % SIZE, (i + 1) % SIZE);
    let of = |f: usize| {
        let at = (set * FRAMES + f) * SIZE;
        table[at + i] + (table[at + j] - table[at + i]) * part
    };
    let a = of(f);
    a + (of(f + 1) - a) * (place - f as f32)
}

/// 되먹임에 쓰는 짧은 고리. 현과 콤 필터가 같이 쓴다.
const LOOP: usize = 2048;

struct Loop {
    buf: Vec<f32>,
    at: usize,
    last: f32,
}

impl Loop {
    fn new() -> Loop {
        Loop { buf: vec![0.0; LOOP], at: 0, last: 0.0 }
    }

    /// `delay` 표본 전의 값.
    #[inline]
    fn read(&self, delay: f32) -> f32 {
        let d = delay.clamp(1.0, (LOOP - 2) as f32);
        let i = d as usize;
        let a = self.buf[(self.at + LOOP - i) % LOOP];
        let b = self.buf[(self.at + LOOP - i - 1) % LOOP];
        a + (b - a) * (d - i as f32)
    }

    #[inline]
    fn write(&mut self, x: f32) {
        self.buf[self.at] = if x.abs() < 1e-15 { 0.0 } else { x };
        self.at = (self.at + 1) % LOOP;
    }
}

pub struct Voice {
    osc: Osc,
    n: usize,
    phase: [f32; MAX],
    tune: [f32; MAX],
    left: [f32; MAX],
    right: [f32; MAX],
    mod1: f32,
    mod2: f32,
    sub: f32,
    rng: Rng,
    low: [Svf; 2],
    /// 지금 음높이(MIDI)와 향하는 음높이.
    pitch: f32,
    target: f32,
    vel: f32,
    age: f32,
    level: f32,
    peaked: bool,
    /// 손을 뗄 때까지 남은 표본.
    hold: i64,
    pub done: bool,
    /// 워블의 속도(초당 횟수)와 이 음이 시작한 뒤의 시간.
    wob: f32,
    swing: f32,
    form: [Svf; 4],
    /// 가파른 로우패스의 첫 단.
    first: [Svf; 2],
    comb: Vec<Loop>,
    wire: Vec<Loop>,
    diode: [Diode; 2],
    mouth: Option<Box<Mouth>>,
    singer: Option<Box<Singer>>,
    bow: Option<Box<Bow>>,
    hammer: Option<Box<Hammer>>,
    vocal: Option<Box<Vocal>>,
    /// 음마다 다른 정도와, 이 음만의 밝기(옥타브)·변조 깊이·떠도는 빠르기와 자리.
    life: f32,
    tint: f32,
    bend: f32,
    roam: [(f32, f32); MAX],
}

impl Voice {
    pub fn new(p: &Patch, pitch: i32, vel: f32, hold: i64, wob: f32, seed: u32) -> Voice {
        let mut rng = Rng(seed.wrapping_mul(2_654_435_761) | 1);
        rng.next_u32();
        let n = (p.uni as usize).clamp(1, MAX);
        let mut v = Voice {
            osc: p.osc,
            n,
            phase: [0.0; MAX],
            tune: [1.0; MAX],
            left: [0.0; MAX],
            right: [0.0; MAX],
            mod1: 0.0,
            mod2: 0.0,
            sub: 0.0,
            rng,
            low: [Svf::default(); 2],
            pitch: pitch as f32,
            target: pitch as f32,
            vel,
            age: 0.0,
            level: 0.0,
            peaked: false,
            hold,
            done: false,
            wob,
            swing: 0.0,
            form: [Svf::default(); 4],
            first: [Svf::default(); 2],
            comb: Vec::new(),
            wire: Vec::new(),
            diode: [Diode::default(); 2],
            singer: None,
            bow: (p.osc == Osc::Bow).then(|| Box::new(Bow::new(pitch as f32 + 12.0 * p.oct, vel, hold, p.body, n, p.det, p.spread, seed))),
            hammer: (p.osc == Osc::Hammer).then(|| {
                let key = Key { felt: p.damp, ring: p.d, det: p.det, spread: p.spread, knock: p.bite, warm: p.warm };
                Box::new(Hammer::new(pitch as f32 + 12.0 * p.oct, vel, &key, seed))
            }),
            vocal: (p.osc == Osc::Vocal).then(|| Box::new(Vocal::new(pitch as f32 + 12.0 * p.oct, vel, hold, wob, n, p.det, p.spread, seed))),
            life: 0.0,
            tint: 0.0,
            bend: 1.0,
            roam: [(0.0, 0.0); MAX],
            mouth: (p.osc == Osc::Sing).then(|| Box::new(Mouth::new(seed))),
        };
        if p.filter == Filter::Comb {
            v.comb = vec![Loop::new(), Loop::new()];
        }
        if p.osc == Osc::String {
            // 줄을 퉁기는 순간은 한 주기만큼의 잡음이다. 세게 칠수록 밝다.
            for _ in 0..2 {
                let mut w = Loop::new();
                let mut dull = 0.0;
                for x in w.buf.iter_mut() {
                    dull += (v.rng.bipolar() - dull) * (0.25 + 0.7 * vel).min(1.0);
                    *x = dull;
                }
                v.wire.push(w);
            }
        }
        let norm = 1.0 / (n as f32).sqrt();
        for i in 0..n {
            let x = if n == 1 { 0.0 } else { 2.0 * i as f32 / (n - 1) as f32 - 1.0 };
            // 원조 슈퍼소는 안쪽 겹이 훨씬 촘촘하다.
            let far = if p.jp > 0.0 && n == 7 { [-1.0, -0.572, -0.178, 0.0, 0.181, 0.565, 0.977][i] } else { x };
            v.tune[i] = exp2(far * p.det / 1200.0);
            v.phase[i] = if n == 1 { 0.0 } else { v.rng.unit() };
            // 이웃한 파형이 좌우로 갈리게 부호를 번갈아 둔다.
            let side = if i % 2 == 0 { x } else { -x } * p.spread;
            v.left[i] = norm * cos1((side + 1.0) * 0.125) * 1.414;
            v.right[i] = norm * sin1((side + 1.0) * 0.125) * 1.414;
        }
        v
    }

    /// 같은 음도 칠 때마다 조금 다르고, 겹마다 음높이가 따로 천천히 떠돈다.
    pub fn alive(mut self, life: f32, seed: u32) -> Voice {
        if life <= 0.0 || self.osc == Osc::Singer {
            return self;
        }
        let mut rng = Rng(seed.wrapping_mul(1_597_334_677) | 1);
        rng.next_u32();
        self.life = life;
        self.tint = 0.3 * life * rng.bipolar();
        self.bend = 1.0 + 0.16 * life * rng.bipolar();
        for r in self.roam.iter_mut() {
            *r = (0.25 + 0.9 * rng.unit(), rng.unit());
        }
        self
    }

    /// 어택 없이 다음 음으로 미끄러진다.
    pub fn slide(&mut self, pitch: i32, hold: i64, wob: f32) {
        self.wob = wob;
        self.swing = 0.0;
        if let Some(m) = self.mouth.as_mut() {
            m.turn();
        }
        self.target = pitch as f32;
        self.hold = hold;
    }

    /// 가사를 부르는 목소리가 된다.
    pub fn singing(mut self, syl: Option<Syllable>, act: bool, seed: u32) -> Voice {
        let s = Singer::new(syl, self.vel, seed);
        self.singer = Some(Box::new(if act { s.acting() } else { s }));
        self
    }

    /// 이 음의 모음(성악).
    pub fn vowel(mut self, syl: Option<Syllable>) -> Voice {
        if let Some(v) = self.vocal.as_mut() {
            v.vowel(syl);
        }
        self
    }

    /// 숨을 끊지 않고 다음 음절을 부른다.
    pub fn say(&mut self, pitch: i32, oct: f32, vel: f32, hold: i64, syl: Option<Syllable>) {
        if let Some(s) = self.singer.as_mut() {
            s.say(syl, vel);
        }
        if let Some(b) = self.bow.as_mut() {
            b.say(pitch as f32 + oct, vel, hold);
        }
        if let Some(v) = self.vocal.as_mut() {
            v.vowel(syl);
            v.say(pitch as f32 + oct, vel, hold);
        }
        self.age = 0.0;
        self.target = pitch as f32;
        self.hold = hold;
    }

    /// 활을 뒤집어 다음 음을 켠다.
    pub fn stroke(&mut self, pitch: i32, oct: f32, vel: f32, hold: i64) {
        if let Some(b) = self.bow.as_mut() {
            b.stroke(pitch as f32 + oct, vel, hold);
        }
        self.age = 0.0;
        self.target = pitch as f32;
        self.hold = hold;
    }

    /// 켜고 있던 활인가(방금 시작한 음은 아니다).
    pub fn bowing(&self) -> bool {
        self.bow.is_some() && self.age > 0.02 && self.held()
    }

    /// 손을 뗀다.
    pub fn release(&mut self) {
        self.hold = self.hold.min(0);
    }

    pub fn held(&self) -> bool {
        self.hold > 0 && !self.done
    }

    /// `out`(좌우 번갈아)에 더한다. 길이는 `CONTROL`의 배수.
    pub fn add(&mut self, p: &Patch, table: &[f32], out: &mut [f32]) {
        for chunk in out.chunks_exact_mut(2 * CONTROL) {
            if self.done {
                return;
            }
            self.step(p, table, chunk);
        }
    }

    fn step(&mut self, p: &Patch, table: &[f32], out: &mut [f32]) {
        const DT: f32 = CONTROL as f32 / RATE;
        // 음량
        let from = self.level;
        if self.hold <= 0 {
            self.level *= exp2(-6.0 * DT / p.r.max(0.004));
        } else if self.bow.is_some() || self.vocal.is_some() {
            // 켜는 힘은 활이 스스로 정한다.
            self.level = 1.0;
            self.peaked = true;
        } else if !self.peaked {
            self.level += DT / p.a.max(0.0004);
            if self.level >= 1.0 {
                self.level = 1.0;
                self.peaked = true;
            }
        } else {
            self.level = p.s + (self.level - p.s) * exp2(-5.0 * DT / p.d.max(0.004));
        }
        if self.level < 0.0002 && (self.peaked || self.hold <= 0) {
            self.done = true;
        }
        self.hold -= CONTROL as i64;
        // 음높이
        let slide = if p.glide > 0.001 { exp2(-6.0 * DT / p.glide) } else { 0.0 };
        self.pitch = self.target + (self.pitch - self.target) * slide;
        let mut semis = self.pitch - 69.0 + 12.0 * p.oct;
        if p.penv != 0.0 {
            semis += p.penv * exp2(-6.0 * self.age / p.pdec.max(0.001));
        }
        if p.vib > 0.0 && self.age > p.vibd {
            if self.singer.is_some() {
                let own = self.target * 0.37;
                let own = own - (own as i32) as f32;
                let t = self.age - p.vibd;
                semis += (t * 1.8).min(1.0) * p.vib * 0.01 * (0.75 + 0.5 * own) * sin1(t * p.vibr * (0.94 + 0.12 * own));
            } else {
                let grow = ((self.age - p.vibd) * 4.0).min(1.0);
                semis += grow * p.vib * 0.01 * sin1(self.age * p.vibr);
            }
        }
        let inc = (440.0 * exp2(semis / 12.0) / RATE).min(0.45);
        let mut tune = self.tune;
        if self.life > 0.0 {
            // 5센트 안쪽. 아주 작은 폭이라 지수 대신 곧은 선으로 셈한다.
            for (t, (rate, at)) in tune.iter_mut().zip(&self.roam).take(self.n) {
                *t *= 1.0 + 0.002_9 * self.life * sin1(self.age * rate + at);
            }
        }
        let mut sung = [0.0f32; CONTROL];
        if let Some(m) = self.singer.as_mut() {
            m.sing(inc, p.husk, p.throat, &mut sung);
        }
        let mut bowed = [0.0f32; 2 * CONTROL];
        if let Some(b) = self.bow.as_mut() {
            b.play(&Touch { vib: p.vib, vibr: p.vibr, vibd: p.vibd, glide: p.glide, rise: p.a, husk: p.husk, size: p.body }, &mut bowed);
        }
        if let Some(v) = self.vocal.as_mut() {
            let held = self.hold > -(CONTROL as i64);
            v.play(&Breath { vib: p.vib, vibr: p.vibr, vibd: p.vibd, glide: p.glide, rise: p.a, husk: p.husk, ah: p.ah, throat: p.throat, held }, &mut bowed);
        }
        if let Some(h) = self.hammer.as_mut() {
            h.play(&mut bowed);
            self.done |= h.silent();
        }
        // 필터
        let filtered = p.cut < 17500.0 || p.filter != Filter::Low;
        let bright = p.env * exp2(-6.0 * self.age / p.envd.max(0.004)) * (0.4 + 0.6 * self.vel);
        // 닫힌 데서 시작해 열렸다가 닫힌다.
        let open = if self.wob > 0.0 { 0.5 - 0.5 * cos1(self.swing * self.wob) } else { 1.0 };
        self.swing += DT;
        let hard = if self.vel > 0.9 { p.acc } else { 0.0 };
        let bright = bright + hard * (0.5 + 0.9 * exp2(-6.0 * self.age / 0.12));
        let hz = p.cut * exp2(-p.wdep * (1.0 - open)) * exp2(bright + (self.vel - 0.78) * 0.8 + (self.target - 60.0) / 36.0 + self.tint);
        let coef = Coef::new(hz.min(19000.0), p.res);
        let plain = Coef::new(hz.min(19000.0), 0.0);
        let rungs = if p.filter == Filter::Diode { Rungs::new(hz.min(16000.0), p.res + 0.1 * hard) } else { Rungs::default() };
        let (span, hold) = (RATE / hz.clamp(24.0, 12000.0), 0.985 * p.res.clamp(0.0, 1.0));
        // 모음 두 봉우리: 우(300, 870) → 아(730, 1200) → 이(300, 2300)
        let voiced = p.form > 0.0;
        let (one, two) = if open < 0.5 {
            (300.0 + 860.0 * open, 870.0 + 660.0 * open)
        } else {
            (1160.0 - 860.0 * open, 100.0 + 2200.0 * open)
        };
        let (one, two) = (Coef::new(one, 0.86), Coef::new(two, 0.9));
        let push = 1.0 + 9.0 * p.grit;
        let back = 1.0 / (1.0 + 1.5 * p.grit);
        // 변조
        let fall = exp2(-6.0 * self.age / p.idxd.max(0.004));
        let index = p.index * (p.idxs + (1.0 - p.idxs) * fall) * (0.35 + 0.75 * self.vel) * 0.159_155 * self.bend;
        let index2 = p.index2 * exp2(-16.0 * self.age / p.idxd.max(0.004)) * self.vel * 0.159_155;
        let ratio = 1.0 + (p.sync.clamp(1.0, 12.0) - 1.0) * (p.idxs + (1.0 - p.idxs) * fall);
        let folds = 0.25 * (1.0 + 7.0 * p.fold);
        let mut set = 0;
        while set + 1 < SETS && inc * (256 >> set) as f32 > 0.5 {
            set += 1;
        }
        // 줄: 한 바퀴 도는 동안 줄어드는 정도와, 어둡게 하는 필터.
        let period = 1.0 / inc.max(0.0006);
        let damp = 0.5 * p.damp.clamp(0.0, 1.0);
        let keep = exp2(-9.97 * period / (p.d.max(0.05) * RATE));
        let duty = (p.duty + p.pwm * sin1(self.age * 0.7)).clamp(0.04, 0.96);

        // 입을 움직인다. 첫 봉우리는 부르는 음보다 낮아질 수 없다(성악의 방식).
        let mut shape = [Coef::default(); 5];
        let mut loud = [0.0f32; 5];
        let (mut hiss, mut hush) = (0.0, 1.0);
        let airy = Coef::new(5200.0, 0.3);
        if let Some(m) = self.mouth.as_mut() {
            let k = 1.0 - exp2(-6.0 * DT / 0.06);
            let base = inc * RATE;
            let aims = &VOWELS[m.aim];
            for (i, (now, aim)) in m.now.iter_mut().zip(aims).enumerate() {
                let hz = if i == 0 { aim.0.max(base * 1.04) } else { aim.0.max(base * (1.6 + i as f32 * 0.8)) };
                now.0 += (hz - now.0) * k;
                now.1 += (aim.1 - now.1) * k;
                shape[i] = Coef::new(now.0, if i == 0 { 0.88 } else { 0.95 });
                loud[i] = now.1 * if i == 0 { 0.34 } else { 0.24 };
            }
            let t = m.since;
            (hiss, hush) = match m.start {
                1 => (0.0, 0.45 + 0.55 * (t / 0.05).min(1.0)),
                2 => (0.5 * (1.0 - t / 0.07).max(0.0), (t / 0.06).min(1.0)),
                3 => (0.8 * exp2(-6.0 * t / 0.022), ((t - 0.012) / 0.02).clamp(0.0, 1.0)),
                _ => (0.0, 1.0),
            };
            m.since += DT;
        }

        let amp = if self.bow.is_some() || self.vocal.is_some() { 1.0 } else { self.vel * (0.45 + 0.55 * self.vel) };
        let mut gain = from * amp;
        let ramp = (self.level * amp - gain) / CONTROL as f32;
        for (at, frame) in out.chunks_exact_mut(2).enumerate() {
            let (mut l, mut r) = (0.0, 0.0);
            match self.osc {
                Osc::Saw => {
                    for i in 0..self.n {
                        let dt = inc * tune[i];
                        let t = turn(&mut self.phase[i], dt);
                        let x = 2.0 * t - 1.0 - blep(t, dt);
                        l += x * self.left[i];
                        r += x * self.right[i];
                    }
                }
                Osc::Pulse => {
                    for i in 0..self.n {
                        let dt = inc * tune[i];
                        let t = turn(&mut self.phase[i], dt);
                        let mut u = t + 1.0 - duty;
                        if u >= 1.0 {
                            u -= 1.0;
                        }
                        let x = if t < duty { 1.0 } else { -1.0 } + blep(t, dt) - blep(u, dt) + 1.0 - 2.0 * duty;
                        l += x * self.left[i];
                        r += x * self.right[i];
                    }
                }
                Osc::Fm => {
                    let a = sin1(turn(&mut self.mod1, inc * p.ratio)) * index;
                    let b = sin1(turn(&mut self.mod2, inc * p.ratio2)) * index2;
                    if self.n == 1 {
                        let x = sin1(turn(&mut self.phase[0], inc) + a + b + 2.0);
                        l = x;
                        r = x;
                    } else {
                        for i in 0..self.n {
                            // 변조 깊이도 조금씩 달라야 겹이 따로 들린다.
                            let bend = (a + b) * (1.0 + 0.12 * i as f32);
                            let x = sin1(turn(&mut self.phase[i], inc * tune[i]) + bend + 4.0);
                            l += x * self.left[i];
                            r += x * self.right[i];
                        }
                    }
                }
                Osc::Tri => {
                    let t = turn(&mut self.phase[0], inc);
                    l = 1.0 - 4.0 * (t - 0.5).abs();
                    if p.coarse > 1.0 {
                        l = ((l + 1.0) * 0.5 * (p.coarse - 1.0) + 0.5) as i32 as f32 / (p.coarse - 1.0) * 2.0 - 1.0;
                    }
                    r = l;
                }
                Osc::Sine => {
                    l = sin1(turn(&mut self.phase[0], inc));
                    r = l;
                }
                Osc::Table => {
                    for i in 0..self.n {
                        let t = turn(&mut self.phase[i], inc * tune[i]);
                        let x = look(table, set, p.pos, t);
                        l += x * self.left[i];
                        r += x * self.right[i];
                    }
                }
                Osc::Sync => {
                    // 묶인 사인이 주기마다 처음으로 돌아간다. 끝에서 0이 되는 창이 이음매를 없앤다.
                    for i in 0..self.n {
                        let t = turn(&mut self.phase[i], inc * tune[i]);
                        let x = 1.5 * sin1(t * ratio) * (1.0 - t);
                        l += x * self.left[i];
                        r += x * self.right[i];
                    }
                }
                Osc::String => {
                    let bend = exp2(p.det / 1200.0);
                    let mut ends = [0.0; 2];
                    for (k, w) in self.wire.iter_mut().enumerate() {
                        let long = if k == 0 { period } else { period * bend };
                        // 어둡게 하는 필터가 `damp` 표본을 늦추므로 그만큼 뺀다.
                        let x = w.read(long - damp);
                        let y = (x + (w.last - x) * damp) * keep;
                        w.last = x;
                        w.write(y);
                        ends[k] = x * 1.6;
                    }
                    let mid = 0.5 * (ends[0] + ends[1]);
                    l = mid + (ends[0] - mid) * p.spread;
                    r = mid + (ends[1] - mid) * p.spread;
                }
                Osc::Sing => {
                    let Some(m) = self.mouth.as_mut() else { continue };
                    let (mut a, mut b) = (0.0, 0.0);
                    for i in 0..self.n {
                        let dt = inc * tune[i];
                        let t = turn(&mut self.phase[i], dt);
                        let x = 2.0 * t - 1.0 - blep(t, dt);
                        a += x * self.left[i];
                        b += x * self.right[i];
                    }
                    let breath = m.rng.bipolar();
                    for (k, x) in [a, b].into_iter().enumerate() {
                        // 성대의 파형은 톱니보다 둥글다.
                        m.dull[k] += 0.2 * (x - m.dull[k]);
                        let x = (0.7 * m.dull[k] + 0.3 * x + 0.03 * breath) * hush;
                        // 가슴 울림. 이것이 모자라면 코맹맹이가 된다.
                        let mut y = 0.42 * m.dull[k] * hush;
                        for i in 0..5 {
                            let v = m.bank[k * 5 + i].run(&shape[i], x).1 * loud[i];
                            y += if i == 2 { -v } else { v };
                        }
                        y += m.hiss[k].run(&airy, breath).2 * hiss * 0.35;
                        if k == 0 {
                            l = y;
                        } else {
                            r = y;
                        }
                    }
                }
                Osc::Singer => {
                    l = sung[at];
                    r = l;
                }
                Osc::Bow | Osc::Hammer | Osc::Vocal => {
                    l = bowed[2 * at];
                    r = bowed[2 * at + 1];
                }
                Osc::Noise => {
                    l = self.rng.bipolar();
                    r = self.rng.bipolar();
                }
            }
            if p.air > 0.0 {
                l += p.air * self.rng.bipolar();
                r += p.air * self.rng.bipolar();
            }
            if p.grit > 0.0 {
                l = soft(l * push) * back;
                r = soft(r * push) * back;
            }
            if p.fold > 0.0 {
                l = sin1(l * folds);
                r = sin1(r * folds);
            }
            if voiced {
                let a = self.form[0].run(&one, l).1 + 0.8 * self.form[1].run(&two, l).1;
                let b = self.form[2].run(&one, r).1 + 0.8 * self.form[3].run(&two, r).1;
                l += (a - l) * p.form;
                r += (b - r) * p.form;
            }
            if filtered {
                match p.filter {
                    Filter::Low => {
                        l = self.low[0].run(&coef, l).0;
                        r = self.low[1].run(&coef, r).0;
                    }
                    Filter::Steep => {
                        l = self.low[0].run(&coef, self.first[0].run(&plain, l).0).0;
                        r = self.low[1].run(&coef, self.first[1].run(&plain, r).0).0;
                    }
                    Filter::Band => {
                        l = self.low[0].run(&coef, l).1;
                        r = self.low[1].run(&coef, r).1;
                    }
                    Filter::High => {
                        l = self.low[0].run(&coef, l).2;
                        r = self.low[1].run(&coef, r).2;
                    }
                    Filter::Notch => {
                        let (a, b) = (self.low[0].run(&coef, l), self.low[1].run(&coef, r));
                        l = a.0 + a.2;
                        r = b.0 + b.2;
                    }
                    Filter::Diode => {
                        l = self.diode[0].run(&rungs, l);
                        r = self.diode[1].run(&rungs, r);
                    }
                    Filter::Comb => {
                        for (w, x) in self.comb.iter_mut().zip([&mut l, &mut r]) {
                            let y = *x + w.read(span) * hold;
                            w.write(y);
                            // 울림이 셀수록 커지므로 그만큼 줄인다.
                            *x = y * (1.0 - hold * hold).sqrt();
                        }
                    }
                }
            }
            if p.sub > 0.0 {
                // 필터 뒤에 더해야 낮은 음이 늘 같은 크기다.
                let x = p.sub * sin1(turn(&mut self.sub, inc * 0.5));
                l += x;
                r += x;
            }
            gain += ramp;
            frame[0] += l * gain;
            frame[1] += r * gain;
        }
        self.age += DT;
    }
}

#[inline]
fn turn(phase: &mut f32, inc: f32) -> f32 {
    let mut t = *phase + inc;
    while t >= 1.0 {
        t -= 1.0;
    }
    *phase = t;
    t
}
