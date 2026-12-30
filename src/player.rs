//! 악보를 블록 단위로 연주한다. 명령줄과 웹이 같은 코드를 쓴다.

use crate::amp::Amp;
use crate::bow;
use crate::desk::{Bands, Ear, Give, Tone, Width};
use crate::fx::{CEILING, Chorus, Crusher, Delay, Echo, Flanger, Gator, Hand, Master, Phaser, Punch, Reverb, Smash, Squash, Tape, Vinyl, pair};
use crate::loud::Meter;
use crate::math::{Rng, cos1, exp2, gain, log2, sin1, soft};
use crate::patch::{Drum, Osc, Patch};
use crate::rhythm::TICKS;
use crate::room::{Shimmer, Small, Gated, Plate, Rumble};
use crate::moves::Move;
use crate::score::{BAR, Lfo, MIX, Ride, Score, Shape};
use crate::sing::{Syllable, lead, syllable};
use crate::voice::{self, Coef, Svf, Voice};
use crate::{BLOCK, RATE, drums};

struct Event {
    /// 블록으로 센 시작과 그 안의 표본.
    frame: i64,
    hold: i64,
    pitch: i32,
    vel: f32,
    /// 초당 워블 횟수.
    wob: f32,
    slur: bool,
    syl: Option<Syllable>,
}

struct Hit {
    /// 아직 시작하지 않았으면 음수.
    at: i64,
    vel: f32,
    /// 이 세기로 만든 벌 가운데 하나. 없으면 파트의 소리를 튼다.
    own: Option<usize>,
}

struct Track {
    patch: Patch,
    events: Vec<Event>,
    next: usize,
    voices: Vec<Voice>,
    /// 사람이 누르고 있거나 막 뗀 음. 곡의 음과 섞이지 않는다.
    fingers: Vec<(i32, Voice)>,
    sample: Vec<f32>,
    hits: Vec<Hit>,
    chorus: Option<Chorus>,
    squash: Option<Squash>,
    tint: Option<Tone>,
    give: Option<Give>,
    high: [Svf; 2],
    thin: Coef,
    left: f32,
    right: f32,
    table: Vec<f32>,
    gator: Option<(Gator, [Vec<bool>; 3])>,
    phaser: Option<Phaser>,
    flanger: Option<Flanger>,
    crusher: Option<Crusher>,
    amp: Option<Box<Amp>>,
    delay: Option<Delay>,
    ring: f32,
    chop: f32,
    lfos: Vec<Lfo>,
    rides: Vec<Ride>,
    /// 손을 놓으면 돌아갈 음색.
    rest: Patch,
    door: [Svf; 4],
    doors: [Coef; 2],
    /// 한 칸의 표본 수.
    cell: f64,
    /// 음이 없어도 소리가 남는 장치가 있다.
    rings: bool,
    sway: f32,
    on: bool,
    meter: Option<Meter>,
    most: usize,
    rng: Rng,
    bar: f32,
    /// 칠 때마다 다른 타악의 벌들과, 세기마다 어느 벌을 쓰는가(방금 쓴 자리 포함).
    shelf: Vec<Vec<f32>>,
    takes: Vec<(f32, Vec<usize>, usize)>,
    /// 미리 골라 둔 벌. 연주 중에 소리를 만들지 않으려고 쓴다.
    ready: Vec<Option<usize>>,
    /// 사람이 쥔 값. 악보의 손보다 앞선다.
    grips: Vec<(String, f32)>,
    /// 적힌 움직임과, 지금 그것이 쥐고 있는 손잡이.
    moves: Vec<Move>,
    led: Vec<String>,
    live: bool,
    /// 방금 낸 소리의 크기(꼭대기). 재는 판에서만.
    loud: f32,
}

/// 세기 하나에 만들어 두는 벌의 수. 이만큼이면 같은 소리가 잇따르지 않는다.
const TAKES: usize = 5;

pub struct Player {
    tracks: Vec<Track>,
    kicks: Vec<i64>,
    kick: usize,
    /// 스네어·박수가 친 때.
    cracks: Vec<i64>,
    next_crack: usize,
    crack: f32,
    punch: Option<(Punch, f32)>,
    small: Option<(Small, f32)>,
    life: f32,
    parts_only: bool,
    /// 곡은 멈춘 채 사람이 누른 음만 울린다.
    idle: bool,
    frame: i64,
    /// 악보가 끝나는 표본(꼬리 제외).
    pub end: i64,
    dip: i64,
    reverb: Reverb,
    plate: Option<Plate>,
    gated: Option<Gated>,
    shimmer: Option<Shimmer>,
    rumble: Option<Rumble>,
    echo: Echo,
    master: Master,
    tape: Tape,
    vinyl: Vinyl,
    /// 리미터 앞에서 곱하는 배율. `Player::level`이 정한다.
    pub volume: f32,
    seed: u32,
    pump: f32,
    drums: f32,
    smash: Smash,
    tone: Option<Tone>,
    /// 마지막 단에 들어가기 전 소리를 모아 둔다(믹싱할 때만).
    raw: Option<Vec<[f32; 2]>>,
    bands: Option<Bands>,
    width: Option<Width>,
    /// 주인공이 낸 소리를 듣는 귀.
    ear: Ear,
    /// 여운을 기다리는 초.
    tail: f32,
    bus: [f32; 2 * BLOCK],
    /// `mix.` 손잡이. 쓰지 않는 곡에는 없다.
    hand: Option<Hand>,
    rides: Vec<Ride>,
    /// 사람이 쥔 `mix.` 값과, 지금 듣는 값.
    grips: [Option<f32>; MIX.len()],
    moves: Vec<Move>,
    pub hands: [f32; MIX.len()],
    step: f64,
    /// 오실로스코프가 보는 파트와, 그 파트가 방금 낸 소리(모노). `at`이 가장 오래된 자리다.
    watch: Option<usize>,
    scope: Vec<f32>,
    at: usize,
}

/// 오실로스코프가 쥐고 있는 표본 수.
pub const SCOPE: usize = 2048;

/// 파트의 음량을 잴 때 듣는 네 마디 덩이의 수.
const MANY: usize = 2;

impl Player {
    pub fn new(score: &Score) -> Player {
        let step = score.tick() * RATE as f64;
        let mut kicks = Vec::new();
        let mut cracks = Vec::new();
        let mut tracks = Vec::new();
        let mut tail = 2.5f32.max(score.space as f32 * 1.2);
        for (index, part) in score.parts.iter().enumerate() {
            let p = part.patch.clone();
            let events = events(score, index, step);
            if matches!(p.drum, Some(Drum::Kick | Drum::Thud | Drum::Stomp | Drum::Smack | Drum::Bang | Drum::Knock | Drum::Crunch)) {
                kicks.extend(events.iter().filter(|e| e.vel > 0.5).map(|e| e.frame));
            }
            if matches!(p.drum, Some(Drum::Snare | Drum::Snap | Drum::Smack | Drum::Fat | Drum::Skin | Drum::Clap)) {
                cracks.extend(events.iter().filter(|e| e.vel > 0.6).map(|e| e.frame));
            }
            let side = (p.pan.clamp(-1.0, 1.0) + 1.0) * 0.125;
            let loud = gain(p.gain + p.vol) * 1.414;
            let on = |key: &str| p.get(key).unwrap_or(0.0) > 0.0 || part.lfos.iter().any(|l| l.key == key) || part.rides.iter().any(|r| r.key == key) || score.moves.iter().any(|m| m.part == Some(index) && m.key == key);
            let phaser = on("pha").then(Phaser::new);
            let flanger = on("fla").then(Flanger::new);
            let crusher = on("crush").then(Crusher::new);
            let amp = on("amp").then(|| Box::new(Amp::new()));
            let cell = step * TICKS as f64;
            let delay = on("del").then(|| Delay::new((p.delt.clamp(0.25, 16.0) as f64 * cell) as f32 / RATE));
            let (chorus, squash) = (on("cho").then(Chorus::new), on("ott").then(Squash::new));
            if on("del") {
                tail = tail.max(4.0);
            }
            tracks.push(Track {
                events,
                next: 0,
                voices: Vec::with_capacity(32),
                sample: match p.drum {
                    Some(kind) => {
                        let mut sample = drums::make(kind, (step * BAR as f64) as f32 / RATE, &drums::PLAIN);
                        if p.cut < 17500.0 {
                            let (mut low, cut) = (Svf::default(), Coef::new(p.cut, 0.0));
                            for x in sample.iter_mut() {
                                *x = low.run(&cut, *x).0;
                            }
                        }
                        sample
                    }
                    None => Vec::new(),
                },
                hits: Vec::with_capacity(16),
                fingers: Vec::new(),
                rings: phaser.is_some() || flanger.is_some() || delay.is_some(),
                table: if p.osc == Osc::Table { voice::table() } else { Vec::new() },
                gator: part.gator.clone().map(|g| (Gator::new(), g)),
                phaser,
                flanger,
                crusher,
                amp,
                delay,
                ring: 0.0,
                chop: 1.0,
                lfos: part.lfos.clone(),
                rides: part.rides.clone(),
                rest: p.clone(),
                door: [Svf::default(); 4],
                doors: pair(if p.lp > 0.0 { p.lp } else { 20000.0 }, p.lpq),
                cell,
                chorus,
                squash,
                tint: Tone::part(p.mud, p.pres, p.shine),
                give: (p.give > 0.0).then(Give::new),
                high: [Svf::default(); 2],
                thin: Coef::new(p.hp.max(12.0), 0.0),
                sway: 0.0,
                // 꺼 둔 파트는 첫 타도 새지 않게 처음부터 0이다.
                left: if score.mute.contains(&index) { 0.0 } else { loud * cos1(side) },
                right: if score.mute.contains(&index) { 0.0 } else { loud * sin1(side) },
                on: true,
                meter: None,
                most: 0,
                shelf: Vec::new(),
                takes: Vec::new(),
                ready: Vec::new(),
                grips: if score.mute.contains(&index) { vec![("vol".to_string(), -60.0)] } else { Vec::new() },
                moves: score.moves.iter().filter(|m| m.part == Some(index)).cloned().collect(),
                led: Vec::new(),
                live: false,
                loud: 0.0,
                rng: Rng((index as u32 + 1).wrapping_mul(48_271) | 1),
                bar: (step * BAR as f64) as f32 / RATE,
                patch: p,
            });
        }
        kicks.sort();
        cracks.sort();
        let cell = step * TICKS as f64;
        let sent = |key: &str| score.parts.iter().any(|p| p.patch.get(key).unwrap_or(0.0) > 0.0 || p.lfos.iter().any(|l| l.key == key) || p.rides.iter().any(|r| r.key == key)) || score.moves.iter().any(|m| m.part.is_some() && m.key == key);
        let mut master = Master::new();
        if let Some(left) = score.clip {
            master.top = CEILING * gain(left as f32);
        }
        Player {
            tracks,
            kicks,
            kick: 0,
            cracks,
            next_crack: 0,
            crack: score.crack as f32,
            punch: (score.punch > 0.0 && score.drums > 0.0).then(|| (Punch::new(), score.punch as f32)),
            small: (score.room > 0.0).then(|| (Small::new(), score.room as f32)),
            life: score.life as f32,
            parts_only: false,
            idle: false,
            frame: 0,
            end: (score.bars as f64 * BAR as f64 * step) as i64,
            dip: match score.dip {
                Some(cells) => ((cell * cells) as i64).min(if cells == 3.6 { 14000 } else { 30000 }),
                None => (step * 3.6) as i64,
            },
            reverb: Reverb::new(score.space as f32),
            plate: sent("plt").then(|| Plate::new(score.plate as f32)),
            gated: sent("gat").then(|| Gated::new((cell * 2.0) as f32 / RATE)),
            shimmer: sent("shim").then(|| Shimmer::new(score.plate as f32)),
            rumble: sent("rum").then(|| Rumble::new((cell * 4.0) as f32 / RATE)),
            echo: Echo::new(score.echo.map_or(step * 3.0, |cells| cell * cells) as f32 / RATE),
            master,
            tape: Tape::new(score.tape as f32),
            vinyl: Vinyl::new(score.vinyl as f32),
            volume: 1.0,
            seed: 1,
            pump: score.pump as f32,
            drums: score.drums as f32,
            smash: Smash::new(),
            tone: Tone::master(&score.tone),
            raw: None,
            bands: (score.multi > 0.0).then(|| Bands::new(score.multi as f32)),
            width: (score.mono > 0.0 || score.wide > 0.0).then(|| Width::new(score.mono as f32, score.wide as f32)),
            ear: Ear::new(),
            tail,
            bus: [0.0; 2 * BLOCK],
            hand: (!score.rides.is_empty() || score.moves.iter().any(|m| m.part.is_none())).then(Hand::new),
            rides: score.rides.clone(),
            grips: [None; MIX.len()],
            moves: score.moves.iter().filter(|m| m.part.is_none()).cloned().collect(),
            hands: std::array::from_fn(|k| MIX[k].1),
            step,
            watch: None,
            scope: Vec::new(),
            at: 0,
        }
    }

    /// 이름 순서대로 켤 파트를 고른다.
    pub fn solo(&mut self, on: &[bool]) {
        for (t, on) in self.tracks.iter_mut().zip(on) {
            t.on = *on;
        }
    }

    /// 사람이 만질 판으로 바꾼다. 나중에 켤 수 있는 장치를 모두 세우고, 타악 소리를 미리 만든다.
    pub fn open(&mut self, score: &Score) {
        let cell = (self.step * TICKS as f64) as f32;
        self.hand.get_or_insert_with(Hand::new);
        self.plate.get_or_insert_with(|| Plate::new(score.plate as f32));
        for t in self.tracks.iter_mut() {
            t.chorus.get_or_insert_with(Chorus::new);
            t.delay.get_or_insert_with(|| Delay::new((t.patch.delt.clamp(0.25, 16.0) * cell) / RATE));
            t.crusher.get_or_insert_with(Crusher::new);
            t.amp.get_or_insert_with(|| Box::new(Amp::new()));
            t.phaser.get_or_insert_with(Phaser::new);
            t.flanger.get_or_insert_with(Flanger::new);
            t.rings = true;
            if t.patch.drum.is_some() {
                t.ready = (0..t.events.len()).map(|k| t.pick(t.events[k].vel)).collect();
            }
            t.live = true;
        }
    }

    /// 손잡이를 쥔다. `None`이면 놓아서 악보의 손에 돌려준다.
    pub fn grip(&mut self, part: usize, key: &str, v: Option<f32>) {
        let Some(t) = self.tracks.get_mut(part) else { return };
        t.grips.retain(|g| g.0 != key);
        match v {
            Some(v) if t.rest.get(key).is_some() => t.grips.push((key.to_string(), v)),
            _ => {
                let back = t.rest.get(key).unwrap_or(0.0);
                t.put(key, back);
            }
        }
    }

    /// 적힌 움직임이 바뀌었다.
    pub fn moves(&mut self, all: &[Move]) {
        for (k, t) in self.tracks.iter_mut().enumerate() {
            t.moves = all.iter().filter(|m| m.part == Some(k)).cloned().collect();
        }
        self.moves = all.iter().filter(|m| m.part.is_none()).cloned().collect();
    }

    /// `mix.` 손잡이를 쥐거나 놓는다.
    pub fn grip_mix(&mut self, key: &str, v: Option<f32>) {
        if let Some(k) = MIX.iter().position(|m| m.0 == key) {
            self.grips[k] = v;
        }
    }

    /// 이 자리에서 `mix.` 손잡이들이 있어야 할 값.
    fn hold(&self, now: i64) -> [f32; MIX.len()] {
        let tick = now as f64 / self.step;
        // 마지막 구간의 손은 여운이 끝날 때까지 놓지 않는다.
        let last = self.end as f64 / self.step - 0.5;
        std::array::from_fn(|k| {
            let (key, rest) = MIX[k];
            let ride = || self.rides.iter().find(|r| r.key == key && r.holds(tick.min(last))).map_or(rest, |r| r.at(tick.min(last)));
            let led = || self.moves.iter().find(|m| m.key == key).and_then(|m| m.at(tick));
            self.grips[k].or_else(led).unwrap_or_else(ride)
        })
    }

    /// 소리 없이 서 있을 때도 손잡이는 손을 따라간다.
    pub fn still(&mut self) {
        for t in self.tracks.iter_mut() {
            t.moved(self.frame);
            t.held();
        }
        self.hands = self.hold(self.frame);
    }

    /// 지금 들리는 값.
    pub fn value(&self, part: usize, key: &str) -> f32 {
        self.tracks[part].patch.get(key).unwrap_or(0.0)
    }

    pub fn loud(&self, part: usize) -> f32 {
        self.tracks[part].loud
    }

    /// 이 파트의 소리를 오실로스코프에 담는다.
    pub fn watch(&mut self, part: Option<usize>) {
        self.watch = part;
        self.scope = vec![0.0; if part.is_some() { SCOPE } else { 0 }];
        self.at = 0;
    }

    /// 담긴 소리를 오래된 것부터.
    pub fn scope(&self, out: &mut Vec<f32>) {
        out.clear();
        out.extend_from_slice(&self.scope[self.at..]);
        out.extend_from_slice(&self.scope[..self.at]);
    }

    pub fn frame(&self) -> i64 {
        self.frame
    }

    /// 이 표본으로 건너뛴다. 울리던 잔향은 그대로 남는다.
    pub fn seek(&mut self, frame: i64) {
        self.frame = frame.max(0);
        self.kick = 0;
        self.next_crack = 0;
        for t in self.tracks.iter_mut() {
            t.next = t.events.partition_point(|e| e.frame < frame);
            for v in t.voices.iter_mut() {
                v.release();
            }
        }
    }

    /// 사람이 음을 누른다. 떼기(`lift`) 전까지 울린다. 타악은 한 번 친다.
    pub fn press(&mut self, part: usize, pitch: i32, vel: f32) {
        self.lift(part, pitch);
        let Some(t) = self.tracks.get_mut(part) else { return };
        if t.patch.drum.is_some() {
            let own = t.pick(vel);
            t.hits.push(Hit { at: 0, vel, own });
            return;
        }
        self.seed = self.seed.wrapping_add(1);
        let v = Voice::new(&t.patch, pitch, vel, i64::MAX / 2, 0.0, self.seed).alive(self.life, self.seed);
        let v = if t.patch.osc == Osc::Singer { v.singing(None, t.patch.act > 0.5, self.seed) } else { v };
        t.fingers.push((pitch, v));
        if t.fingers.len() > 12 {
            t.fingers.remove(0);
        }
    }

    pub fn lift(&mut self, part: usize, pitch: i32) {
        if let Some(t) = self.tracks.get_mut(part) {
            t.fingers.iter_mut().filter(|f| f.0 == pitch).for_each(|f| f.1.release());
        }
    }

    /// 누른 음이 아직 울리는가.
    pub fn touched(&self) -> bool {
        self.tracks.iter().any(|t| !t.fingers.is_empty() || !t.hits.is_empty())
    }

    /// 곡을 세워 두고 누른 음만 울리게 하거나, 다시 곡으로 돌아간다.
    pub fn rest(&mut self, idle: bool, frame: i64) {
        self.idle = idle;
        self.seek(frame);
    }

    /// 울리던 음을 지운다.
    pub fn hush(&mut self) {
        for t in self.tracks.iter_mut() {
            t.voices.clear();
            t.hits.clear();
        }
    }

    /// 쉬는 동안 손잡이가 곡을 따라 흘러가지 않게 한 마디 안을 돈다.
    pub fn wind(&mut self, frame: i64) {
        self.frame = frame;
    }

    /// 파트의 음이 바뀌었다. 연주를 멈추지 않고 새 음으로 잇는다.
    pub fn rewrite(&mut self, score: &Score, part: usize) {
        let new = events(score, part, self.step);
        let t = &mut self.tracks[part];
        t.next = new.partition_point(|e| e.frame < self.frame);
        t.events = new;
        t.ready.clear();
    }

    /// 파트의 음량만 잴 때: 공간과 마스터는 건너뛰고, 나오는 소리는 버린다.
    pub fn parts_only(&mut self) {
        self.parts_only = true;
    }

    /// 파트마다 음량을 재게 한다(점검용).
    pub fn meter(&mut self) {
        for t in self.tracks.iter_mut() {
            t.meter = Some(Meter::new());
        }
    }

    pub fn meter_of(&self, part: usize) -> Option<&Meter> {
        self.tracks[part].meter.as_ref()
    }

    /// 한꺼번에 울린 가장 많은 목소리 수.
    pub fn most_voices(&self, part: usize) -> usize {
        self.tracks[part].most
    }

    /// 리미터가 가장 깊이 누른 배율.
    pub fn deepest(&self) -> f32 {
        self.master.deepest
    }

    /// 여운까지 끝났는가.
    pub fn finished(&self) -> bool {
        self.frame > self.end + (self.tail * RATE) as i64
    }

    /// 다음 `BLOCK` 프레임(좌우 번갈아 `2 * BLOCK`개).
    pub fn render(&mut self, out: &mut [f32]) {
        self.mix(out);
        for f in out.chunks_exact_mut(2) {
            let (l, r) = self.master.limit(f[0] * self.volume, f[1] * self.volume);
            f[0] = l;
            f[1] = r;
        }
    }

    /// 킥이 친 뒤 줄어드는 정도(1 = 가장 많이).
    fn pressed(&mut self, frame: i64) -> f32 {
        if self.idle {
            return 0.0;
        }
        while self.kick + 1 < self.kicks.len() && self.kicks[self.kick + 1] <= frame {
            self.kick += 1;
        }
        let since = match self.kicks.get(self.kick) {
            Some(k) if *k <= frame => frame - k,
            _ => return 0.0,
        };
        if since >= self.dip {
            return 0.0;
        }
        let x = 1.0 - since as f32 / self.dip as f32;
        let attack = (since as f32 / 160.0).min(1.0);
        x * (0.4 + 0.6 * x) * attack
    }

    /// 스네어가 친 뒤 0.09초 동안 다른 파트에 곱하는 배율.
    fn parted(&mut self, frame: i64) -> f32 {
        while self.next_crack + 1 < self.cracks.len() && self.cracks[self.next_crack + 1] <= frame {
            self.next_crack += 1;
        }
        match self.cracks.get(self.next_crack) {
            Some(k) if *k <= frame && frame - k < 4320 => {
                let since = (frame - k) as f32;
                1.0 - 0.7 * self.crack * (1.0 - since / 4320.0) * (since / 96.0).min(1.0)
            }
            _ => 1.0,
        }
    }

    /// 마스터의 마지막 단: EQ, 멀티밴드, 너비, 손, 바늘 소리, 접착.
    #[inline]
    fn last(&mut self, mut l: f32, mut r: f32, frame: i64) -> (f32, f32) {
        if let Some(t) = self.tone.as_mut() {
            (l, r) = t.run(l, r);
        }
        if let Some(b) = self.bands.as_mut() {
            (l, r) = b.run(l, r);
        }
        if let Some(w) = self.width.as_mut() {
            (l, r) = w.run(l, r);
        }
        if let Some(h) = self.hand.as_mut() {
            (l, r) = h.run(l, r);
        }
        // 잡음은 테이프 뒤에 얹고, 곡이 끝나면 2초에 걸쳐 거둔다.
        let after = (frame - self.end).max(0) as f32 / (2.0 * RATE);
        let (n, m) = self.vinyl.run();
        let fade = (1.0 - after).max(0.0);
        self.master.glue(l + n * fade, r + m * fade)
    }

    /// 네 마디씩 나눈 덩이들의 (시작 마디, 파트마다 음 수).
    fn chunks(score: &Score) -> Vec<(usize, Vec<usize>)> {
        let mut out = Vec::new();
        for s in &score.sections {
            let mut at = s.start;
            while at < s.start + s.bars {
                let here = (at as u32 * BAR)..(at as u32 * BAR + 4 * BAR);
                out.push((at, score.parts.iter().map(|p| p.notes.iter().filter(|n| here.contains(&n.start)).count()).collect()));
                at += 4;
            }
        }
        out
    }

    /// `bar`마디부터 `bars`마디를 연주한다.
    fn hear(&mut self, bar: usize, bars: usize) {
        let long = BAR as f64 * self.step;
        let mut out = [0.0; 2 * BLOCK];
        self.seek((bar as f64 * long) as i64);
        for _ in 0..(bars as f64 * long) as usize / BLOCK {
            self.mix(&mut out);
        }
    }

    /// 고른 파트들의, 마스터 앞에서 잰 음량(LUFS). 곡 전체 대신 파트마다 많이 나오는 네 마디 덩이를 셋까지만, 그 파트만 연주한다.
    pub fn balance(score: &Score, which: &[bool]) -> Vec<f64> {
        let chunks = Player::chunks(score);
        let mut jobs: Vec<Vec<bool>> = vec![vec![false; score.parts.len()]; chunks.len()];
        for p in (0..score.parts.len()).filter(|p| which[*p]) {
            let most = chunks.iter().map(|c| c.1[p]).max().unwrap_or(0);
            // 가장 많이 나올 때의 6할은 되어야 그 파트를 들은 것으로 친다. 뒤쪽 것부터 셋.
            let full = (0..chunks.len()).rev().filter(|c| most > 0 && 5 * chunks[*c].1[p] >= 3 * most);
            full.take(MANY).for_each(|c| jobs[c][p] = true);
        }
        // 비켜 주는 파트를 잴 때는 앞에 서는 파트도 울려야 한다.
        let front = (0..which.len()).any(|p| which[p] && score.parts[p].patch.give > 0.0);
        let mut p = Player::new(score);
        p.parts_only();
        let mut meters: Vec<Meter> = which.iter().map(|_| Meter::new()).collect();
        for (c, on) in jobs.iter().enumerate().filter(|(_, on)| on.contains(&true)) {
            let play: Vec<bool> = on.iter().enumerate().map(|(i, o)| *o || front && score.parts[i].patch.front > 0.0).collect();
            p.solo(&play);
            for (i, t) in p.tracks.iter_mut().enumerate() {
                t.voices.clear();
                t.hits.clear();
                t.meter = on[i].then(|| std::mem::take(&mut meters[i]));
            }
            p.hear(chunks[c].0, 4);
            for (i, t) in p.tracks.iter_mut().enumerate() {
                if let Some(m) = t.meter.take() {
                    meters[i] = m;
                }
            }
        }
        meters.iter().map(|m| m.integrated()).collect()
    }

    /// 꽉 찬 쪽 절반의 덩이에서 한 마디씩, 마스터 마지막 단에 들어가기 전 소리.
    pub fn raw(score: &Score) -> Vec<[f32; 2]> {
        let mut chunks = Player::chunks(score);
        chunks.sort_by_key(|c| (std::cmp::Reverse(c.1.iter().filter(|n| **n > 0).count()), c.0));
        chunks.truncate(chunks.len().div_ceil(2));
        let mut p = Player::new(score);
        p.raw = Some(Vec::new());
        for (k, c) in chunks.iter().enumerate() {
            p.hear(c.0 + k % 4, 1);
        }
        p.raw.take().unwrap_or_default()
    }

    /// 그 소리를 이 악보의 마지막 단에 통과시킨다.
    pub fn finish(score: &Score, raw: &[[f32; 2]], mut each: impl FnMut(&[f32])) {
        let mut p = Player::new(score);
        for f in raw {
            let (l, r) = p.last(f[0], f[1], 0);
            let (l, r) = p.master.limit(l, r);
            each(&[l, r]);
        }
    }

    fn mix(&mut self, out: &mut [f32]) {
        let mut rev = [0.0f32; 2 * BLOCK];
        let mut dly = [0.0f32; 2 * BLOCK];
        let mut kit = [0.0f32; 2 * BLOCK];
        let mut plt = [0.0f32; 2 * BLOCK];
        let mut gat = [0.0f32; 2 * BLOCK];
        let mut shi = [0.0f32; 2 * BLOCK];
        let mut rum = [0.0f32; 2 * BLOCK];
        let mut press = [0.0f32; BLOCK];
        for (i, p) in press.iter_mut().enumerate() {
            *p = self.pressed(self.frame + i as i64);
        }
        let mut part = [1.0f32; BLOCK];
        if self.crack > 0.0 && !self.idle {
            for (i, p) in part.iter_mut().enumerate() {
                *p = self.parted(self.frame + i as i64);
            }
        }
        let mut amb = [0.0f32; 2 * BLOCK];
        out.fill(0.0);
        let now = self.frame;
        let mut star = [0.0f32; BLOCK];
        let front = self.ear.level;
        for (index, t) in self.tracks.iter_mut().enumerate() {
            self.bus.fill(0.0);
            t.moved(now);
            t.held();
            if self.parts_only && !t.on {
                continue;
            }
            let busy = t.play(now, &mut self.bus, &mut self.seed, self.life, self.idle);
            if !t.on {
                continue;
            }
            if busy || t.chorus.is_some() || t.rings {
                if let Some(g) = t.give.as_mut() {
                    g.aim(front, t.patch.give.min(1.0));
                }
                t.shape(&mut self.bus, &press, now);
                if self.crack > 0.0 && t.patch.drum.is_none() {
                    for (f, g) in self.bus.chunks_exact_mut(2).zip(part) {
                        f[0] *= g;
                        f[1] *= g;
                    }
                }
                if t.patch.front > 0.0 {
                    for (s, f) in star.iter_mut().zip(self.bus.chunks_exact(2)) {
                        *s += (f[0] + f[1]) * 0.5;
                    }
                }
                let p = &t.patch;
                let dry: &mut [f32] = if self.drums > 0.0 && p.drum.is_some() { &mut kit } else { &mut *out };
                for (d, x) in dry.iter_mut().zip(&self.bus) {
                    *d += x;
                }
                // 보내지 않는 공간은 건너뛴다. 0을 더하는 것과 같다.
                for (space, amount) in [(&mut rev, p.rev), (&mut dly, p.dly), (&mut plt, p.plt), (&mut gat, p.gat), (&mut shi, p.shim), (&mut rum, p.rum), (&mut amb, p.amb)] {
                    if amount != 0.0 {
                        for (s, x) in space.iter_mut().zip(&self.bus) {
                            *s += x * amount;
                        }
                    }
                }
            }
            if t.live {
                let peak = if busy || t.rings || t.chorus.is_some() { self.bus.iter().fold(0.0f32, |a, x| a.max(x.abs())) } else { 0.0 };
                t.loud = peak.max(t.loud * 0.97);
            }
            if self.watch == Some(index) {
                for f in self.bus.chunks_exact(2) {
                    self.scope[self.at] = (f[0] + f[1]) * 0.5;
                    self.at = (self.at + 1) % SCOPE;
                }
            }
            if let Some(m) = t.meter.as_mut() {
                m.feed(&self.bus);
            }
        }
        for s in star {
            self.ear.hear(s);
        }
        if self.parts_only {
            self.frame += BLOCK as i64;
            return;
        }
        if self.drums > 0.0 {
            for i in 0..BLOCK {
                if let Some((p, amount)) = self.punch.as_mut() {
                    (kit[2 * i], kit[2 * i + 1]) = p.run(kit[2 * i], kit[2 * i + 1], *amount);
                }
                let (l, r) = self.smash.run(kit[2 * i], kit[2 * i + 1], self.drums);
                out[2 * i] += l;
                out[2 * i + 1] += r;
            }
        }
        if self.hand.is_some() {
            self.hands = self.hold(now);
        }
        if let Some(h) = self.hand.as_mut() {
            let v = self.hands;
            h.turn(v[0], v[2], v[1], v[3], v[4], v[5], self.step * TICKS as f64);
        }
        for i in 0..BLOCK {
            let (a, b) = self.echo.run(dly[2 * i], dly[2 * i + 1]);
            let (c, d) = self.reverb.run(rev[2 * i] + a * 0.25, rev[2 * i + 1] + b * 0.25);
            let (mut c, mut d) = (c, d);
            if let Some(p) = self.plate.as_mut() {
                let (x, y) = p.run(plt[2 * i], plt[2 * i + 1]);
                (c, d) = (c + x, d + y);
            }
            if let Some(s) = self.shimmer.as_mut() {
                let (x, y) = s.run(shi[2 * i], shi[2 * i + 1]);
                (c, d) = (c + x, d + y);
            }
            if let Some(g) = self.gated.as_mut() {
                let (x, y) = g.run(gat[2 * i], gat[2 * i + 1]);
                out[2 * i] += x;
                out[2 * i + 1] += y;
            }
            if let Some(r) = self.rumble.as_mut() {
                let x = r.run((rum[2 * i] + rum[2 * i + 1]) * 0.5, press[i].min(0.9) * 1.1);
                out[2 * i] += x;
                out[2 * i + 1] += x;
            }
            if let Some((s, amount)) = self.small.as_mut() {
                let (x, y) = s.run(amb[2 * i], amb[2 * i + 1]);
                out[2 * i] += x * *amount;
                out[2 * i + 1] += y * *amount;
            }
            // 여운이 빈틈을 메우면 눌림이 안 들린다. 되돌아오는 소리도 킥에 같이 눌린다.
            let g = 1.0 - self.pump * press[i];
            let (l, r) = self.tape.run(out[2 * i] + a * g + c * g, out[2 * i + 1] + b * g + d * g);
            if let Some(keep) = self.raw.as_mut() {
                keep.push([l, r]);
            }
            (out[2 * i], out[2 * i + 1]) = self.last(l, r, self.frame + i as i64);
        }
        self.frame += BLOCK as i64;
    }

    /// `level`의 어림. 가장 센 두 구간만 연주한다. 브라우저에서 기다리지 않으려고 쓴다.
    pub fn guess(score: &Score) -> f32 {
        let mut p = Player::new(score);
        let bar = BAR as f64 * p.step;
        let mut loud: Vec<(usize, usize)> = Vec::new();
        for s in &score.sections {
            let (from, to) = ((s.start as u32) * BAR, ((s.start + s.bars) as u32) * BAR);
            let n = score.parts.iter().filter(|p| p.notes.iter().any(|n| (from..to).contains(&n.start))).count();
            loud.push((n, s.start));
        }
        loud.sort_by(|a, b| b.cmp(a));
        let mut out = [0.0; 2 * BLOCK];
        let mut up = 0.0f64;
        // 악기 소리는 배율과 상관없으니 한 번만 만들고, 마지막 단만 되풀이한다.
        let mut dry: Vec<f32> = Vec::new();
        for (_, start) in loud.iter().take(2) {
            p.seek((*start as f64 * bar) as i64);
            for _ in 0..(4.0 * bar) as usize / BLOCK {
                p.mix(&mut out);
                dry.extend_from_slice(&out);
            }
        }
        let each = (4.0 * bar) as usize / BLOCK;
        for turn in 0..if score.clip.is_some() { 4 } else { 2 } {
            let mut m = Meter::new();
            for (k, block) in dry.chunks_exact(2 * BLOCK).enumerate() {
                out.copy_from_slice(block);
                if turn > 0 {
                    for f in out.chunks_exact_mut(2) {
                        (f[0], f[1]) = p.master.limit(f[0] * p.volume, f[1] * p.volume);
                    }
                }
                // 앞 소리가 가라앉고 새 소리가 차오를 때까지는 재지 않는다.
                if k % each > 60 {
                    m.feed(&out);
                }
            }
            let now = m.integrated();
            if now < -90.0 {
                break;
            }
            up += (score.loudness - now).clamp(-60.0, if turn == 0 { 60.0 } else { 6.0 });
            p.volume = gain(up as f32);
        }
        // 센 데만 들었으므로 곡 전체를 잰 것보다 늘 1.2 dB쯤 작게 나온다.
        p.volume * gain(1.2)
    }

    /// 악보의 `loudness`에 맞는 배율을 찾는다. 곡 전체를 한 번 연주한다.
    pub fn level(score: &Score, on: Option<&[bool]>) -> f32 {
        let mut p = Player::new(score);
        if let Some(on) = on {
            p.solo(on);
        }
        let mut m = Meter::new();
        let mut out = [0.0; 2 * BLOCK];
        // 악기 소리는 배율과 상관없이 늘 같다. 한 번 만들어 두고 마지막 단만 다시 돈다.
        let mut dry: Vec<f32> = Vec::new();
        while p.frame < p.end {
            p.mix(&mut out);
            m.feed(&out);
            if score.clip.is_some() {
                dry.extend_from_slice(&out);
            }
        }
        let now = m.integrated();
        if now < -90.0 {
            return 1.0;
        }
        let mut up = score.loudness - now;
        // 깎고 누르면 그만큼 작아진다. 끝까지 지난 소리를 재서 모자란 만큼 더 올린다.
        for _ in 0..if score.clip.is_some() { 4 } else { 0 } {
            let mut master = Player::new(score).master;
            let volume = gain(up as f32);
            let mut m = Meter::new();
            for block in dry.chunks_exact(2 * BLOCK) {
                out.copy_from_slice(block);
                for f in out.chunks_exact_mut(2) {
                    (f[0], f[1]) = master.limit(f[0] * volume, f[1] * volume);
                }
                m.feed(&out);
            }
            up += (score.loudness - m.integrated()).clamp(-6.0, 6.0);
        }
        gain(up as f32)
    }
}

/// 파트 하나의 음들을 칠 때와 길이로 바꾼다.
fn events(score: &Score, index: usize, step: f64) -> Vec<Event> {
    let (part, p) = (&score.parts[index], &score.parts[index].patch);
    // 사람 손처럼 세기와 때를 아주 조금 흔든다. 씨앗이 파트 번호라 늘 같다.
    let mut rng = Rng(0x9E37_79B9 ^ (index as u32 + 1).wrapping_mul(7919));
    let mut events: Vec<Event> = Vec::new();
    for n in &part.notes {
        let loose = if n.slur { 0.0 } else { rng.unit() * p.loose };
        // 곧은 타악은 딱 맞춘다. 늦춤이나 스윙이 있는 곡에서만 흩어진다.
        let loose = if p.drum.is_some() && score.swing <= 50.0 { 0.0 } else { loose };
        let from = score.swung(n.start) as f64 * step;
        let dur = score.swung(n.start + n.dur) as f64 * step - from;
        let start = from + ((loose + p.late.max(0.0)) * 0.001 * RATE) as f64;
        events.push(Event {
            frame: start as i64,
            hold: (dur * if p.drum.is_some() { 1.0 } else { p.gate as f64 }) as i64,
            pitch: n.pitch,
            vel: (n.vel * (1.0 + 0.05 * rng.bipolar())).min(1.0),
            wob: if n.wob > 0.0 { n.wob * RATE / dur.max(1.0) as f32 } else { 0.0 },
            slur: n.slur,
            syl: n.syl,
        });
    }
    events.sort_by_key(|e| e.frame);
    if p.osc == Osc::Singer {
        sung(&mut events);
    }
    if p.osc == Osc::Bow {
        bowed(&mut events, index as u32 + 1);
    }
    if p.osc == Osc::Vocal {
        breathed(&mut events, index as u32 + 1);
    }
    // 다음 음이 이어지면(slur) 그때까지 손을 떼지 않는다.
    for i in 1..events.len() {
        if events[i].slur {
            let next = events[i].frame;
            let e = &mut events[i - 1];
            e.hold = e.hold.max(next - e.frame + BLOCK as i64);
        }
    }
    events
}

/// 사람이 켜듯 가락을 읽는다: 올라가는 데서 힘을 싣고, 먼 데로 뛰거나 숨을 쉰 뒤에는 조금 늦게 들어온다.
fn bowed(events: &mut [Event], seed: u32) {
    let mut rng = Rng(seed.wrapping_mul(2_891_336_453) | 1);
    rng.next_u32();
    let (mut mean, mut lean) = (events.first().map_or(0.0, |e| e.pitch as f32), 0.0f32);
    for i in 0..events.len() {
        let here = events[i].pitch as f32;
        mean += (here - mean) * 0.2;
        lean += (rng.bipolar() - lean) * 0.4;
        let rest = i == 0 || events[i].frame - (events[i - 1].frame + events[i - 1].hold) > RATE as i64 / 8;
        let leap = if i > 0 { (events[i].pitch - events[i - 1].pitch).abs() } else { 0 };
        events[i].vel = (events[i].vel * (1.0 + 0.022 * (here - mean).clamp(-7.0, 7.0) + 0.05 * lean)).clamp(0.05, 1.0);
        // 짧은 음들은 박을 지킨다.
        let free = (events[i].hold as f32 / RATE * 2.0).min(1.0);
        let late = free * (0.012 * lean + if rest { 0.012 } else { 0.0 } + if leap > 4 { 0.006 } else { 0.0 });
        // 활은 소리가 서는 시간만큼 먼저 움직여야 박에 맞게 들린다. 한 활에 잇는 음은 손가락만 옮기니 그대로다.
        let early = if events[i].slur { 0.0 } else { free * if rest { bow::EARLY[1] } else { bow::EARLY[0] } };
        let shift = (((late - early) * RATE) as i64).max(-events[i].frame);
        events[i].frame += shift;
        events[i].hold += ((early * RATE) as i64).min(-shift).max(0);
    }
    events.sort_by_key(|e| e.frame);
    // 바로 다음 음이 오면 활을 뒤집을 때까지 놓지 않는다. 짧게 끊은 음(gate)은 그대로 둔다.
    for i in 0..events.len() {
        let end = events[i].frame + events[i].hold;
        if let Some(next) = events[i + 1..].iter().map(|e| e.frame).find(|f| *f > events[i].frame + RATE as i64 / 50) {
            if next - end > 0 && next - end < (RATE as i64 / 14).max(events[i].hold / 12) {
                events[i].hold = next - events[i].frame + BLOCK as i64;
            }
        }
    }
}

/// 성악가가 가락을 읽는다: 붙은 음들은 한 숨에 잇고, 올라가는 데서 힘을 싣고, 음이 박에 닿도록 조금 먼저 옮겨 간다.
fn breathed(events: &mut [Event], seed: u32) {
    let mut rng = Rng(seed.wrapping_mul(2_891_336_453) | 1);
    rng.next_u32();
    let (mut mean, mut lean) = (events.first().map_or(0.0, |e| e.pitch as f32), 0.0f32);
    for i in 1..events.len() {
        if events[i].frame - (events[i - 1].frame + events[i - 1].hold) < (0.09 * RATE) as i64 {
            events[i].slur = true;
        }
    }
    for i in 0..events.len() {
        // 쉰 뒤에는 숨을 들이쉬고 시작한다. 들이쉴 틈은 쉼표에서 얻고, 얼마나 쉬는지는 `wob`에 싣는다.
        let mut gap = if i == 0 { events[0].frame } else { events[i].frame - events[i - 1].frame - events[i - 1].hold };
        // 쉼표가 짧으면 앞 음을 조금 일찍 놓는다.
        if i > 0 && !events[i].slur && gap < RATE as i64 / 2 && events[i - 1].hold > RATE as i64 / 2 {
            let less = (RATE as i64 / 2 - gap).min(events[i - 1].hold / 5);
            events[i - 1].hold -= less;
            gap += less;
        }
        let e = &mut events[i];
        let here = e.pitch as f32;
        mean += (here - mean) * 0.2;
        lean += (rng.bipolar() - lean) * 0.4;
        e.vel = (e.vel * (1.0 + 0.02 * (here - mean).clamp(-7.0, 7.0) + 0.04 * lean)).clamp(0.05, 1.0);
        let free = (e.hold as f32 / RATE * 2.0).min(1.0);
        let early = free * (if e.slur { 0.05 } else { 0.06 } - 0.01 * lean);
        let shift = ((early * RATE) as i64).min(e.frame);
        let room = (gap - shift) as f32 / RATE - 0.06;
        let breath = if e.slur || room < 0.1 { 0.0 } else { room.min(0.34 + 0.05 * lean) };
        e.wob = breath;
        let shift = shift + (breath * RATE) as i64;
        e.frame -= shift;
        e.hold += shift;
    }
    events.sort_by_key(|e| e.frame);
}

/// 자음은 박보다 먼저 나오고 모음이 박에 열린다. 바짝 붙은 음들은 한 숨에 부른다.
fn sung(events: &mut [Event]) {
    // 가사가 없으면 라라라로 부르지 않게 돌려 쓴다.
    const HUM: [&str; 8] = ["ra", "na", "yu", "ra", "ri", "ta", "no", "e"];
    for (i, e) in events.iter_mut().enumerate() {
        if e.syl.is_none() && !e.slur {
            e.syl = syllable(HUM[i * 5 % 8]);
        }
        let early = e.syl.map_or(0.0, lead).min(0.12);
        let early = ((early * RATE) as i64).min(e.frame);
        e.frame -= early;
        e.hold += early;
    }
    for i in 1..events.len() {
        // 다음 음절이 앞 음이 끝나고 0.09초 안에 오면 숨을 쉬지 않는다.
        if events[i].frame - (events[i - 1].frame + events[i - 1].hold) < (0.09 * RATE) as i64 {
            events[i].slur = true;
        }
    }
}

impl Track {
    /// 흔드는 값을 이 블록의 값으로 맞춘다.
    fn moved(&mut self, now: i64) {
        let tick = now as f64 / self.cell * TICKS as f64;
        for k in 0..self.rides.len() {
            if !self.rides[k].holds(tick) {
                let key = self.rides[k].key.clone();
                self.put(&key, self.rest.get(&key).unwrap_or(0.0));
            }
        }
        // 적힌 손이 놓은 것은 악보로 돌려준다.
        for k in (0..self.led.len()).rev() {
            if !self.moves.iter().any(|m| m.key == self.led[k] && m.at(tick).is_some()) {
                let key = self.led.swap_remove(k);
                self.put(&key, self.rest.get(&key).unwrap_or(0.0));
            }
        }
        for k in 0..self.lfos.len() {
            let l = &self.lfos[k];
            let turns = now.max(0) as f64 / (l.every / TICKS as f64 * self.cell);
            let whole = turns as i64;
            let at = (turns - whole as f64) as f32;
            let x = match l.shape {
                // 낮은 값에서 시작해 올라갔다 내려온다.
                Shape::Sine => 0.5 - 0.5 * cos1(at),
                Shape::Tri => 1.0 - (2.0 * at - 1.0).abs(),
                Shape::Up => at,
                Shape::Down => 1.0 - at,
                Shape::Square => if at < 0.5 { 1.0 } else { 0.0 },
                Shape::Rand => {
                    let mut r = Rng((whole as u32).wrapping_mul(2_654_435_761) ^ (k as u32 + 1).wrapping_mul(7919) | 1);
                    r.next_u32();
                    r.unit()
                }
            };
            let v = if l.low > 0.0 && l.high > 0.0 && matches!(l.key.as_str(), "cut" | "hp" | "ring") {
                // 주파수는 귀가 듣는 대로 옥타브로 움직인다.
                l.low * exp2(x * log2((l.high / l.low) as f64) as f32)
            } else {
                l.low + (l.high - l.low) * x
            };
            let key = l.key.clone();
            self.put(&key, v);
        }
        for k in 0..self.rides.len() {
            if self.rides[k].holds(tick) {
                let (key, v) = (self.rides[k].key.clone(), self.rides[k].at(tick));
                self.put(&key, v);
            }
        }
        for k in 0..self.moves.len() {
            if let Some(v) = self.moves[k].at(tick) {
                let key = self.moves[k].key.clone();
                if !self.led.contains(&key) {
                    self.led.push(key.clone());
                }
                self.put(&key, v);
            }
        }
    }

    fn held(&mut self) {
        for k in 0..self.grips.len() {
            let (key, v) = self.grips[k].clone();
            self.put(&key, v);
        }
    }

    fn put(&mut self, key: &str, v: f32) {
        self.patch.turn(key, v);
        match key {
            "hp" => self.thin = Coef::new(v.max(12.0), 0.0),
            "lp" | "lpq" => self.doors = pair(if self.patch.lp > 0.0 { self.patch.lp } else { 20000.0 }, self.patch.lpq),
            _ => {}
        }
    }

    /// 한 바퀴가 `cells` 칸일 때 지금의 자리(0~1).
    fn turn(&self, frame: i64, cells: f32) -> f32 {
        let turns = frame.max(0) as f64 / (cells.max(0.25) as f64 * self.cell);
        (turns - turns as i64 as f64) as f32
    }

    /// 이 세기로 칠 벌을 고른다. 모자라면 하나 만든다.
    fn pick(&mut self, vel: f32) -> Option<usize> {
        let p = &self.patch;
        let kind = p.drum.filter(|_| p.live > 0.0 || p.tune != 0.0)?;
        // 음마다 세기가 조금씩 달라, 가까운 것끼리 묶지 않으면 칠 때마다 새로 만들게 된다.
        let vel = ((vel * 16.0 + 0.5) as i32).clamp(1, 16) as f32 / 16.0;
        // 만지는 중에 새로 만들면 소리가 끊긴다(심벌은 12 ms). 음량은 칠 때 곱하니 음색만 가까운 벌에서 빌린다.
        let ready = self.takes.iter().enumerate().filter(|t| self.live && !t.1.1.is_empty());
        let near = ready.min_by(|a, b| (a.1.0 - vel).abs().total_cmp(&(b.1.0 - vel).abs())).map(|t| t.0);
        let k = near.or_else(|| self.takes.iter().position(|t| t.0 == vel)).unwrap_or_else(|| {
            self.takes.push((vel, Vec::new(), 0));
            self.takes.len() - 1
        });
        let take = &mut self.takes[k];
        if near.is_none() && take.1.len() < if p.live > 0.0 { TAKES } else { 1 } {
            let mut x = drums::hit(kind, self.bar, vel, p.live, p.tune, &mut self.rng);
            if p.cut < 17500.0 {
                let (mut low, cut) = (Svf::default(), Coef::new(p.cut, 0.0));
                for x in x.iter_mut() {
                    *x = low.run(&cut, *x).0;
                }
            }
            take.2 = take.1.len();
            take.1.push(self.shelf.len());
            self.shelf.push(x);
        } else if take.1.len() > 1 {
            // 방금 쓴 벌은 건너뛴다.
            let n = take.1.len();
            take.2 = (take.2 + 1 + (self.rng.next_u32() >> 8) as usize % (n - 1)) % n;
        }
        Some(take.1[take.2])
    }

    /// 이 블록에 시작하는 음을 걸고 소리를 더한다. 소리가 있으면 참.
    fn play(&mut self, now: i64, bus: &mut [f32], seed: &mut u32, life: f32, idle: bool) -> bool {
        // 목소리는 블록의 첫 표본에 시작한다(2.7 ms). 타악은 표본까지 맞춘다.
        while !idle && self.next < self.events.len() && self.events[self.next].frame < now + BLOCK as i64 {
            let e = &self.events[self.next];
            self.next += 1;
            if self.patch.drum.is_some() {
                let (vel, k) = (e.vel, self.next - 1);
                let own = if let Some(Some(own)) = self.ready.get(k) { Some(*own) } else { self.pick(vel) };
                let e = &self.events[k];
                self.hits.push(Hit { at: now - e.frame, vel: e.vel, own });
                continue;
            }
            if e.slur && matches!(self.patch.osc, Osc::Singer | Osc::Bow | Osc::Vocal) {
                if let Some(v) = self.voices.iter_mut().rev().find(|v| v.held()) {
                    v.say(e.pitch, 12.0 * self.patch.oct, e.vel, e.hold, e.syl);
                    continue;
                }
            }
            if self.patch.osc == Osc::Bow {
                if let Some(v) = self.voices.iter_mut().find(|v| v.bowing()) {
                    v.stroke(e.pitch, 12.0 * self.patch.oct, e.vel, e.hold);
                    continue;
                }
            }
            // 건반은 미끄러지지 않는다. 이은 음도 새로 친다.
            if e.slur && self.patch.osc != Osc::Hammer {
                if let Some(v) = self.voices.iter_mut().rev().find(|v| v.held()) {
                    v.slide(e.pitch, e.hold, e.wob);
                    continue;
                }
            }
            *seed = seed.wrapping_add(1);
            let v = Voice::new(&self.patch, e.pitch, e.vel, e.hold, e.wob, *seed).alive(life, *seed);
            self.voices.push(if self.patch.osc == Osc::Singer { v.singing(e.syl, self.patch.act > 0.5, *seed) } else { v.vowel(e.syl) });
        }
        self.most = self.most.max(self.voices.len());
        let busy = !self.voices.is_empty() || !self.hits.is_empty() || !self.fingers.is_empty();
        for v in self.voices.iter_mut().chain(self.fingers.iter_mut().map(|f| &mut f.1)) {
            v.add(&self.patch, &self.table, bus);
        }
        self.fingers.retain(|f| !f.1.done);
        self.voices.retain(|v| !v.done);
        for h in self.hits.iter_mut() {
            let sample = h.own.map_or(&self.sample, |k| &self.shelf[k]);
            for frame in bus.chunks_exact_mut(2) {
                if h.at >= 0 && (h.at as usize) < sample.len() {
                    let x = sample[h.at as usize] * h.vel * h.vel;
                    frame[0] += x;
                    frame[1] += x;
                }
                h.at += 1;
            }
        }
        let len = self.sample.len() as i64;
        let shelf = &self.shelf;
        self.hits.retain(|h| h.at < h.own.map_or(len, |k| shelf[k].len() as i64));
        busy
    }

    /// 파트의 왜곡·코러스·필터·음량·눌림.
    fn shape(&mut self, bus: &mut [f32], press: &[f32; BLOCK], now: i64) {
        let (mut left, mut right) = (self.left, self.right);
        let (mut dl, mut dr) = (0.0, 0.0);
        if self.lfos.iter().any(|l| matches!(l.key.as_str(), "gain" | "pan" | "vol")) || !self.rides.is_empty() || !self.moves.is_empty() || !self.grips.is_empty() || self.live {
            // 블록 사이를 곧게 이어 지직거리지 않게 한다.
            let side = (self.patch.pan.clamp(-1.0, 1.0) + 1.0) * 0.125;
            let loud = if self.patch.vol <= -59.0 { 0.0 } else { gain(self.patch.gain + self.patch.vol) * 1.414 };
            (self.left, self.right) = (loud * cos1(side), loud * sin1(side));
            dl = (self.left - left) / BLOCK as f32;
            dr = (self.right - right) / BLOCK as f32;
        }
        let sweep = self.turn(now, self.patch.phat);
        let sweep_by = 1.0 / (self.patch.phat.max(0.25) * self.cell as f32);
        let glide = self.turn(now, self.patch.flat);
        let glide_by = 1.0 / (self.patch.flat.max(0.25) * self.cell as f32);
        let cut = self.turn(now, self.patch.chopt);
        let cut_by = 1.0 / (self.patch.chopt.max(0.25) * self.cell as f32);
        let p = &self.patch;
        let push = 1.0 + 4.0 * p.drive;
        let back = 1.0 / (1.0 + 2.2 * p.drive);
        for (i, f) in bus.chunks_exact_mut(2).enumerate() {
            let (mut l, mut r) = (f[0], f[1]);
            if let Some(a) = self.amp.as_mut().filter(|_| p.amp > 0.0) {
                l = a.run(0.5 * (l + r), p.amp.min(1.0));
                r = l;
            }
            if p.drive > 0.0 {
                l = soft(l * push) * back;
                r = soft(r * push) * back;
            }
            if p.ring > 0.0 {
                self.ring += p.ring / RATE;
                if self.ring >= 1.0 {
                    self.ring -= 1.0;
                }
                let x = sin1(self.ring) * 1.4;
                (l, r) = (l * x, r * x);
            }
            if let Some(c) = self.crusher.as_mut() {
                (l, r) = c.run(l, r, p.crush.clamp(0.0, 1.0));
            }
            if let Some(c) = self.phaser.as_mut() {
                (l, r) = c.run(l, r, sweep + sweep_by * i as f32, p.pha, p.phaf);
            }
            if let Some(c) = self.flanger.as_mut() {
                (l, r) = c.run(l, r, glide + glide_by * i as f32, p.fla, p.flaf);
            }
            if let Some(c) = self.chorus.as_mut() {
                (l, r) = c.run(l, r, p.cho);
            }
            if p.hp > 0.0 {
                l = self.high[0].run(&self.thin, l).2;
                r = self.high[1].run(&self.thin, r).2;
            }
            if p.lp > 0.0 {
                let ease = 1.0 - 0.45 * p.lpq.clamp(0.0, 1.0);
                l = self.door[0].run(&self.doors[0], l * ease).0;
                l = self.door[1].run(&self.doors[1], l).0;
                r = self.door[2].run(&self.doors[0], r * ease).0;
                r = self.door[3].run(&self.doors[1], r).0;
            }
            if let Some(s) = self.squash.as_mut() {
                (l, r) = s.run(l, r, p.ott);
            }
            if p.chop > 0.0 || self.chop < 1.0 {
                let at = cut + cut_by * i as f32;
                let want = if at - (at as i32) as f32 >= 0.5 { 1.0 - p.chop.min(1.0) } else { 1.0 };
                self.chop += (want - self.chop) * 0.02;
                (l, r) = (l * self.chop, r * self.chop);
            }
            if let Some((g, open)) = self.gator.as_mut() {
                let at = ((now + i as i64).max(0) as f64 / self.cell) as usize;
                (l, r) = g.run(l, r, [0, 1, 2].map(|b| open[b][at % open[b].len()]));
            }
            if let Some(d) = self.delay.as_mut() {
                (l, r) = d.run(l, r, p.del, p.delf);
            }
            let g = 1.0 - p.duck * press[i];
            let mut lean = 0.0;
            if p.trem > 0.0 {
                self.sway += 4.6 / RATE;
                if self.sway >= 1.0 {
                    self.sway -= 1.0;
                }
                lean = 0.5 * p.trem * sin1(self.sway);
            }
            let (mut l, mut r) = (l * g * left * (1.0 + lean), r * g * right * (1.0 - lean));
            if let Some(t) = self.tint.as_mut() {
                (l, r) = t.run(l, r);
            }
            if let Some(g) = self.give.as_mut() {
                (l, r) = g.run(l, r);
            }
            f[0] = l;
            f[1] = r;
            left += dl;
            right += dr;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(def: &str, extra: &str) -> Vec<f32> {
        let s = Score::parse(&format!("space 0.2\ninst a: {def}\n{extra}\n[x 2]\na: D4:8 A4:4 -:4 | F4:12 -:4\nplay x")).unwrap();
        let mut p = Player::new(&s);
        let mut out = Vec::new();
        let mut b = [0.0; 2 * BLOCK];
        while !p.finished() {
            p.render(&mut b);
            out.extend_from_slice(&b);
        }
        out
    }

    #[test]
    fn every_device_is_heard_and_stays_finite() {
        let dry = sound("supersaw", "");
        for one in ["ring=300", "crush=0.7", "pha=1 phaf=0.9", "fla=1 flaf=0.9", "chop=1", "del=0.8 delf=0.9"] {
            let wet = sound(&format!("supersaw {one}"), "");
            let far = dry.iter().zip(&wet).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(far > 0.02, "{one}: {far}");
            assert!(wet.iter().all(|x| x.is_finite() && x.abs() <= CEILING), "{one}");
        }
    }

    /// 가장 센 배음이 있는 주파수를 자기상관으로 찾는다.
    fn hz(def: &str) -> f32 {
        let out = sound(def, "loudness -20");
        let x: Vec<f32> = out.chunks_exact(2).map(|f| f[0] + f[1]).skip(4800).take(9600).collect();
        let at = |lag: usize| x[..7200].iter().zip(&x[lag..]).map(|(a, b)| a * b).sum::<f32>();
        let best = (100..250).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap();
        let (a, b, c) = (at(best - 1), at(best), at(best + 1));
        RATE / (best as f32 + 0.5 * (a - c) / (a - 2.0 * b + c))
    }

    #[test]
    fn new_oscillators_are_in_tune() {
        // D4 = 293.66 Hz
        for def in ["table pos=0", "table pos=0.43", "sync sync=3 idxs=1", "string damp=0", "string damp=1"] {
            let def = format!("tri {def} det=0 vib=0 rev=0 dly=0 d=4 s=1");
            let cents = 1200.0 * log2((hz(&def) / 293.665) as f64);
            assert!(cents.abs() < 6.0, "{def}: {cents:.1}센트");
        }
    }

    #[test]
    fn every_filter_is_different_and_stays_finite() {
        let all: Vec<Vec<f32>> = ["low", "steep", "band", "high", "notch", "comb"].iter().map(|f| sound(&format!("supersaw {f} cut=900 res=1"), "lfo a: cut 40 16000 rand 1")).collect();
        for i in 0..all.len() {
            assert!(all[i].iter().all(|x| x.is_finite()));
            for j in 0..i {
                assert!(all[i] != all[j]);
            }
        }
    }

    #[test]
    fn a_closed_gator_is_silent() {
        let out = sound("supersaw rev=0 dly=0", "loudness -20\ngator a: x....... ........ ........");
        assert!(out != sound("supersaw rev=0 dly=0", "loudness -20"));
        // 넷째 칸부터는 닫혀 있다(120 BPM, 한 칸 6000 표본).
        let loud = |a: usize, b: usize| out[2 * a..2 * b].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(loud(30000, 42000) < 0.05 * loud(1000, 5000).max(0.01));
    }

    #[test]
    fn every_value_can_be_moved() {
        for key in crate::score::MOVES {
            for shape in ["sine", "rand", "square"] {
                let (low, high) = match *key {
                    "cut" | "hp" => (80.0, 16000.0),
                    "gain" => (-40.0, -6.0),
                    "ring" => (20.0, 4000.0),
                    "sync" => (1.0, 12.0),
                    _ => (0.0, 1.0),
                };
                let wet = sound("growl", &format!("lfo a: {key} {low} {high} {shape} 1"));
                assert!(wet.iter().all(|x| x.is_finite()), "{key} {shape}");
            }
        }
    }

    /// 넷째 칸 안쪽의 크기를 마디마다. 두 마디를 치는 악보로 잰다.
    fn ridden(line: &str) -> Vec<f32> {
        let s = Score::parse(&format!("space 0.2\ninst a: supersaw rev=0 dly=0\n[x 2]\na: D4:16 | %\n{line}\n[y 1]\na: D4:16\nplay x y")).unwrap();
        let mut p = Player::new(&s);
        let (mut out, mut b) = (Vec::new(), [0.0; 2 * BLOCK]);
        while !p.finished() {
            p.render(&mut b);
            out.extend_from_slice(&b);
        }
        assert!(out.iter().all(|x| x.is_finite()));
        (0..3).map(|k| { let x = &out[k * 192_000 + 48_000..k * 192_000 + 144_000]; (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt() }).collect()
    }

    #[test]
    fn hands_turn_and_let_go() {
        let plain = ridden("");
        for line in ["a.lp: 100 | -", "a.vol: -40 | -", "mix.lp: 80 | -", "mix.hp: 12000 | -", "mix.vol: -40 | -", "mix.stop: 1 | -"] {
            let r = ridden(line);
            assert!(r[0] < 0.5 * plain[0] && (r[2] / plain[2] - 1.0).abs() < 0.2, "{line}: {r:?} {plain:?}");
        }
        for line in ["a.lp: 800\na.lpq: 1", "mix.rep: 2! 1! 0! 0!", "mix.lp: 300 6000\nmix.res: 1"] {
            ridden(&line.replace('\n', " | -\n").to_string().add_tail());
        }
    }

    trait Tail {
        fn add_tail(self) -> String;
    }
    impl Tail for String {
        fn add_tail(self) -> String {
            self + " | -"
        }
    }

    #[test]
    fn an_open_player_sounds_the_same_until_touched() {
        let s = Score::parse("inst a: supersaw rev=0.2 dly=0.1\ninst k: smack live=0.6\ninst h: hat live=1\n[x 2]\na: D4:8 A4:4 -:4 | F4:12 -:4\nk: x...x...x...x... | %\nh: ..x...x...x...x. | %\nplay x").unwrap();
        let (mut a, mut b) = (Player::new(&s), Player::new(&s));
        b.open(&s);
        let (mut x, mut y) = ([0.0; 2 * BLOCK], [0.0; 2 * BLOCK]);
        let mut far = 0.0f32;
        for _ in 0..1000 {
            a.render(&mut x);
            b.render(&mut y);
            far = x.iter().zip(&y).fold(far, |m, (a, b)| m.max((a - b).abs()));
        }
        assert!(far < 1e-3, "{far}");
        b.grip(0, "vol", Some(-60.0));
        b.grip(1, "vol", Some(-60.0));
        b.grip(2, "vol", Some(-60.0));
        b.seek(0);
        for _ in 0..200 {
            b.render(&mut y);
        }
        assert!(y.iter().all(|v| v.abs() < 0.02), "{y:?}");
        b.grip(0, "vol", None);
        b.seek(0);
        for _ in 0..60 {
            b.render(&mut y);
        }
        assert!(y.iter().any(|v| v.abs() > 0.02));
    }

    #[test]
    fn a_still_lfo_changes_nothing() {
        assert!(sound("supersaw cut=3000 res=0.4", "") == sound("supersaw cut=3000 res=0.1", "lfo a: res 0.4 0.4 sine 4"));
    }

    /// 킥이 치고 `ms` 밀리초 뒤의 10 ms 동안, 눌리는 파트의 크기.
    fn pressed_at(head: &str, ms: usize) -> f32 {
        let s = Score::parse(&format!("tempo 120\n{head}\nlife 0\nroom 0\ninst a: sub duck=1 loose=0 a=0.001\ninst k: kick\n[x 1]\na: A4:16\nk: ....x...........\nplay x")).unwrap();
        let mut p = Player::new(&s);
        p.solo(&[true, false]);
        let mut out = Vec::new();
        let mut b = [0.0; 2 * BLOCK];
        while !p.finished() {
            p.render(&mut b);
            out.extend_from_slice(&b);
        }
        let from = 2 * (24000 + 48 * ms);
        out[from..from + 960].iter().map(|x| x * x).sum::<f32>()
    }

    #[test]
    fn a_kick_presses_for_as_many_cells_as_written() {
        // 120 BPM에서 두 칸은 250 ms다.
        let (early, late, free) = (pressed_at("dip 2", 20), pressed_at("dip 2", 200), pressed_at("dip 2", 400));
        assert!(early < 0.1 * free && late > 0.3 * free && late < free, "{early} {late} {free}");
        assert!(pressed_at("dip 6", 200) < 0.5 * late);
        // 아무것도 적지 않은 곡은 눌리지 않는다.
        assert!(pressed_at("", 20) > 0.9 * pressed_at("", 400));
    }

    #[test]
    fn a_living_note_is_never_the_same_twice() {
        let notes = |life: &str| sound("supersaw rev=0 dly=0 loose=0", life);
        assert!(notes("life 0") == notes(""));
        assert!(notes("life 1") != notes("life 0"));
        assert!(notes("life 1") == notes("life 1"));
        assert!(notes("life 1").iter().all(|x| x.is_finite()));
    }

    #[test]
    fn the_small_room_ends_soon() {
        let mut room = Small::new();
        let mut late = 0.0f32;
        let mut all = 0.0f32;
        for i in 0..24000 {
            let (l, r) = room.run(if i == 0 { 1.0 } else { 0.0 }, 0.0);
            all += l * l + r * r;
            if i > 4800 {
                late += l * l + r * r;
            }
        }
        assert!(all > 0.1 && late < 1e-5 * all, "{all} {late}");
    }

    #[test]
    fn punch_lifts_only_the_onset() {
        let mut p = Punch::new();
        let mut out = Vec::new();
        for i in 0..24000 {
            let x = 0.5 * sin1((i as f32 * 60.0 / RATE).fract());
            out.push(p.run(x, x, 1.0).0 / if x.abs() < 0.1 { 1e9 } else { x });
        }
        let top = |a: usize, b: usize| out[a..b].iter().fold(0.0f32, |m, x| m.max(*x));
        assert!(top(0, 480) > 1.4 && top(12000, 24000) < 1.05, "{} {}", top(0, 480), top(12000, 24000));
    }
}
