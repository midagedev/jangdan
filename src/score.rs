//! 악보 읽기.
//!
//! ```text
//! title 제목
//! tempo 172
//! loudness -14
//! swing 58                          뒤쪽 16분음표를 늦춘다(50~75, 50이면 곧다)
//! tape 0.5                          테이프 흔들림 0~1
//! space 3                           리버브 길이(초)
//! drums 0.6                         드럼만 모아 세게 누른 소리를 섞는 정도 0~1
//! clip 2                            리미터에 이만큼(dB)만 남기고 그 위의 봉우리는 깎는다
//! lfo bass: res 0.1 0.8 sine 16     값을 흔든다: 낮은 값, 높은 값, 꼴(sine tri up down square rand), 한 바퀴의 칸
//! arp keys: updown 1 2 x.xx          화음을 한 음씩: 차례(up down updown rand), 한 음의 칸, 옥타브 수, 치는 무늬
//! gator wall: x.x. xxx. x            저·중·고역을 저마다의 무늬(한 글자가 한 칸)로 여닫는다
//! pump 0.8                          킥이 여운까지 누르는 정도 0~1
//! dip 3.6                           킥이 누르는 길이(칸). pump도 dip도 없으면 duck이 거의 듣지 않는다(로파이)
//! echo 3                            딜레이(dly=)의 간격(칸). 안 적으면 pump나 dip이 있을 때 3, 없으면 1.6 ms의 짧은 겹침(로파이의 색)
//! plate 1.8                         판 리버브(plt=)의 길이(초)
//! tone 1 -2 0 1.5 2                 마스터 EQ(dB): 100 아래, 230, 800, 3100, 6500 Hz 위
//! multi 0.5                         대역별 마스터 압축 0~1
//! mono 130                          이 아래(Hz)를 가운데로 모은다
//! wide 0.4                          고음을 옆으로 펴는 정도 0~1
//! life 0.5                          음마다 조금씩 다르고 음높이가 천천히 떠도는 정도 0~1(신스만)
//! room 0.3                          모든 파트가 함께 서 있는 작은 방(초기 반사)의 크기 0~1. 파트의 amb로 덜고 더한다
//! punch 0.5                         드럼의 치는 순간(5 kHz 아래)을 몸통보다 키우는 정도 0~1(drums가 있을 때)
//! crack 0.4                         스네어·박수가 다른 파트를 아주 짧게(0.09초) 비키게 하는 정도 0~1
//! vinyl 0.5                         바이닐 잡음 0~1
//! inst lead: lead cut=6000           악기 = 음색 + 설정
//! layer spark of lead: bell oct=1    같은 음을 다른 음색으로 겹친다
//!
//! [verse 2]                          구간 이름과 마디 수
//! chords: Gmaj7 | A7:8 F#7:8         길이는 16분음표 수, 안 적으면 한 마디
//! lead:   D5:4 -:2 F#5:2! A5:8 | %   음:길이. 한 마디의 합은 16. %는 앞 마디를 되풀이
//! keys:   *:4 -:4 *:8 | %            *는 그때의 코드, ^1 ^2 ..는 그 코드의 n번째 음
//! bass:   _:12 _+:4 | %              _는 코드의 베이스 음, + -는 옥타브
//! kick:   x...x...x..ox... | %       타악은 칸마다 X 세게, x 보통, o 약하게, . 쉼
//! perc:   E(5,16) | E(3,8,1)         유클리드 리듬: 16칸에 5번을 가장 고르게, 셋째 수만큼 돌린다
//! keys.lp: 300 800 | 6000! | -      손으로 돌리는 값: 마디 안에 고르게 놓이고 사이를 미끄러진다. !는 다음 값까지 버티고 -는 비운다
//! kick+bass.vol: 0 | 0! 0! 0! -60!  여러 파트를 함께(파트에서 되는 것은 MOVES, 타악은 DRUM_MOVES)
//! mix.lp: 17000 900 | 300           곡 전체를 쥔다: lp hp res vol rep(방금 친 칸을 되풀이) stop(테이프 멈춤)
//!
//! play verse verse
//! swap Dm7: G9sus4                  다 펼친 곡의 코드를 바꾸고 음을 데려간다. swap 5.1: E7은 그 자리 하나만. edit와 적힌 차례대로
//! swap Dm7: Dm7b5 keep lead twin      그 파트들의 음은 그대로 두고 나머지가 맞춘다
//! voice lead: violin gain=-5         다 펼친 곡에서 그 악기의 음색만 바꾼다. 음은 그대로, 겹친 소리(layer)는 꺼진다
//! edit lead: 5.3=E4:2@0.8 5.7=-C4   다 펼친 곡에 음을 놓거나 치운다(마디.칸, 틱까지는 5.3+17). 타악은 5.3=x@0.8, 5.3=-
//! fit 48 drop=10,24                  드롭 여럿. 마지막이 크고, 사이에 물러났다 돌아온다
//! fit 30 drop=8 bed                 다 펼친 곡을 30초로 줄이거나 늘린다. 8초에 떨어지고, bed면 가락을 빼고 조용히(말소리 밑)
//! ```
//!
//! `|`로 시작하는 줄은 앞줄에 이어진다.
//!
//! 길이 뒤에 `!`는 세게, `?`는 약하게, `~`는 다음 음까지 잇기(같은 음이면 붙임줄, 다르면 미끄러짐).
//! `F1:8@6`은 여덟 칸 동안 워블(필터가 열렸다 닫히기)을 여섯 번 돈다. 음색의 `wdep`가 깊이다.
//! `F1:4x8`은 네 칸을 여덟 번으로 쪼갠 연타다. 타악 칸의 `2`~`9`는 그 칸을 그만큼 쪼갠다.
//! `C5:4=ra`는 그 음을 '라'로 부른다(음색 idol). `=음`은 허밍, `=-`는 앞 모음을 끌고, `~`로 이은 음도 그렇다.
//! `4/3` 같은 분수 길이도 된다. 파트의 마디가 `-`뿐이면 한 마디를 쉰다. `# `부터는 주석이다.

use crate::math::{Rng, exp2, log2};
use crate::patch::Patch;
use crate::rhythm::{TICKS, euclid, starts, swing};
use crate::sing::{Syllable, syllable};
use crate::theory::{Chord, parse_chord, parse_pitch};

/// 한 마디의 틱.
pub const BAR: u32 = 16 * TICKS;

#[derive(Clone, Debug)]
pub struct Note {
    /// 틱으로 센 시작과 길이.
    pub start: u32,
    pub dur: u32,
    pub pitch: i32,
    pub vel: f32,
    /// 음이 울리는 동안 워블이 도는 횟수. 0이면 없다.
    pub wob: f32,
    /// 앞 음에서 어택 없이 이어진다.
    pub slur: bool,
    /// 부르는 음절(`singer`).
    pub syl: Option<Syllable>,
}

pub struct Part {
    pub name: String,
    pub patch: Patch,
    pub layer_of: Option<usize>,
    pub lfos: Vec<Lfo>,
    pub rides: Vec<Ride>,
    pub arp: Option<Arp>,
    /// 저·중·고역을 여는 칸.
    pub gator: Option<[Vec<bool>; 3]>,
    pub notes: Vec<Note>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    Up,
    Down,
    UpDown,
    Rand,
}

/// 함께 울리는 음들을 차례로 하나씩 친다.
#[derive(Clone, Debug)]
pub struct Arp {
    pub order: Order,
    /// 한 음의 틱.
    pub every: u32,
    pub octaves: i32,
    /// 마디의 처음부터 되풀이하는 무늬. 쉬는 자리에서는 차례도 멈춘다.
    pub beat: Vec<bool>,
}

impl Arp {
    fn play(&self, notes: &[Note]) -> Vec<Note> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < notes.len() {
            let first = &notes[i];
            let mut j = i;
            while j < notes.len() && (notes[j].start, notes[j].dur) == (first.start, first.dur) {
                j += 1;
            }
            let mut hand: Vec<i32> = notes[i..j].iter().map(|n| n.pitch).collect();
            hand.sort();
            hand.dedup();
            i = j;
            let mut steps: Vec<i32> = (0..self.octaves).flat_map(|o| hand.iter().map(move |p| p + 12 * o)).collect();
            match self.order {
                Order::Down => steps.reverse(),
                // 끝의 두 음은 되풀이하지 않는다.
                Order::UpDown if steps.len() > 2 => steps.extend(steps.clone()[1..steps.len() - 1].iter().rev()),
                _ => {}
            }
            let mut rng = Rng(first.start.wrapping_mul(2_654_435_761) | 1);
            rng.next_u32();
            let (mut at, mut k, mut last) = (first.start, 0, usize::MAX);
            while at < first.start + first.dur {
                let dur = self.every.min(first.start + first.dur - at);
                let slot = (at % BAR / self.every) as usize;
                if self.beat[slot % self.beat.len()] {
                    let mut pick = k % steps.len();
                    if self.order == Order::Rand {
                        pick = (rng.unit() * steps.len() as f32) as usize % steps.len();
                        if pick == last {
                            pick = (pick + 1) % steps.len();
                        }
                        last = pick;
                    }
                    let vel = if at % (4 * TICKS) == 0 { first.vel } else { first.vel * 0.86 };
                    out.push(Note { start: at, dur, pitch: steps[pick], vel, wob: first.wob, slur: false, syl: None });
                    k += 1;
                }
                at += self.every;
            }
        }
        out
    }
}

fn beats(s: &str) -> Result<Vec<bool>, String> {
    s.chars()
        .map(|c| match c {
            'x' | 'X' => Ok(true),
            '.' => Ok(false),
            _ => Err(format!("a pattern uses only x and .: {s:?}")),
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Sine,
    Tri,
    Up,
    Down,
    Square,
    Rand,
}

/// 음색의 값 하나를 박자에 맞춰 흔든다. 곡의 처음부터 돈다.
#[derive(Clone, Debug)]
pub struct Lfo {
    pub key: String,
    pub low: f32,
    pub high: f32,
    pub shape: Shape,
    /// 한 바퀴의 틱.
    pub every: f64,
}

/// 흔들 수 있는 값. 나머지는 음이 시작할 때나 곡을 읽을 때 한 번만 쓰인다.
pub const MOVES: &[&str] = &[
    "pos", "sync", "fold", "cut", "res", "env", "wdep", "index", "index2", "duty", "pwm", "sub", "air", "vib", "grit", "form", "gain", "pan", "rev", "dly", "cho", "plt", "gat", "shim", "acc", "hp",
    "drive", "ott", "duck", "trem", "ring", "crush", "pha", "phaf", "fla", "flaf", "chop", "del", "delf", "lp", "lpq", "vol",
];
/// 타악은 미리 만든 소리라 이것만 흔들린다.
const DRUM_MOVES: &[&str] = &[
    "gain", "pan", "rev", "dly", "cho", "plt", "gat", "shim", "rum", "hp", "drive", "ott", "duck", "trem", "ring", "crush", "pha", "phaf", "fla", "flaf", "chop", "del", "delf", "lp", "lpq", "vol",
];

/// 곡 전체를 쥐는 손잡이(`mix.이름`)와 놓았을 때의 값.
pub const MIX: &[(&str, f32)] = &[
    ("lp", 0.0),  // 로우패스(Hz), 0이면 끔
    ("res", 0.0), // 두 필터의 공명 0~1
    ("hp", 0.0),  // 하이패스(Hz)
    ("vol", 0.0), // 음량(dB)
    ("rep", 0.0), // 방금 친 만큼(칸)을 되풀이한다
    ("stop", 0.0), // 테이프가 느려지는 정도 0~1
];

/// 한 구간 안에서 손으로 돌리는 값. 구간이 끝나면 놓는다.
#[derive(Clone, Debug)]
pub struct Ride {
    pub key: String,
    pub start: u32,
    pub end: u32,
    /// (자리, 값, 다음 점까지 그대로 버티는가). 자리 차례로.
    pub points: Vec<(u32, f32, bool)>,
}

/// 귀가 옥타브로 듣는 값.
pub fn is_pitch(key: &str) -> bool {
    matches!(key, "cut" | "hp" | "lp" | "ring")
}

impl Ride {
    /// 이 자리(틱)의 값. 첫 점 앞은 첫 점의 값이다.
    pub fn at(&self, tick: f64) -> f32 {
        let next = self.points.iter().position(|p| p.0 as f64 > tick).unwrap_or(self.points.len());
        if next == 0 {
            return self.points[0].1;
        }
        let (from, a, still) = self.points[next - 1];
        if still || next == self.points.len() {
            return a;
        }
        let (to, b, _) = self.points[next];
        let x = ((tick - from as f64) / (to - from) as f64) as f32;
        if is_pitch(&self.key) && a > 0.0 && b > 0.0 {
            a * exp2(x * log2((b / a) as f64) as f32)
        } else {
            a + (b - a) * x
        }
    }

    pub fn holds(&self, tick: f64) -> bool {
        tick >= self.start as f64 && tick < self.end as f64
    }
}

pub struct Section {
    pub name: String,
    pub start: usize,
    pub bars: usize,
}

pub struct Score {
    pub title: String,
    pub tempo: f64,
    pub loudness: f64,
    /// 뒤쪽 16분음표가 오는 때(두 음표의 %). 50이면 곧다.
    pub swing: f64,
    /// 테이프 흔들림과 바이닐 잡음의 양 0~1.
    pub tape: f64,
    pub vinyl: f64,
    /// 리버브가 사라지는 초.
    pub space: f64,
    /// 킥이 여운을 누르는 정도 0~1.
    pub pump: f64,
    /// 킥이 누르는 길이(칸). `pump`도 `dip`도 적지 않았으면 없다.
    pub dip: Option<f64>,
    /// 딜레이의 간격(칸).
    pub echo: Option<f64>,
    /// 판 리버브의 길이(초).
    pub plate: f64,
    /// 마스터 EQ의 다섯 이득(dB).
    pub tone: [f32; 5],
    /// 대역별 마스터 압축.
    pub multi: f64,
    /// 이 아래를 가운데로 모은다(Hz). 0이면 그대로.
    pub mono: f64,
    /// 고음을 옆으로 펴는 정도.
    pub wide: f64,
    pub drums: f64,
    /// 음마다 다른 정도.
    pub life: f64,
    /// 함께 쓰는 작은 방.
    pub room: f64,
    /// 드럼의 치는 순간을 키우는 정도.
    pub punch: f64,
    /// 스네어가 다른 파트를 비키게 하는 정도.
    pub crack: f64,
    pub clip: Option<f64>,
    pub parts: Vec<Part>,
    pub chords: Vec<Chord>,
    pub sections: Vec<Section>,
    /// `mix.` 손잡이들.
    /// `edit` 줄과 행 번호. 읽고 나면 비어 있다.
    edits: Vec<(String, usize)>,
    pub rides: Vec<Ride>,
    /// `move` 줄: 사람이 돌린 손잡이. 곡 전체의 자리로 적혀 악보의 손을 덮는다.
    pub moves: Vec<crate::moves::Move>,
    /// `mute` 줄: 소리를 꺼 둔 파트.
    pub mute: Vec<usize>,
    pub bars: usize,
    /// `fit` 줄이 맞춘 (떨어지는 초, 끝나는 초).
    pub fitted: Option<(f64, f64)>,
    /// 떨어지는 초 모두. 마지막이 `fitted`의 것이다.
    pub drops: Vec<f64>,
    fit: Option<(crate::fit::Fit, usize)>,
}

struct Line {
    part: usize, // CHORDS면 코드 줄
    text: String,
    number: usize,
}

const CHORDS: usize = usize::MAX;

struct Raw {
    name: String,
    bars: usize,
    lines: Vec<Line>,
    /// (`파트+파트.설정` 또는 `mix.설정`, 마디들, 행)
    rides: Vec<(String, String, usize)>,
}

/// 위치를 사람이 읽는 말로.
pub fn at(pos: u32) -> String {
    let beat = 1.0 + (pos % BAR) as f64 / (4 * TICKS) as f64;
    format!("bar {} beat {}", pos / BAR + 1, (beat * 100.0).round() / 100.0)
}

fn number(word: &str, text: &str, low: f64, high: f64) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(v) if v >= low && v <= high => Ok(v),
        _ => Err(format!("{word} must be {low}-{high}: {text:?}")),
    }
}

impl Score {
    /// 초로 센 한 틱.
    pub fn tick(&self) -> f64 {
        15.0 / self.tempo / TICKS as f64
    }

    /// 스윙을 먹인 자리(틱).
    pub fn swung(&self, at: u32) -> u32 {
        swing(at, ((self.swing / 50.0 - 1.0) * TICKS as f64) as u32)
    }

    pub fn chord_at(&self, pos: u32) -> Option<&Chord> {
        self.chords.iter().find(|c| pos >= c.start && pos < c.start + c.dur)
    }

    pub fn parse(src: &str) -> Result<Score, String> {
        let mut score = Score {
            title: String::new(),
            tempo: 120.0,
            loudness: -14.0,
            swing: 50.0,
            tape: 0.0,
            vinyl: 0.0,
            space: 1.7,
            pump: 0.0,
            dip: None,
            echo: None,
            plate: 1.8,
            tone: [0.0; 5],
            multi: 0.0,
            mono: 0.0,
            wide: 0.0,
            drums: 0.0,
            life: 0.0,
            room: 0.0,
            punch: 0.0,
            crack: 0.0,
            clip: None,
            parts: Vec::new(),
            chords: Vec::new(),
            sections: Vec::new(),
            rides: Vec::new(),
            moves: Vec::new(),
            mute: Vec::new(),
            edits: Vec::new(),
            bars: 0,
            fitted: None,
            drops: Vec::new(),
            fit: None,
        };
        let mut raws: Vec<Raw> = Vec::new();
        let mut play: Vec<String> = Vec::new();
        for (i, line) in src.lines().enumerate() {
            let n = i + 1;
            score.line(line, n, &mut raws, &mut play).map_err(|e| format!("line {n}: {e}"))?;
        }
        if play.is_empty() {
            return Err("missing play line".to_string());
        }
        if score.pump > 0.0 && score.dip.is_none() {
            score.dip = Some(3.6);
        }
        if score.dip.is_some() && score.echo.is_none() {
            score.echo = Some(3.0);
        }
        let mut hands: Vec<Vec<i32>> = Vec::new();
        for _ in 0..score.parts.len() {
            hands.push(Vec::new());
        }
        for name in &play {
            let Some(raw) = raws.iter().find(|r| r.name == *name) else {
                return Err(format!("play: no section {name:?}"));
            };
            score.expand(raw, &mut hands)?;
            if score.bars > 2000 {
                return Err("longer than 2000 bars".to_string());
            }
        }
        for part in score.parts.iter_mut() {
            if let Some(arp) = &part.arp {
                part.notes = arp.play(&part.notes);
            }
        }
        for i in 0..score.parts.len() {
            if let Some(of) = score.parts[i].layer_of {
                score.parts[i].notes = score.parts[of].notes.clone();
            }
        }
        for (text, n) in std::mem::take(&mut score.edits) {
            let done = match text.split_once(' ') {
                Some(("swap", rest)) => score.swap_line(rest),
                Some(("move", rest)) => score.move_line(rest),
                Some(("voice", rest)) => score.voice_line(rest),
                Some(("mute", rest)) => rest.split_whitespace().try_for_each(|w| {
                    let p = score.part(w).ok_or_else(|| format!("unknown instrument {w:?}"))?;
                    score.mute.push(p);
                    Ok(())
                }),
                _ => score.edit(&text),
            };
            done.map_err(|e| format!("line {n}: {e}"))?;
        }
        if let Some((want, n)) = score.fit.take() {
            crate::fit::fit(&mut score, want).map_err(|e| format!("line {n}: {e}"))?;
        }
        Ok(score)
    }

    /// `lead: violin gain=-5`. 악기의 음색을 통째로 바꾼다. 음은 그대로고, 겹친 소리(`layer`)는 끈다.
    fn voice_line(&mut self, text: &str) -> Result<(), String> {
        let (name, def) = text.split_once(':').ok_or("expected: voice NAME: SOUND")?;
        let k = self.part(name.trim()).ok_or_else(|| format!("unknown instrument {:?}", name.trim()))?;
        let patch = Patch::parse(def)?;
        if patch.drum.is_some() != self.parts[k].patch.drum.is_some() {
            return Err("drums and pitched sounds cannot trade places".to_string());
        }
        self.parts[k].patch = patch;
        for p in self.parts.iter_mut().filter(|p| p.layer_of == Some(k)) {
            p.patch.gain = -120.0;
        }
        Ok(())
    }

    /// `lead: 5.3=E4:2@0.8 5.7=-C4`. 구간이 되풀이돼도 그 자리 한 번만 바뀐다.
    fn edit(&mut self, text: &str) -> Result<(), String> {
        let (name, body) = text.split_once(':').ok_or("expected: edit PART: BAR.CELL=NOTE:LENGTH@VELOCITY")?;
        let part = self.part(name.trim()).ok_or_else(|| format!("undefined instrument {:?}", name.trim()))?;
        let drum = self.parts[part].patch.drum.is_some();
        for word in body.split_whitespace() {
            let wrong = || format!("cannot read edit: {word:?}");
            let (spot, what) = word.split_once('=').ok_or_else(wrong)?;
            let (spot, tick) = spot.split_once('+').unwrap_or((spot, "0"));
            let (bar, cell) = spot.split_once('.').ok_or_else(wrong)?;
            let bar = number("bar", bar, 1.0, self.bars.max(1) as f64)? as u32 - 1;
            let cell = number("cell", cell, 1.0, 16.0)? as u32 - 1;
            let start = bar * BAR + cell * TICKS + number("tick", tick, 0.0, (TICKS - 1) as f64)? as u32;
            if let Some(gone) = what.strip_prefix('-') {
                let pitch = if drum { 60 } else { parse_pitch(gone)? };
                self.put(part, start, 0, pitch, 0.0);
                continue;
            }
            let (note, vel) = what.split_once('@').unwrap_or((what, "0.8"));
            let vel = number("velocity", vel, 0.01, 1.0)? as f32;
            let (pitch, dur) = note.split_once(':').unwrap_or((note, "1"));
            let pitch = if drum { 60 } else { parse_pitch(pitch)? };
            self.put(part, start, length(dur)?, pitch, vel);
        }
        Ok(())
    }

    /// 음을 하나 놓거나(`vel` > 0) 치운다. 타악은 한 자리에 하나뿐이다.
    pub fn put(&mut self, part: usize, start: u32, dur: u32, pitch: i32, vel: f32) {
        let Some(p) = self.parts.get_mut(part) else { return };
        let drum = p.patch.drum.is_some();
        p.notes.retain(|n| n.start != start || (n.pitch != pitch && !drum));
        if vel > 0.0 {
            p.notes.push(Note { start, dur, pitch, vel, wob: 0.0, slur: false, syl: None });
            p.notes.sort_by_key(|n| (n.start, n.pitch));
        }
    }

    fn part(&self, name: &str) -> Option<usize> {
        self.parts.iter().position(|p| p.name == name)
    }

    fn add_part(&mut self, name: &str, def: &str, layer_of: Option<usize>) -> Result<(), String> {
        if name.is_empty() || name == "chords" || self.part(name).is_some() {
            return Err(format!("instrument name is reserved or already used: {name:?}"));
        }
        let patch = Patch::parse(def)?;
        self.parts.push(Part { name: name.to_string(), patch, layer_of, lfos: Vec::new(), rides: Vec::new(), arp: None, gator: None, notes: Vec::new() });
        Ok(())
    }

    fn line(&mut self, line: &str, n: usize, raws: &mut Vec<Raw>, play: &mut Vec<String>) -> Result<(), String> {
        let mut text = line;
        if let Some(j) = text.find("# ") {
            if j == 0 || text.as_bytes()[j - 1] == b' ' {
                text = &text[..j];
            }
        }
        let text = text.trim();
        if text.is_empty() || text == "#" {
            return Ok(());
        }
        if let Some(head) = text.strip_prefix('[') {
            let words: Vec<&str> = head.trim_end_matches(']').split_whitespace().collect();
            if words.len() != 2 {
                return Err("expected: [NAME BARS]".to_string());
            }
            let bars = number("bars", words[1], 1.0, 256.0)? as usize;
            if raws.iter().any(|r| r.name == words[0]) {
                return Err(format!("section {:?} is defined twice", words[0]));
            }
            raws.push(Raw { name: words[0].to_string(), bars, lines: Vec::new(), rides: Vec::new() });
            return Ok(());
        }
        if text.starts_with('|') {
            let last = raws.last_mut().and_then(|r| r.lines.last_mut()).ok_or("no line to continue")?;
            let (part, text) = (last.part, text.to_string());
            raws.last_mut().ok_or("no section yet")?.lines.push(Line { part, text, number: n });
            return Ok(());
        }
        let (word, rest) = text.split_once(' ').unwrap_or((text, ""));
        let rest = rest.trim();
        match word {
            "title" => self.title = rest.to_string(),
            "edit" => self.edits.push((rest.to_string(), n)),
            "fit" => self.fit = Some((crate::fit::Fit::parse(rest)?, n)),
            "swap" | "move" | "mute" | "voice" => self.edits.push((format!("{word} {rest}"), n)),
            "tempo" => self.tempo = number(word, rest, 40.0, 300.0)?,
            "loudness" => self.loudness = number(word, rest, -40.0, -6.0)?,
            "swing" => self.swing = number(word, rest, 50.0, 75.0)?,
            "tape" => self.tape = number(word, rest, 0.0, 1.0)?,
            "vinyl" => self.vinyl = number(word, rest, 0.0, 1.0)?,
            "space" => self.space = number(word, rest, 0.2, 8.0)?,
            "drums" => self.drums = number(word, rest, 0.0, 1.0)?,
            "life" => self.life = number(word, rest, 0.0, 1.0)?,
            "room" => self.room = number(word, rest, 0.0, 1.0)?,
            "punch" => self.punch = number(word, rest, 0.0, 1.0)?,
            "crack" => self.crack = number(word, rest, 0.0, 1.0)?,
            "clip" => self.clip = Some(number(word, rest, 0.0, 12.0)?),
            "pump" => self.pump = number(word, rest, 0.0, 1.0)?,
            "dip" => self.dip = Some(number(word, rest, 0.5, 8.0)?),
            "echo" => self.echo = Some(number(word, rest, 0.25, 16.0)?),
            "tone" => {
                let words: Vec<&str> = rest.split_whitespace().collect();
                if words.len() != 5 {
                    return Err("tone needs five gains".to_string());
                }
                for (to, w) in self.tone.iter_mut().zip(words) {
                    *to = number(word, w, -12.0, 12.0)? as f32;
                }
            }
            "multi" => self.multi = number(word, rest, 0.0, 1.0)?,
            "mono" => self.mono = number(word, rest, 0.0, 400.0)?,
            "wide" => self.wide = number(word, rest, 0.0, 1.0)?,
            "plate" => self.plate = number(word, rest, 0.3, 6.0)?,
            "play" => {
                for name in rest.split_whitespace() {
                    play.push(name.to_string());
                }
            }
            "inst" => {
                let (name, def) = rest.split_once(':').ok_or("expected: inst NAME: PATCH")?;
                self.add_part(name.trim(), def, None)?;
            }
            "arp" => {
                let form = "arp 악기: 차례 칸 옥타브 [무늬]";
                let (name, body) = rest.split_once(':').ok_or(form)?;
                let part = self.part(name.trim()).ok_or_else(|| format!("unknown instrument {:?}", name.trim()))?;
                if self.parts[part].patch.drum.is_some() || self.parts[part].layer_of.is_some() {
                    return Err("drums and layers cannot have an arp".to_string());
                }
                let words: Vec<&str> = body.split_whitespace().collect();
                if words.len() != 3 && words.len() != 4 {
                    return Err(form.to_string());
                }
                let order = match words[0] {
                    "up" => Order::Up,
                    "down" => Order::Down,
                    "updown" => Order::UpDown,
                    "rand" => Order::Rand,
                    o => return Err(format!("unknown order {o:?}. Use up, down, updown or rand")),
                };
                let octaves = number("octaves", words[2], 1.0, 4.0)? as i32;
                let beat = beats(words.get(3).unwrap_or(&"x"))?;
                self.parts[part].arp = Some(Arp { order, every: length(words[1])?, octaves, beat });
            }
            "gator" => {
                let form = "gator 악기: 저역무늬 중역무늬 고역무늬";
                let (name, body) = rest.split_once(':').ok_or(form)?;
                let part = self.part(name.trim()).ok_or_else(|| format!("unknown instrument {:?}", name.trim()))?;
                let words: Vec<&str> = body.split_whitespace().collect();
                let [a, b, c] = words[..] else {
                    return Err(form.to_string());
                };
                self.parts[part].gator = Some([beats(a)?, beats(b)?, beats(c)?]);
            }
            "lfo" => {
                let form = "lfo 악기: 값 낮게 높게 꼴 칸";
                let (name, body) = rest.split_once(':').ok_or(form)?;
                let part = self.part(name.trim()).ok_or_else(|| format!("unknown instrument {:?}", name.trim()))?;
                let words: Vec<&str> = body.split_whitespace().collect();
                let [key, low, high, shape, every] = words[..] else {
                    return Err(form.to_string());
                };
                let can = if self.parts[part].patch.drum.is_some() { DRUM_MOVES } else { MOVES };
                if !can.contains(&key) {
                    return Err(format!("{key:?} cannot be modulated. Available: {}", can.join(" ")));
                }
                let shape = match shape {
                    "sine" => Shape::Sine,
                    "tri" => Shape::Tri,
                    "up" => Shape::Up,
                    "down" => Shape::Down,
                    "square" => Shape::Square,
                    "rand" => Shape::Rand,
                    _ => return Err(format!("unknown shape {shape:?}. Use sine, tri, up, down, square or rand")),
                };
                let (low, high) = (number(key, low, -60.0, 20000.0)? as f32, number(key, high, -60.0, 20000.0)? as f32);
                let every = number("cell", every, 0.25, 1024.0)? * TICKS as f64;
                self.parts[part].lfos.push(Lfo { key: key.to_string(), low, high, shape, every });
            }
            "layer" => {
                let (head, def) = rest.split_once(':').ok_or("expected: layer NEW of NAME: PATCH")?;
                let words: Vec<&str> = head.split_whitespace().collect();
                if words.len() != 3 || words[1] != "of" {
                    return Err("expected: layer NEW of NAME: PATCH".to_string());
                }
                let of = self.part(words[2]).ok_or_else(|| format!("unknown instrument {:?}", words[2]))?;
                if self.parts[of].layer_of.is_some() {
                    return Err("a layer cannot sit on another layer".to_string());
                }
                self.add_part(words[0], def, Some(of))?;
            }
            _ => {
                let (name, body) = text.split_once(':').ok_or_else(|| format!("unknown line: {text:?}"))?;
                let name = name.trim();
                let raw = raws.last_mut().ok_or("must be inside a section ([NAME BARS])")?;
                if name.contains('.') {
                    raw.rides.push((name.to_string(), body.to_string(), n));
                    return Ok(());
                }
                let part = if name == "chords" {
                    CHORDS
                } else {
                    match self.part(name) {
                        Some(p) if self.parts[p].layer_of.is_none() => p,
                        Some(_) => return Err(format!("{name:?} is a layer and has no notes of its own")),
                        None => return Err(format!("undefined instrument {name:?}")),
                    }
                };
                raw.lines.push(Line { part, text: body.to_string(), number: n });
            }
        }
        Ok(())
    }

    /// 한 파트가 구간에서 연주할 마디들. 여러 줄은 이어 붙이고 `%`는 앞 마디로 바꾼다.
    fn bars(raw: &Raw, part: usize, name: &str) -> Result<Vec<(String, usize)>, String> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for line in &raw.lines {
            if line.part != part {
                continue;
            }
            let mut text = line.text.trim();
            text = text.strip_prefix('|').unwrap_or(text);
            text = text.strip_suffix('|').unwrap_or(text);
            for bar in text.split('|') {
                let bar = bar.trim();
                let content = match (bar, out.last()) {
                    ("%", Some(last)) => last.0.clone(),
                    ("%", None) => return Err(format!("line {}: the first bar cannot be %", line.number)),
                    _ => bar.to_string(),
                };
                out.push((content, line.number));
            }
        }
        if out.len() != raw.bars {
            return Err(format!("[{}] {name}: {} bars written, but the section has {}", raw.name, out.len(), raw.bars));
        }
        Ok(out)
    }

    fn expand(&mut self, raw: &Raw, hands: &mut [Vec<i32>]) -> Result<(), String> {
        let base = self.bars as u32 * BAR;
        if raw.lines.iter().any(|l| l.part == CHORDS) {
            for (b, (text, n)) in Self::bars(raw, CHORDS, "chords")?.iter().enumerate() {
                let from = self.chords.len();
                let mut lengths = Vec::new();
                for word in text.split_whitespace() {
                    let (name, dur) = match word.split_once(':') {
                        Some((name, l)) => (name, length(l).map_err(|e| format!("line {n}: {e}"))?),
                        None => (word, BAR),
                    };
                    let mut chord = parse_chord(name).map_err(|e| format!("line {n}: {e}"))?;
                    chord.dur = dur;
                    self.chords.push(chord);
                    lengths.push(dur);
                }
                let places = full(&lengths).map_err(|e| format!("line {n}: [{}] chords, bar {}: {e}", raw.name, b + 1))?;
                for (k, place) in places.iter().enumerate() {
                    self.chords[from + k].start = base + b as u32 * BAR + place;
                }
            }
        }
        for part in 0..self.parts.len() {
            if !raw.lines.iter().any(|l| l.part == part) {
                continue;
            }
            let name = self.parts[part].name.clone();
            let mut tied: Vec<usize> = Vec::new();
            for (b, (text, n)) in Self::bars(raw, part, &name)?.iter().enumerate() {
                let start = base + b as u32 * BAR;
                let done = if text == "-" {
                    tied.clear();
                    Ok(())
                } else if self.parts[part].patch.drum.is_some() {
                    self.drum_bar(part, start, text)
                } else {
                    self.note_bar(part, start, text, &mut hands[part], &mut tied)
                };
                done.map_err(|e| format!("line {n}: [{}] {name}, bar {}: {e}", raw.name, b + 1))?;
            }
        }
        for (head, text, n) in &raw.rides {
            self.ride(raw, base, head, text).map_err(|e| format!("line {n}: [{}] {head}: {e}", raw.name))?;
        }
        self.sections.push(Section { name: raw.name.clone(), start: self.bars, bars: raw.bars });
        self.bars += raw.bars;
        Ok(())
    }

    /// `파트.설정: 300 800 | 6000! | -`. 마디 안의 값들은 고르게 놓이고 사이를 미끄러진다.
    /// `!`는 다음 값까지 버티고, `-`는 점을 찍지 않는다.
    fn ride(&mut self, raw: &Raw, base: u32, head: &str, text: &str) -> Result<(), String> {
        let (who, key) = head.split_once('.').ok_or("expected: PART.SETTING")?;
        let text = text.trim();
        let text = text.strip_prefix('|').unwrap_or(text);
        let text = text.strip_suffix('|').unwrap_or(text);
        let mut points: Vec<(u32, f32, bool)> = Vec::new();
        let mut bars = 0;
        let mut last = "";
        for bar in text.split('|') {
            let mut bar = bar.trim();
            if bar == "%" {
                bar = last;
            }
            last = bar;
            let words: Vec<&str> = bar.split_whitespace().collect();
            if words.len() > 64 {
                return Err("at most 64 values per bar".to_string());
            }
            for (k, word) in words.iter().enumerate() {
                if *word == "-" {
                    continue;
                }
                let (word, still) = match word.strip_suffix('!') {
                    Some(w) => (w, true),
                    None => (*word, false),
                };
                let v = number(key, word, -60.0, 20000.0)? as f32;
                points.push((base + bars * BAR + k as u32 * BAR / words.len() as u32, v, still));
            }
            bars += 1;
        }
        if bars != raw.bars as u32 {
            return Err(format!("{bars} bars written, but the section has {}", raw.bars));
        }
        if points.is_empty() {
            return Err("no values".to_string());
        }
        let ride = Ride { key: key.to_string(), start: base, end: base + raw.bars as u32 * BAR, points };
        if who == "mix" {
            if !MIX.iter().any(|m| m.0 == key) {
                return Err(format!("mix accepts: {}", MIX.iter().map(|m| m.0).collect::<Vec<_>>().join(" ")));
            }
            self.rides.push(ride);
            return Ok(());
        }
        for name in who.split('+') {
            let part = self.part(name).ok_or_else(|| format!("unknown instrument {name:?}"))?;
            let can = if self.parts[part].patch.drum.is_some() { DRUM_MOVES } else { MOVES };
            if !can.contains(&key) {
                return Err(format!("{key:?} cannot be automated. Available: {}", can.join(" ")));
            }
            self.parts[part].rides.push(ride.clone());
        }
        Ok(())
    }

    fn drum_bar(&mut self, part: usize, start: u32, text: &str) -> Result<(), String> {
        let cells = match text.strip_prefix("E(").and_then(|t| t.strip_suffix(')')) {
            Some(inner) => euclid_cells(inner)?,
            None => text.chars().filter(|c| *c != ' ').collect(),
        };
        if cells.is_empty() || cells.len() % 4 != 0 || cells.len() > 64 || BAR % cells.len() as u32 != 0 {
            return Err(format!("{} cells (usually 16, a multiple of 4)", cells.len()));
        }
        let width = BAR / cells.len() as u32;
        for (k, c) in cells.iter().enumerate() {
            let vel = match c {
                'X' => 1.0,
                'x' => 0.8,
                'o' => 0.42,
                '2'..='9' => {
                    let n = *c as u32 - '0' as u32;
                    if width % n != 0 {
                        return Err(format!("a cell cannot be split evenly into {n}"));
                    }
                    for i in 0..n {
                        let vel = 0.5 + 0.35 * i as f32 / (n - 1) as f32;
                        let at = start + k as u32 * width + i * (width / n);
                        self.parts[part].notes.push(Note { start: at, dur: width / n, pitch: 60, vel, wob: 0.0, slur: false, syl: None });
                    }
                    continue;
                }
                '.' | '-' => continue,
                _ => return Err(format!("a drum cell is one of X x o . 2-9: {c:?}")),
            };
            self.parts[part].notes.push(Note { start: start + k as u32 * width, dur: width, pitch: 60, vel, wob: 0.0, slur: false, syl: None });
        }
        Ok(())
    }

    fn note_bar(&mut self, part: usize, start: u32, text: &str, hand: &mut Vec<i32>, tied: &mut Vec<usize>) -> Result<(), String> {
        let mut said = Vec::new();
        let mut lengths = Vec::new();
        for word in words(text) {
            let (body, mut len) = word.rsplit_once(':').ok_or_else(|| format!("missing length: {word:?} (NOTE:LENGTH)"))?;
            let mut syl = None;
            if let Some((l, s)) = len.split_once('=') {
                (len, syl) = (l, Some(syllable(s).ok_or_else(|| format!("unknown syllable {s:?} (try ra, shi, tsu, n)"))?));
            }
            let (mut vel, mut join) = (0.78, false);
            loop {
                if let Some(l) = len.strip_suffix('!') {
                    (len, vel) = (l, 1.0);
                } else if let Some(l) = len.strip_suffix('?') {
                    (len, vel) = (l, 0.52);
                } else if let Some(l) = len.strip_suffix('~') {
                    (len, join) = (l, true);
                } else {
                    break;
                }
            }
            let mut wob = 0.0;
            if let Some((l, n)) = len.split_once('@') {
                (len, wob) = (l, number("@", n, 0.25, 64.0)? as f32);
            }
            let mut times = 1;
            if let Some((l, n)) = len.split_once('x') {
                (len, times) = (l, number("x", n, 2.0, 64.0)? as u32);
            }
            let whole = length(len)?;
            if whole % times != 0 || (join && times > 1) {
                return Err(format!("{word:?}: cannot be split evenly into {times}, or ~ is on a roll"));
            }
            for k in 0..times {
                // 연타는 여리게 시작해 끝으로 갈수록 세진다.
                let swell = if times > 1 { 0.75 + 0.25 * k as f32 / (times - 1) as f32 } else { 1.0 };
                lengths.push(whole / times);
                said.push((body, vel * swell, join, wob, syl));
            }
        }
        let places = full(&lengths).map_err(|e| format!("{e}: {text}"))?;
        for (k, (body, vel, join, wob, syl)) in said.into_iter().enumerate() {
            let (here, dur) = (start + places[k], lengths[k]);
            let before = std::mem::take(tied);
            if body == "-" {
                continue;
            }
            let pitches = self.pitches(part, body, here, hand)?;
            let single = pitches.len() == 1 && before.len() == 1;
            let notes = &mut self.parts[part].notes;
            for pitch in pitches {
                let same = before.iter().copied().find(|k| notes[*k].pitch == pitch);
                let index = match same {
                    Some(k) => {
                        notes[k].dur += dur;
                        k
                    }
                    None => {
                        notes.push(Note { start: here, dur, pitch, vel, wob, slur: single, syl });
                        notes.len() - 1
                    }
                };
                if join {
                    tied.push(index);
                }
            }
        }
        Ok(())
    }

    fn pitches(&self, part: usize, body: &str, pos: u32, hand: &mut Vec<i32>) -> Result<Vec<i32>, String> {
        let kind = body.as_bytes().first().copied().unwrap_or(b' ');
        if kind == b'[' {
            let mut out = Vec::new();
            for word in body.trim_matches(|c| c == '[' || c == ']').split_whitespace() {
                out.push(parse_pitch(word)?);
            }
            return if out.is_empty() { Err("empty chord".to_string()) } else { Ok(out) };
        }
        if kind != b'*' && kind != b'^' && kind != b'_' {
            return Ok(vec![parse_pitch(body)?]);
        }
        let chord = self.chord_at(pos).ok_or_else(|| format!("{body:?} needs a chords line in this section"))?;
        let mut rest = &body[1..];
        let mut shift = 0;
        loop {
            if let Some(r) = rest.strip_suffix('+') {
                (rest, shift) = (r, shift + 12);
            } else if let Some(r) = rest.strip_suffix('-') {
                (rest, shift) = (r, shift - 12);
            } else {
                break;
            }
        }
        if kind == b'_' {
            if !rest.is_empty() {
                return Err(format!("only + or - may follow _: {body:?}"));
            }
            return Ok(vec![28 + (chord.bass - 28).rem_euclid(12) + shift]); // E1~Eb2
        }
        let voicing = chord.voicing(self.parts[part].patch.center as i32, self.parts[part].patch.bare > 0.5, hand);
        *hand = voicing.clone();
        if kind == b'^' {
            let k = match rest.parse::<usize>() {
                Ok(k) if (1..=12).contains(&k) => k - 1,
                _ => return Err(format!("n in ^n must be 1-12: {body:?}")),
            };
            return Ok(vec![voicing[k % voicing.len()] + 12 * (k / voicing.len()) as i32 + shift]);
        }
        if !rest.is_empty() {
            return Err(format!("only + or - may follow *: {body:?}"));
        }
        Ok(voicing.iter().map(|p| p + shift).collect())
    }
}

/// 길이들을 한 마디에 늘어놓은 자리.
fn full(lengths: &[u32]) -> Result<Vec<u32>, String> {
    starts(lengths, BAR).ok_or_else(|| {
        let sum = lengths.iter().map(|l| *l as f64).sum::<f64>() / TICKS as f64;
        format!("lengths add up to {} (must be 16)", (sum * 1000.0).round() / 1000.0)
    })
}

/// `3/2` 같은 16분음표 수를 틱으로. 틱으로 떨어지지 않으면 오류다.
fn length(s: &str) -> Result<u32, String> {
    let v = match s.split_once('/') {
        Some((a, b)) => match (a.parse::<f64>(), b.parse::<f64>()) {
            (Ok(a), Ok(b)) if b > 0.0 => a * TICKS as f64 / b,
            _ => -1.0,
        },
        None => s.parse::<f64>().unwrap_or(-1.0) * TICKS as f64,
    };
    let whole = v.round();
    if whole >= 1.0 && whole <= BAR as f64 && (v - whole).abs() < 1e-6 {
        Ok(whole as u32)
    } else {
        Err(format!("bad length: {s:?} (in steps of 1/{TICKS} of a sixteenth)"))
    }
}

/// `E(5,16)`: 16칸에 5번을 가장 고르게. 셋째 수는 왼쪽으로 돌리는 칸.
fn euclid_cells(inner: &str) -> Result<Vec<char>, String> {
    let mut n = Vec::new();
    for word in inner.split(',') {
        n.push(word.trim().parse::<u32>().unwrap_or(u32::MAX));
    }
    if n.len() == 2 {
        n.push(0);
    }
    if n.len() != 3 || n[0] == 0 || n[0] > n[1] || n[1] > 64 || n[2] >= n[1] {
        return Err(format!("expected E(HITS,CELLS[,SHIFT]): E({inner})"));
    }
    let cells = euclid(n[0], n[1]);
    Ok((0..cells.len()).map(|k| if cells[(k + n[2] as usize) % cells.len()] { 'x' } else { '.' }).collect())
}

/// 공백으로 나누되 `[C4 E4 G4]:4`의 괄호 안은 묶는다.
fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    let mut inside = false;
    for (i, b) in text.bytes().enumerate() {
        match b {
            b'[' => inside = true,
            b']' => inside = false,
            b' ' if !inside => {
                if i > from {
                    out.push(&text[from..i]);
                }
                from = i + 1;
            }
            _ => {}
        }
    }
    if text.len() > from {
        out.push(&text[from..]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(bar: &str) -> Result<Score, String> {
        Score::parse(&format!("inst a: lead\ninst k: kick\n[x 1]\nchords: Gmaj7/B\n{bar}\nplay x x"))
    }

    #[test]
    fn notes_and_lengths() {
        let s = one("a: D5:4 -:2 F#5:2! [G4 B4]:8?").unwrap();
        let n = &s.parts[0].notes;
        assert_eq!((s.bars, n.len()), (2, 8));
        assert_eq!((n[1].pitch, n[1].start, n[1].dur, n[1].vel), (78, 6 * TICKS, 2 * TICKS, 1.0));
        assert_eq!(n[4].start, BAR);
        assert!(one("a: 16/3").is_err());
        assert!(one("a: D5:16/3 E5:16/3 F5:16/3").is_ok());
    }

    #[test]
    fn a_bar_has_to_be_full() {
        let e = one("a: D5:4 E5:4").err().unwrap();
        assert!(e.contains("lengths add up to 8") && e.starts_with("line 5:"), "{e}");
        assert!(one("a: D5:16\n| %").err().unwrap().contains("2 bars written"));
        assert!(one("k: x...x").is_err() && one("k: x...?...x...x...").is_err());
    }

    #[test]
    fn euclidean_drums() {
        let s = one("k: E(3,8)").unwrap();
        let at: Vec<u32> = s.parts[1].notes[..3].iter().map(|n| n.start / (2 * TICKS)).collect();
        assert_eq!(at, [0, 3, 6]);
        for bad in ["E(0,8)", "E(9,8)", "E(3)", "E(3,8,8)", "E(3,7)", "E(a,8)"] {
            assert!(one(&format!("k: {bad}")).is_err(), "{bad}");
        }
    }

    #[test]
    fn ties_and_slurs() {
        let s = one("a: D5:4~ D5:4~ E5:8").unwrap();
        let n = &s.parts[0].notes;
        assert_eq!((n[0].dur, n[0].slur, n[1].pitch, n[1].slur), (8 * TICKS, false, 76, true));
    }

    #[test]
    fn arps() {
        let of = |arp: &str| {
            let s = Score::parse(&format!("inst a: lead\narp a: {arp}\n[x 1]\na: [C4 E4 G4]:8 [D4 F4]:8\nplay x"))?;
            Ok::<_, String>(s.parts[0].notes.iter().map(|n| (n.start / TICKS, n.pitch)).collect::<Vec<_>>())
        };
        assert_eq!(of("up 2 1").unwrap(), [(0, 60), (2, 64), (4, 67), (6, 60), (8, 62), (10, 65), (12, 62), (14, 65)]);
        assert_eq!(of("updown 2 1").unwrap()[..4], [(0, 60), (2, 64), (4, 67), (6, 64)]);
        assert_eq!(of("down 4 2").unwrap(), [(0, 79), (4, 76), (8, 77), (12, 74)]);
        assert_eq!(of("up 1 1 x...").unwrap(), [(0, 60), (4, 64), (8, 62), (12, 65)]);
        let r = of("rand 1 3").unwrap();
        assert!(r.len() == 16 && r.windows(2).take(7).all(|w| w[0].1 != w[1].1));
        assert!(r[..8].iter().all(|n| [0, 4, 7].contains(&(n.1 % 12))) && r[8..].iter().all(|n| [2, 5].contains(&(n.1 % 12))));
        for bad in ["sideways 1 1", "up 0 1", "up 1 9", "up 1 1 xo", "up 1"] {
            assert!(of(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn rides() {
        let parse = |line: &str| Score::parse(&format!("inst a: bass\ninst k: kick\n[x 2]\na: D2:16 | %\n{line}\nplay x x"));
        let s = parse("a.cut: 200 800 | 3200! 100\nmix.lp: 400 | -").unwrap();
        let r = &s.parts[0].rides;
        assert!(r.len() == 2 && r[1].start == 2 * BAR && r[1].end == 4 * BAR);
        // 반 마디의 반에서는 한 옥타브, 버티는 값은 다음 점에서 뛴다.
        assert!((r[0].at(BAR as f64 / 4.0) - 400.0).abs() < 1.0);
        assert!(r[0].at(BAR as f64 * 1.49) == 3200.0 && r[0].at(BAR as f64 * 1.5) == 100.0);
        assert!(s.rides.len() == 2 && s.rides[0].at(BAR as f64) == 400.0);
        assert!(parse("k.cut: 200 | %").is_err() && parse("a.cut: 200").is_err() && parse("mix.cut: 1 | 1").is_err() && parse("a+k.vol: -6 | 0").is_ok());
    }

    #[test]
    fn lfos() {
        let of = |line: &str| Score::parse(&format!("inst a: lead\ninst k: kick\n{line}\n[x 1]\na: D5:16\nplay x"));
        let l = of("lfo a: res 0.1 0.8 tri 16").unwrap().parts[0].lfos[0].clone();
        assert_eq!((l.key.as_str(), l.low, l.high, l.shape, l.every), ("res", 0.1, 0.8, Shape::Tri, 16.0 * TICKS as f64));
        assert!(of("lfo k: gain -20 -5 square 4").is_ok());
        for bad in ["lfo a: uni 1 8 sine 4", "lfo a: res 0 1 wavy 4", "lfo b: res 0 1 sine 4", "lfo a: res 0 1 sine", "lfo k: cut 100 900 sine 4"] {
            assert!(of(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn rolls() {
        let s = one("a: D5:4x8@1! D5:12").unwrap();
        let n = &s.parts[0].notes;
        assert_eq!((n[1].start, n[7].start, n[7].dur, n[7].vel, n[8].start), (TICKS / 2, 7 * TICKS / 2, TICKS / 2, 1.0, 4 * TICKS));
        let s = one("k: 4...............").unwrap();
        assert_eq!(s.parts[1].notes[..4].iter().map(|n| n.start).collect::<Vec<_>>(), [0, 60, 120, 180]);
        for bad in ["a: D5:16x7", "a: D5:4x8~ D5:12", "a: D5:16x", "k: 7..............."] {
            assert!(one(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn wobbles() {
        let s = one("a: D5:8@6! D5:8").unwrap();
        let n = &s.parts[0].notes;
        assert_eq!((n[0].wob, n[0].vel, n[1].wob), (6.0, 1.0, 0.0));
        assert!(one("a: D5:16@x").is_err() && one("a: D5:16@0").is_err());
    }

    #[test]
    fn chord_words() {
        let s = one("a: *:4 ^1:4 ^5:4 _+:4").unwrap();
        let n = &s.parts[0].notes;
        assert!(n[..4].iter().all(|n| s.chords[0].has(n.pitch)));
        assert_eq!(n[5].pitch, n[4].pitch + 12);
        assert_eq!(n[6].pitch, 47);
        assert!(one("a: ^0:16").is_err());
    }

    #[test]
    fn an_edit_changes_one_place_only() {
        let head = "inst a: supersaw\ninst k: smack\n[x 1]\na: D4:8 A4:8\nk: x...x...x...x...\nplay x x\n";
        let s = Score::parse(&format!("{head}edit a: 2.1=-D4 2.3+17=E4:3/2@0.8\nedit k: 1.5=- 2.2=x@0.9")).unwrap();
        let a: Vec<_> = s.parts[0].notes.iter().map(|n| (n.start, n.dur, n.pitch)).collect();
        assert_eq!(a, [(0, 1920, 62), (1920, 1920, 69), (3840 + 497, 360, 64), (3840 + 1920, 1920, 69)]);
        assert_eq!(s.parts[1].notes.iter().map(|n| n.start).collect::<Vec<_>>(), [0, 1920, 2880, 3840, 4080, 4800, 5760, 6720]);
        assert_eq!((s.parts[0].notes[2].vel, s.parts[1].notes[4].vel), (0.8, 0.9));
        for bad in ["edit b: 1.1=C4", "edit a: 3.1=C4", "edit a: 1.17=C4", "edit a: 1.1", "edit a: 1.1=H4", "edit a: 1.1=C4:0", "edit a"] {
            assert!(Score::parse(&format!("{head}{bad}")).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_bad_line_is_an_error() {
        for bad in ["[", "zzz", "tempo x", "inst a", "layer b of c: lead", "a: D5:16", "[v 0]", "play 없음", "inst chords: lead", "[v 1]\n:"] {
            assert!(Score::parse(bad).is_err(), "{bad}");
        }
    }
}
