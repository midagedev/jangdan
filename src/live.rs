//! 연주하면서 만지는 곡. 브라우저의 방이 이 문으로만 엔진과 이야기한다.

use crate::arp::{Arp, Way};
use crate::math::exp2;
use crate::patch::Patch;
use crate::player::Player;
use crate::moves::Take;
use crate::score::{MIX, Note, Score};
use crate::theory::{Chord, parse_chord, pitch_name};
use crate::{BLOCK, RATE};

/// 파트마다 밖에서 볼 수 있는 손잡이. 차례가 곧 번호다.
pub const KNOBS: &[&str] = &["vol", "pan", "lp", "lpq", "hp", "drive", "cho", "del", "plt", "duck", "crush", "pha", "cut", "res", "env", "envd", "a", "d", "s", "r", "det", "sub", "glide", "vib", "fla", "flt", "wave"];

pub struct Deck {
    score: Score,
    player: Player,
    /// 되풀이할 표본 구간.
    around: Option<(i64, i64)>,
    /// 마디 선에서 옮겨 갈 자리.
    jump: Option<i64>,
    playing: bool,
    /// 켜고 끌 때 딱 소리가 나지 않게 하는 문.
    door: f32,
    /// 멈춘 채 건반을 누를 때 곡이 서 있는 자리와, 소리가 가라앉기까지 남은 블록.
    idle: Option<(i64, u32)>,
    /// 파트마다 켜 둔 아르페지오와, 곡이 멈췄을 때 그것이 세는 틱.
    arps: Vec<Option<Arp>>,
    clock: f64,
    /// 돌리는 손잡이를 악보에 적는가, 지금 돌리고 있는 손들, 적힌 것이 바뀐 횟수.
    rec: bool,
    takes: Vec<Take>,
    /// 가만히 쥐고 있어 적기를 마친 손: (파트, 손잡이, 멈춰 있는 값). 나중에 놓으면 거기서 놓은 것으로 적는다.
    rest: Vec<(i32, usize, f32)>,
    pub moved: u32,
}

/// 누른 음이 끝난 뒤 울림이 가라앉을 때까지 더 돌리는 블록(4초).
const TAIL: u32 = 1500;

impl Deck {
    pub fn new(src: &str) -> Result<Deck, String> {
        let score = Score::parse(src)?;
        let mut player = Player::new(&score);
        player.open(&score);
        let arps = score.parts.iter().map(|_| None).collect();
        Ok(Deck { score, player, around: None, jump: None, playing: false, door: 0.0, idle: None, arps, clock: 0.0, rec: false, takes: Vec::new(), rest: Vec::new(), moved: 0 })
    }

    /// 악보가 적은 음량에 맞춘다. 곡을 끝까지 몇 번 돌리므로 소리 내는 실에서 부르지 않는다.
    pub fn level(&mut self) {
        self.player.volume = Player::level(&self.score, None);
    }

    /// 가장 센 데만 듣고 음량을 어림한다.
    pub fn guess(&mut self) {
        self.player.volume = Player::guess(&self.score);
    }

    /// 오실로스코프가 볼 파트. 없으면 끈다.
    pub fn watch(&mut self, part: Option<usize>) {
        self.player.watch(part.filter(|p| *p < self.score.parts.len()));
    }

    pub fn scope(&self, out: &mut Vec<f32>) {
        self.player.scope(out);
    }

    pub fn volume(&self) -> f32 {
        self.player.volume
    }

    fn step(&self) -> f64 {
        self.score.tick() * RATE as f64
    }

    pub fn play(&mut self, on: bool) {
        self.playing = on;
        if on {
            self.wake();
        } else {
            // 멈춤은 이어 가던 아르페지오도 멈춘다.
            for (part, a) in self.arps.iter_mut().enumerate() {
                if let Some(p) = a.as_mut().and_then(|a| a.stop()) {
                    self.player.lift(part, p);
                }
            }
        }
    }

    /// 이 틱으로 간다. `soon`이면 이번 마디가 끝날 때 간다.
    pub fn go(&mut self, tick: f64, soon: bool) {
        let to = (tick * self.step()) as i64;
        if soon && self.playing {
            self.jump = Some(to);
        } else {
            self.player.seek(to);
            if let Some(i) = self.idle.as_mut() {
                i.0 = self.player.frame();
            }
        }
    }

    /// 두 틱 사이를 돈다. 뒤가 앞보다 크지 않으면 되풀이를 끈다.
    pub fn cycle(&mut self, from: f64, to: f64) {
        let step = self.step();
        self.around = (to > from).then(|| ((from * step) as i64, (to * step) as i64));
    }

    pub fn grip(&mut self, part: i32, knob: usize, v: Option<f32>) {
        self.turn(part, knob, v);
        let Some(key) = (if part < 0 { MIX.get(knob).map(|m| m.0) } else { KNOBS.get(knob).copied() }) else { return };
        if !self.rec || part >= self.score.parts.len() as i32 {
            return;
        }
        let tick = self.tick();
        let mine = self.takes.iter().position(|t| t.part == part && t.knob == knob);
        let rested = self.rest.iter().position(|r| r.0 == part && r.1 == knob).map(|k| self.rest.swap_remove(k).2);
        match (v, mine) {
            (Some(v), Some(k)) => self.takes[k].push(tick, v),
            (Some(v), None) => {
                let of = (part >= 0).then_some(part as usize);
                let fresh = !self.score.moves.iter().any(|m| m.part == of && m.key == key && m.points.len() > 1);
                let mut t = Take::new(part, knob, key, tick, self.playing, !self.playing && fresh);
                t.push(tick, v);
                self.takes.push(t);
            }
            (None, Some(k)) => {
                let mut t = self.takes.swap_remove(k);
                // 이어서 온 자리면 지금 놓은 것이고, 자리가 튀었으면 튀기 전에 놓은 것이다.
                if tick >= t.now && tick < t.now + 60.0 {
                    t.now = tick;
                }
                self.keep(t, true);
            }
            (None, None) => {
                // 그 값이 아직 이어지고 있을 때만 놓는다.
                let of = (part >= 0).then_some(part as usize);
                let now = self.score.moves.iter().find(|m| m.part == of && m.key == key).and_then(|m| m.at(tick));
                if let (true, Some(v), Some(now)) = (self.playing, rested, now)
                    && (v - now).abs() <= 1e-3 * v.abs().max(1.0)
                {
                    let mut t = Take::new(part, knob, key, tick, true, false);
                    t.push(tick, v);
                    self.keep(t, true);
                }
            }
        }
    }

    /// 그 손잡이에 적힌 움직임을 모두 지우고 악보로 돌려준다.
    pub fn forget(&mut self, part: i32, knob: usize) {
        let Some(key) = (if part < 0 { MIX.get(knob).map(|m| m.0) } else { KNOBS.get(knob).copied() }) else { return };
        self.takes.retain(|t| t.part != part || t.knob != knob);
        self.rest.retain(|r| r.0 != part || r.1 != knob);
        self.turn(part, knob, None);
        let of = (part >= 0).then_some(part as usize);
        self.score.moves.retain(|m| m.part != of || m.key != key);
        self.player.moves(&self.score.moves);
        self.moved += 1;
    }

    /// 곡 처음부터 끝까지 이 값으로 둔다. 재생 중이어도 그 자리가 아니라 곡 전체에 적는다(믹서의 손잡이).
    pub fn fix(&mut self, part: usize, knob: usize, v: f32) {
        let Some(key) = KNOBS.get(knob).filter(|_| part < self.score.parts.len()) else { return };
        self.takes.retain(|t| t.part != part as i32 || t.knob != knob);
        self.rest.retain(|r| r.0 != part as i32 || r.1 != knob);
        self.score.moves.retain(|m| m.part != Some(part) || m.key != *key);
        self.score.moves.push(crate::moves::Move { part: Some(part), key: key.to_string(), points: vec![(0, Some(v))] });
        self.turn(part as i32, knob, None);
        self.player.moves(&self.score.moves);
        self.moved += 1;
    }

    fn keep(&mut self, t: Take, free: bool) {
        t.end(&mut self.score, free);
        self.player.moves(&self.score.moves);
        self.moved += 1;
    }

    /// 손잡이를 돌리면 악보에 적을까.
    pub fn record(&mut self, on: bool) {
        self.rec = on;
        self.rest.clear();
        while let (false, Some(t)) = (on, self.takes.pop()) {
            self.keep(t, false);
        }
    }

    pub fn moves(&self) -> String {
        self.score.moves_text()
    }

    /// 파트를 끄거나 켠다. 움직임으로 적지 않는다.
    pub fn hush(&mut self, part: usize, v: Option<f32>) {
        self.player.grip(part, "vol", v);
    }

    /// 돌리는 손들을 따라간다. 손이 0.5초 쉬면 뗀 것으로 보고, 곡의 자리가 튀면 거기서 끊어 새로 적는다.
    fn follow(&mut self) {
        let tick = self.tick();
        let step = BLOCK as f64 / self.step();
        for k in (0..self.takes.len()).rev() {
            let t = &mut self.takes[k];
            t.quiet += 1;
            let jumped = self.playing && (tick < t.now || tick > t.now + 4.0 * step);
            if !jumped && t.quiet < 188 {
                t.now = tick;
                continue;
            }
            let t = self.takes.swap_remove(k);
            let (part, knob, v, quiet) = (t.part, t.knob, t.value(), t.quiet);
            self.keep(t, false);
            if quiet < 188 {
                let key = if part < 0 { MIX[knob].0 } else { KNOBS[knob] };
                let mut n = Take::new(part, knob, key, tick, true, false);
                n.push(tick, v);
                n.quiet = quiet;
                self.takes.push(n);
            } else {
                self.turn(part, knob, None);
                self.rest.push((part, knob, v));
            }
        }
    }

    /// 적지 않고 돌린다. 곡을 넘길 때처럼 그 순간에만 뜻이 있는 손짓에 쓴다.
    pub fn turn(&mut self, part: i32, knob: usize, v: Option<f32>) {
        if part < 0 {
            if let Some((key, _)) = MIX.get(knob) {
                self.player.grip_mix(key, v);
            }
        } else if let Some(key) = KNOBS.get(knob) {
            self.player.grip(part as usize, key, v);
        }
    }

    /// 코드 하나를 바꾼다. `all`이면 이름이 같은 자리를 모두. 울리던 음은 두고 다음 음부터 새 코드다.
    pub fn swap(&mut self, i: usize, to: &str, all: bool) -> Result<(), String> {
        let to = parse_chord(to)?;
        let name = self.score.chords.get(i).ok_or("no chord there")?.name.clone();
        let which: Vec<usize> = (0..self.score.chords.len()).filter(|k| *k == i || (all && self.score.chords[*k].name == name)).collect();
        self.score.swap(&which, &to);
        for part in 0..self.score.parts.len() {
            if self.score.parts[part].patch.drum.is_none() {
                self.player.rewrite(&self.score, part);
            }
        }
        Ok(())
    }

    /// 이 자리에 어울리는 다른 코드(JSON): `[[느낌, 이름], …]`
    pub fn offers(&self, i: usize) -> String {
        let all: Vec<String> = self.score.offers(i).iter().map(|(mood, c)| format!("[{},{}]", text(mood), text(&c.name))).collect();
        format!("[{}]", all.join(","))
    }

    pub fn midi(&self) -> Vec<u8> {
        self.score.midi()
    }

    pub fn set_volume(&mut self, v: f32) {
        self.player.volume = v;
    }

    /// 다음 곡에 자리를 내준다. 울리던 음은 손을 떼고 여운만 남긴다.
    pub fn leave(&mut self) {
        let at = self.player.frame();
        self.player.rest(true, at);
        self.idle = Some((at, TAIL));
        self.playing = false;
    }

    /// 음을 하나 놓거나(`vel` > 0) 치운다.
    pub fn note(&mut self, part: usize, start: u32, dur: u32, pitch: i32, vel: f32) {
        self.score.put(part, start, dur, pitch, vel);
        self.player.rewrite(&self.score, part);
    }

    fn wake(&mut self) {
        if let Some((at, _)) = self.idle.take() {
            self.player.rest(false, at);
        }
    }

    /// 건반이나 패드를 누른다. 곡이 멈춰 있어도 울리고, 악보에는 남지 않는다.
    pub fn press(&mut self, part: usize, pitch: i32, vel: f32) {
        if !self.playing && self.idle.is_none() {
            let at = self.player.frame();
            self.player.rest(true, at);
            self.player.hush();
            self.idle = Some((at, TAIL));
        }
        let vel = vel.clamp(0.01, 1.0);
        let still = !self.arps.iter().flatten().any(|a| a.busy());
        match self.arps.get_mut(part) {
            Some(Some(a)) => {
                if still {
                    self.clock = 0.0;
                }
                a.press(pitch, vel);
            }
            _ => self.player.press(part, pitch, vel),
        }
    }

    pub fn lift(&mut self, part: usize, pitch: i32) {
        match self.arps.get_mut(part) {
            Some(Some(a)) => a.lift(pitch),
            _ => self.player.lift(part, pitch),
        }
    }

    /// 이 파트의 누른 음을 아르페지오로 펼친다. `None`이면 끈다.
    pub fn arp(&mut self, part: usize, way: Option<Way>) {
        let Some(a) = self.arps.get_mut(part) else { return };
        match (a.as_mut(), way) {
            (Some(a), Some(way)) => a.turn(way),
            (None, Some(way)) => *a = Some(Arp::new(way)),
            (_, None) => {
                if let Some(p) = a.take().and_then(|mut a| a.stop()) {
                    self.player.lift(part, p);
                }
            }
        }
    }

    fn unfold(&mut self) {
        let tick = if self.playing { self.tick() } else { self.clock };
        self.clock += BLOCK as f64 / self.step();
        let late = ((self.score.swing / 50.0 - 1.0) * crate::rhythm::TICKS as f64) as u32;
        for (part, a) in self.arps.iter_mut().enumerate() {
            let Some(a) = a.as_mut().filter(|a| a.busy()) else { continue };
            let (off, on) = a.at(tick, late, self.playing);
            if let Some(p) = off {
                self.player.lift(part, p);
            }
            if let Some((p, vel)) = on {
                self.player.press(part, p, vel);
            }
        }
    }

    /// 곡은 서 있고 누른 음만 울리는 블록.
    fn alone(&mut self, out: &mut [f32; 2 * BLOCK]) {
        let bar = crate::score::BAR as f64 * self.step();
        let from = self.player.frame();
        self.player.render(out);
        let now = self.player.frame();
        if (from as f64 / bar) as i64 != (now as f64 / bar) as i64 {
            self.player.wind(((from as f64 / bar).floor() * bar) as i64);
        }
        for f in out.chunks_exact_mut(2) {
            self.door = (self.door + 1.0 / 96.0).min(1.0);
            f[0] *= self.door;
            f[1] *= self.door;
        }
        let busy = self.player.touched() || self.arps.iter().flatten().any(|a| a.busy());
        if let Some(i) = self.idle.as_mut() {
            i.1 = if busy { TAIL } else { i.1 - 1 };
            if i.1 == 0 {
                self.wake();
                self.door = 0.0;
            }
        }
    }

    pub fn render(&mut self, out: &mut [f32; 2 * BLOCK]) {
        if !self.takes.is_empty() {
            self.follow();
        }
        self.unfold();
        if self.idle.is_some() {
            return self.alone(out);
        }
        if !self.playing && self.door <= 0.0 {
            self.player.still();
            out.fill(0.0);
            return;
        }
        let (was, step) = (self.player.frame(), self.step());
        self.player.render(out);
        let want = if self.playing { 1.0 } else { 0.0 };
        for f in out.chunks_exact_mut(2) {
            self.door += (want - self.door).clamp(-1.0 / 960.0, 1.0 / 960.0);
            f[0] *= self.door;
            f[1] *= self.door;
        }
        let now = self.player.frame();
        let bar = crate::score::BAR as f64 * step;
        if let Some(to) = self.jump {
            if (was as f64 / bar) as i64 != (now as f64 / bar) as i64 {
                self.jump = None;
                self.player.seek(to);
                return;
            }
        }
        if let Some((from, to)) = self.around {
            if was < to && now >= to {
                self.player.seek(from + now - to);
            }
        } else if self.player.finished() {
            self.player.seek(0);
        }
    }

    pub fn tick(&self) -> f64 {
        self.idle.map_or(self.player.frame(), |i| i.0) as f64 / self.step()
    }

    /// 화면이 읽는 수: 틱, `mix.` 값들, 그리고 파트마다 크기와 손잡이 값들.
    pub fn state(&self, out: &mut Vec<f32>) {
        out.clear();
        out.push(self.tick() as f32);
        out.push(if self.playing { 1.0 } else { 0.0 });
        out.extend(self.player.hands);
        for part in 0..self.score.parts.len() {
            out.push(self.player.loud(part));
            out.push(self.arps[part].as_ref().and_then(|a| a.ringing()).unwrap_or(-1) as f32);
            out.extend(KNOBS.iter().map(|k| self.player.value(part, k)));
        }
    }

    /// 누르기만 해도 어울리는 코드 여덟: 이 곡이 쓰는 것부터, 모자라면 같은 조에서 채운다.
    fn palette(&self) -> Vec<(Chord, Vec<i32>)> {
        let (tonic, minor) = self.score.key();
        let more: [(i32, &str); 8] = if minor {
            [(0, "m7"), (8, "maj7"), (10, ""), (3, ""), (5, "m7"), (7, "m7"), (3, "maj7"), (8, "add9")]
        } else {
            [(0, "add9"), (9, "m7"), (5, "maj7"), (7, ""), (2, "m7"), (4, "m7"), (0, "maj7"), (7, "sus4")]
        };
        let named = |(step, kind): &(i32, &str)| parse_chord(&format!("{}{kind}", pitch_name(60 + (tonic + step) % 12).trim_end_matches('4'))).ok();
        let mut out: Vec<(Chord, Vec<i32>)> = Vec::new();
        for c in self.score.chords.iter().cloned().chain(more.iter().filter_map(named)) {
            let same = |a: &Chord| a.bass == c.bass && a.tones.len() == c.tones.len() && a.tones.iter().all(|t| c.tones.contains(t));
            if out.len() < 8 && !out.iter().any(|x| same(&x.0)) {
                let notes = c.voicing(64, false, out.last().map_or(&[], |x| &x.1));
                out.push((c, notes));
            }
        }
        out
    }

    /// 화면이 그릴 곡의 모습(JSON).
    pub fn picture(&self) -> String {
        let s = &self.score;
        let list = |x: Vec<String>| format!("[{}]", x.join(","));
        let parts = s.parts.iter().map(|p| {
            let notes = p.notes.iter().map(|n| format!("[{},{},{},{:.2}]", n.start, n.dur, n.pitch, n.vel)).collect();
            format!(
                "{{\"name\":{},\"drum\":{},\"sound\":{},\"role\":{},\"layer\":{},\"hz\":{:.0},\"notes\":{}}}",
                text(&p.name),
                p.patch.drum.is_some(),
                text(&p.patch.preset),
                text(role(&p.name, &p.patch, &p.notes)),
                p.layer_of.map_or("null".to_string(), |k| k.to_string()),
                440.0 * exp2((p.notes.iter().map(|n| n.pitch).min().unwrap_or(60) - 69) as f32 / 12.0),
                list(notes),
            )
        });
        let sections = s.sections.iter().map(|x| format!("{{\"name\":{},\"start\":{},\"bars\":{}}}", text(&x.name), x.start, x.bars));
        let chords = s.chords.iter().map(|c| format!("[{},{},{}]", c.start, c.dur, text(&c.name)));
        let (tonic, minor) = self.score.key();
        let palette = self.palette();
        let palette = palette.iter().map(|(c, notes)| {
            format!("{{\"name\":{},\"notes\":{},\"bass\":{}}}", text(&c.name), list(notes.iter().map(|n| n.to_string()).collect()), 36 + c.bass.rem_euclid(12))
        });
        format!(
            "{{\"key\":{{\"tonic\":{tonic},\"minor\":{minor}}},\"palette\":{},\"title\":{},\"tempo\":{},\"bars\":{},\"bar\":{},\"swing\":{},\"knobs\":{},\"mix\":{},\"sections\":{},\"chords\":{},\"parts\":{}}}",
            list(palette.collect()),
            text(&s.title),
            s.tempo,
            s.bars,
            crate::score::BAR,
            s.swing,
            list(KNOBS.iter().map(|k| text(k)).collect()),
            list(MIX.iter().map(|k| text(k.0)).collect()),
            list(sections.collect()),
            list(chords.collect()),
            list(parts.collect()),
        )
    }
}

/// 악기 하나의 음색을 다른 견본으로 바꾼 글. 크기는 바꾸기 전과 같게 맞추고, 그 파트에 겹친 소리는 끈다.
pub fn revoice(src: &str, part: &str, preset: &str) -> Result<String, String> {
    let score = Score::parse(src)?;
    let k = score.parts.iter().position(|p| p.name == part).ok_or("no such part")?;
    let old = &score.parts[k].patch;
    if old.drum.is_some() != Patch::parse(preset)?.drum.is_some() {
        return Err("drums and pitched sounds cannot trade places".to_string());
    }
    let keep: String = [("front", old.front), ("give", old.give), ("duck", old.duck), ("pan", old.pan)].iter().filter(|x| x.1 != 0.0).map(|(n, v)| format!(" {n}={v}")).collect();
    let head = format!("voice {part}:");
    // 새 소리에는 옛 소리의 손잡이가 뜻이 없다. 음량과 자리만 남긴다.
    let turned = |l: &str| l.strip_prefix("move ").and_then(|l| l.split_once(':')).and_then(|(w, _)| w.split_once('.')).is_some_and(|(who, key)| who == part && !matches!(key, "vol" | "pan"));
    let rest: Vec<&str> = src.lines().filter(|l| !turned(l) && !l.starts_with(&head)).collect();
    let with = |gain: f64| format!("{}\n{head} {preset}{keep} gain={gain:.1}\n", rest.join("\n").trim_end());
    let which: Vec<bool> = (0..score.parts.len()).map(|i| i == k).collect();
    let loud = |s: &Score| Player::balance(s, &which)[k];
    let (was, now) = (loud(&score), loud(&Score::parse(&with(-10.0))?));
    Ok(with(if was > -80.0 && now > -80.0 { (was - now - 10.0).clamp(-45.0, 14.0) } else { -10.0 }))
}

/// 고를 수 있는 음색(JSON): `[[이름, 파형이나 "drum"], …]`
pub fn sounds() -> String {
    let all: Vec<String> = crate::patch::PRESETS.iter().map(|p| {
        let kind = Patch::parse(p.0).map(|q| if q.drum.is_some() { "drum".to_string() } else { format!("{:?}", q.osc).to_lowercase() }).unwrap_or_default();
        format!("[{},{}]", text(p.0), text(&kind))
    }).collect();
    format!("[{}]", all.join(","))
}

/// 방 안의 어느 기계에 앉힐 파트인가.
fn role(name: &str, p: &Patch, notes: &[Note]) -> &'static str {
    if let Some(kind) = p.drum {
        let kind = format!("{kind:?}").to_lowercase();
        return match kind.as_str() {
            "kick" | "thud" | "stomp" | "smack" | "bang" | "crunch" | "chipk" | "boom" => "kick",
            k if k.contains("snare") || k.contains("clap") || k.contains("rim") || k == "chips" || k == "crack" || k == "snap" => "snare",
            k if k.contains("hat") || k.contains("ride") || k.contains("shake") || k == "chiph" || k == "open" => "hat",
            k if k.contains("crash") || k.contains("rise") || k.contains("fall") || k.contains("noise") || k.contains("sweep") => "fx",
            _ => "perc",
        };
    }
    let has = |all: &[&str]| all.iter().any(|x| name.contains(x));
    let mean = notes.iter().map(|n| n.pitch as f32).sum::<f32>() / notes.len().max(1) as f32;
    if has(&["bass", "sub", "growl", "wob", "808", "reese"]) || mean < 47.0 {
        "bass"
    } else if has(&["lead", "voice", "sing", "mel", "hook", "anthem", "core", "sheen", "halo", "brass"]) {
        "lead"
    } else if has(&["arp", "acid", "pluck", "bell", "seq", "climb"]) {
        "arp"
    } else if has(&["pad", "string", "air", "warm", "choir"]) {
        "pad"
    } else {
        "chord"
    }
}

fn text(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 32 => out.push(' '),
            c => out.push(c),
        }
    }
    out + "\""
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "title a \"b\"\ninst a: supersaw rev=0\ninst k: smack live=0.6\n[x 1]\na: D4:8 A4:8\nk: x...x...x...x...\n[y 1]\na: F4:16\nk: x...x...x...x...\nplay x y";

    #[test]
    fn a_new_sound_keeps_its_loudness_and_shows_on_the_scope() {
        let src = crate::make::song("house", 1, &[]).unwrap();
        let new = revoice(&src, "bass", "acid").unwrap();
        let s = Score::parse(&new).unwrap();
        let k = s.parts.iter().position(|p| p.name == "bass").unwrap();
        assert_eq!(s.parts[k].patch.preset, "acid");
        let which: Vec<bool> = (0..s.parts.len()).map(|i| i == k).collect();
        let loud = |t: &str| Player::balance(&Score::parse(t).unwrap(), &which)[k];
        assert!((loud(&src) - loud(&new)).abs() < 1.0, "{} {}", loud(&src), loud(&new));
        assert!(revoice(&src, "bass", "kick").is_err());
        // 바꾼 소리와 템포는 가락을 다시 지어도, 링크로 줄였다 펴도 남는다.
        let new = format!("{new}tempo 111\n");
        let next = crate::make::again(&new, &[("melody".to_string(), 9)]).unwrap();
        let t = Score::parse(&next).unwrap();
        assert!(t.tempo == 111.0 && t.parts[k].patch.preset == "acid", "{}", t.tempo);
        assert_eq!(crate::make::whole(&crate::make::brief(&next).unwrap()).unwrap().trim_end(), next.trim_end());
        // 음색을 새로 지으라면 새 음색이다.
        assert!(!crate::make::again(&new, &[("sound".to_string(), 9)]).unwrap().contains("\nvoice "));
        let mut d = Deck::new(&new).unwrap();
        d.watch(Some(k));
        d.go(3840.0 * 8.0, false);
        d.play(true);
        let mut out = [0.0; 256];
        for _ in 0..200 {
            d.render(&mut out);
        }
        let mut seen = Vec::new();
        d.scope(&mut seen);
        assert!(seen.len() == crate::player::SCOPE && seen.iter().any(|x| x.abs() > 0.001));
    }

    #[test]
    fn a_loop_comes_back_and_a_jump_waits_for_the_bar() {
        let mut d = Deck::new(SRC).unwrap();
        let mut out = [0.0; 2 * BLOCK];
        d.play(true);
        d.cycle(0.0, 3840.0);
        let mut far = 0.0f64;
        for _ in 0..3000 {
            d.render(&mut out);
            far = far.max(d.tick());
        }
        assert!((3700.0..3860.0).contains(&far), "{far}");
        d.cycle(0.0, 0.0);
        d.go(0.0, false);
        d.render(&mut out);
        d.go(3840.0 + 1920.0, true);
        d.render(&mut out);
        assert!(d.tick() < 100.0);
        while d.tick() < 3700.0 || d.tick() < 3840.0 {
            d.render(&mut out);
        }
        assert!(d.tick() > 5700.0);
    }

    #[test]
    fn notes_come_and_go_while_playing() {
        let mut d = Deck::new(SRC).unwrap();
        let n = d.picture().matches(",0.").count() + d.picture().matches(",1.").count();
        d.note(1, 480, 240, 0, 0.9);
        d.note(0, 0, 0, 62, 0.0);
        let mut out = [0.0; 2 * BLOCK];
        d.play(true);
        for _ in 0..500 {
            d.render(&mut out);
            assert!(out.iter().all(|x| x.is_finite()));
        }
        assert!(n > 0 && !d.picture().contains("[0,1920,62"), "{}", d.picture());
        assert!(d.picture().contains("[480,240,0"));
    }

    #[test]
    fn a_key_sounds_while_the_song_stands_still() {
        let mut d = Deck::new(SRC).unwrap();
        let tone = (0..d.score.parts.len()).find(|p| d.score.parts[*p].patch.drum.is_none()).unwrap();
        d.go(960.0, false);
        let (at, before) = (d.tick(), d.picture());
        let mut out = [0.0; 2 * BLOCK];
        let mut peak = |d: &mut Deck, n: usize| {
            let mut most = 0.0f32;
            for _ in 0..n {
                d.render(&mut out);
                assert!(out.iter().all(|x| x.is_finite()));
                most = out.iter().fold(most, |m, x| m.max(x.abs()));
            }
            most
        };
        assert_eq!(peak(&mut d, 20), 0.0);
        d.press(tone, 60, 0.9);
        assert!(peak(&mut d, 1200) > 0.001);
        assert_eq!((d.tick(), d.picture()), (at, before));
        d.lift(tone, 60);
        peak(&mut d, 12_000);
        assert_eq!(peak(&mut d, 20), 0.0);
        d.press(tone, 64, 0.9);
        d.play(true);
        assert_eq!(d.tick(), at);
        peak(&mut d, 10);
        assert!(d.tick() > at);
    }

    #[test]
    fn an_arpeggio_runs_over_a_standing_song() {
        let mut d = Deck::new(SRC).unwrap();
        d.arp(0, Some(Way { order: crate::arp::Order::Up, every: 240, octaves: 2, gate: 0.6, hold: true }));
        let mut out = [0.0; 2 * BLOCK];
        for p in [60, 64, 67] {
            d.press(0, p, 0.8);
            d.lift(0, p);
        }
        // 떼면 화음이 바뀌므로 마지막 음만 두 옥타브로 뛴다.
        let mut seen = Vec::new();
        let mut state = Vec::new();
        for _ in 0..400 {
            d.render(&mut out);
            assert!(out.iter().all(|x| x.is_finite()));
            d.state(&mut state);
            let r = state[2 + crate::score::MIX.len() + 1];
            if r >= 0.0 && seen.last() != Some(&r) {
                seen.push(r);
            }
        }
        assert!(seen.starts_with(&[67.0, 79.0, 67.0]), "{seen:?}");
        d.play(true);
        d.play(false);
        for _ in 0..40 {
            d.render(&mut out);
        }
        assert!(out.iter().all(|x| *x == 0.0));
    }

    #[test]
    fn the_palette_has_eight_different_chords_in_the_key() {
        let d = Deck::new("inst a: supersaw\n[x 4]\nchords: Am7 | Fmaj7 | C | G\na: *:16 | % | % | %\nplay x").unwrap();
        assert_eq!(d.score.key(), (9, true));
        let p = d.palette();
        assert_eq!(p.len(), 8);
        assert_eq!(p[..4].iter().map(|x| x.0.name.as_str()).collect::<Vec<_>>(), ["Am7", "Fmaj7", "C", "G"]);
        assert!(p.iter().all(|x| x.0.tones.iter().all(|t| crate::swap::MAJOR.contains(t)) && x.1.len() >= 3));
    }

    #[test]
    fn stopping_is_smooth_and_then_silent() {
        let mut d = Deck::new(SRC).unwrap();
        let mut out = [0.0; 2 * BLOCK];
        d.play(true);
        for _ in 0..100 {
            d.render(&mut out);
        }
        d.play(false);
        for _ in 0..10 {
            d.render(&mut out);
        }
        assert!(out.iter().all(|x| *x == 0.0));
    }

    /// 손잡이를 쥔 채 오래 가만히 있다가 놓아도, 놓은 자리에서 악보로 돌아간다.
    #[test]
    fn a_resting_hand_can_still_let_go() {
        let mut d = Deck::new(SRC).unwrap();
        let lp = MIX.iter().position(|m| m.0 == "lp").unwrap();
        let mut out = [0.0; 2 * BLOCK];
        d.record(true);
        d.play(true);
        d.grip(-1, lp, Some(900.0));
        for _ in 0..600 {
            d.render(&mut out);
        }
        let at = d.tick();
        d.grip(-1, lp, None);
        let m = d.score.moves[0].clone();
        assert_eq!(m.at(at - 40.0), Some(900.0));
        assert_eq!(m.at(at + 40.0), None);
        // 놓은 뒤에 또 놓아도, 손잡이를 쥐지 않고 놓아도 적을 것이 없다.
        d.grip(-1, lp, None);
        assert_eq!(d.score.moves[0], m);
    }

    #[test]
    fn what_a_hand_does_comes_back() {
        let src = "tempo 120\ninst a: supersaw\ninst b: kick\n[x 6]\nchords: C | % | % | % | % | %\na: C4:16 | % | % | % | % | %\nb: x...x...x...x... | % | % | % | % | %\nplay x\n";
        let mut d = Deck::new(src).unwrap();
        let mut out = [0.0f32; 2 * BLOCK];
        let lp = KNOBS.iter().position(|k| *k == "lp").unwrap();
        // 멈춘 채 고른 값은 곡 전체에 걸린다.
        d.record(true);
        d.grip(0, 1, Some(-0.5));
        for _ in 0..200 {
            d.render(&mut out);
        }
        assert_eq!(d.moves(), "move a.pan: 1.1=-0.5\n");
        assert_eq!(d.player.value(0, "pan"), -0.5);
        d.play(true);
        let bar = crate::score::BAR as f64;
        let mut heard = Vec::new();
        while d.tick() < 5.0 * bar {
            let t = d.tick() / bar;
            if (1.0..2.0).contains(&t) {
                d.grip(0, lp, Some(300.0 * (1.0 + 9.0 * (t - 1.0)) as f32));
                d.grip(-1, 0, Some(8000.0 - 4000.0 * (t - 1.0) as f32));
            } else if t >= 2.0 && heard.len() % 2 == 0 && t < 2.004 {
                d.grip(-1, 0, None);
            }
            d.render(&mut out);
            heard.push((t, d.player.value(0, "lp"), d.player.hands[0]));
        }
        let text = d.moves();
        assert!(text.contains("move a.lp: 2.1=") && text.contains("move mix.lp: 2.1=8000") && text.contains(" 3.1=-"), "{text}");
        assert!(text.len() < 400, "{text}");
        // 같은 글로 새로 연 곡이 같은 자리에서 같은 값을 낸다.
        let mut b = Deck::new(&format!("{src}{text}")).unwrap();
        b.play(true);
        let mut k = 0;
        while b.tick() < 5.0 * bar {
            b.render(&mut out);
            let (t, x, y) = heard[k];
            let near = |a: f32, b: f32| (a - b).abs() <= 1.0 + 0.04 * a.abs().max(b.abs());
            if (t - 1.0).abs() > 0.01 && (t - 2.0).abs() > 0.01 {
                assert!(near(x, b.player.value(0, "lp")) && near(y, b.player.hands[0]), "{t}: {x} {} / {y} {}", b.player.value(0, "lp"), b.player.hands[0]);
            }
            k += 1;
        }
        // 놓기만 해서는 지워지지 않는다. 끈 파트는 적히지 않는다.
        b.record(true);
        b.grip(0, lp, None);
        assert!(b.moves().contains("a.lp"));
        b.forget(0, lp);
        b.hush(0, Some(-60.0));
        assert!(!b.moves().contains("a.lp") && !b.moves().contains("vol"));
        // 재생 중에 고정해도 곡 전체에 하나로 적히고, 다시 연 곡에서 그 값이다.
        b.hush(0, None);
        b.fix(0, 0, -9.0);
        b.fix(0, 0, -6.0);
        assert!(b.moves().contains("move a.vol: 1.1=-6\n") && b.moves().matches("a.vol").count() == 1, "{}", b.moves());
        let mut c = Deck::new(&format!("{src}{}", b.moves())).unwrap();
        c.play(true);
        for _ in 0..4 {
            b.render(&mut out);
            c.render(&mut out);
        }
        assert_eq!((b.player.value(0, "vol"), c.player.value(0, "vol")), (-6.0, -6.0));
    }

    #[test]
    fn a_drum_rolls_over_a_standing_song() {
        let src = "tempo 120\ninst k: hat\n[x 1]\nk: x...............\nplay x\n";
        let mut d = Deck::new(src).unwrap();
        d.arp(0, Some(Way { order: crate::arp::Order::Up, every: 240, octaves: 1, gate: 0.5, hold: false }));
        d.press(0, 36, 1.0);
        let mut out = [0.0f32; 2 * BLOCK];
        // 120 BPM에서 1초는 여덟 칸. 칸마다 다시 치면 여덟 번 솟는다.
        let mut rises = 0;
        let mut was = 0.0f32;
        for _ in 0..375 {
            d.render(&mut out);
            let now = out.iter().fold(0.0f32, |a, x| a.max(x.abs()));
            if now > 0.02 && now > 3.0 * was {
                rises += 1;
            }
            was = now;
        }
        assert!((7..=9).contains(&rises), "{rises}");
        d.lift(0, 36);
        for _ in 0..750 {
            d.render(&mut out);
        }
        assert!(out.iter().all(|x| x.abs() < 0.01));
    }
}
