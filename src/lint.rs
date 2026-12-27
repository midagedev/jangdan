//! 점검. 소리를 못 듣는 작곡가(에이전트)에게 악보의 문제와 음량을 글로 알려 준다.

use crate::harmony::{Sound, clashes, shared};
use crate::loud::Meter;
use crate::math::power_db;
use crate::player::Player;
use crate::rhythm::TICKS;
use crate::score::{BAR, Note, Score, at};
use crate::theory::pitch_name;
use crate::BLOCK;

pub struct Finding {
    /// 고쳐야 하면 참, 살펴볼 것이면 거짓.
    pub wrong: bool,
    pub pos: u32,
    pub text: String,
}

struct Heard<'a> {
    part: &'a str,
    note: &'a Note,
    pitch: i32,
}

impl Heard<'_> {
    fn sound(&self) -> Sound {
        sound(self.note, self.pitch)
    }
}

pub(crate) fn sound(n: &Note, pitch: i32) -> Sound {
    Sound { pitch: pitch.max(0) as u32, start: n.start, end: n.start + n.dur }
}

fn pair(a: &Heard, b: &Heard) -> String {
    format!("{} {} + {} {}", a.part, pitch_name(a.pitch), b.part, pitch_name(b.pitch))
}

/// 틱을 16분음표 수로.
fn cells(ticks: u32) -> f64 {
    ticks as f64 / TICKS as f64
}

/// 당김음의 비율: 박 사이에서 치고 다음 박은 비운 음. 친 자리로 세고, 여덟 번이 안 되면 없다.
fn pushed(notes: &[Note], from: u32, to: u32) -> Option<f64> {
    let beat = 4 * TICKS;
    let mut at: Vec<u32> = notes.iter().map(|n| n.start).filter(|s| *s >= from && *s < to).collect();
    at.sort();
    at.dedup();
    if at.len() < 8 {
        return None;
    }
    // 구간의 끝에서는 처음으로 돌아가 다음 박을 본다(되풀이해서 도는 음악이다).
    let next = |s: u32| match (s / beat + 1) * beat {
        n if n >= to => from,
        n => n,
    };
    let off = at.iter().filter(|s| *s % beat != 0 && at.binary_search(&next(**s)).is_err()).count();
    Some(off as f64 / at.len() as f64)
}

/// 악보만 보고 찾는다.
pub fn notes(score: &Score) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut heard: Vec<Heard> = Vec::new();
    for part in &score.parts {
        // 겹친 음색은 원래 파트와 같은 음이다.
        if part.patch.drum.is_some() || part.layer_of.is_some() {
            continue;
        }
        let shift = 12 * part.patch.oct as i32;
        for note in &part.notes {
            heard.push(Heard { part: &part.name, note, pitch: note.pitch + shift });
        }
    }
    heard.sort_by(|a, b| a.note.start.cmp(&b.note.start));
    for h in &heard {
        let (n, name) = (h.note, pitch_name(h.pitch));
        if h.pitch < 26 || h.pitch > 103 {
            out.push(Finding { wrong: true, pos: n.start, text: format!("{} {name}: 음역 밖(D1~G7)", h.part) });
        }
        // 음이 걸친 코드마다 본다. 코드가 바뀌었는데 남아 있는 음도 부딪친다.
        for c in &score.chords {
            let both = (n.start + n.dur).min(c.start + c.dur).saturating_sub(n.start.max(c.start));
            if both < 2 * TICKS || c.has(h.pitch) {
                continue;
            }
            let rub = c.tones.iter().any(|t| (h.pitch - t).rem_euclid(12) == 1);
            let long = both >= 4 * TICKS;
            if rub && long {
                out.push(Finding {
                    wrong: true,
                    pos: n.start.max(c.start),
                    text: format!("{} {name}: {} 위에서 코드 음과 반음으로 부딪친 채 {}칸 머묾", h.part, c.name, cells(both)),
                });
            } else if rub || long {
                out.push(Finding {
                    wrong: false,
                    pos: n.start.max(c.start),
                    text: format!("{} {name}: {} 밖의 음 ({}칸)", h.part, c.name, cells(both)),
                });
            }
        }
    }
    // 부딪치는 쌍을 하나도 빠뜨리지 않는다는 것은 `harmony::clashes`의 계약이고 증명되어 있다.
    let sounds: Vec<Sound> = heard.iter().map(Heard::sound).collect();
    for (i, j) in clashes(&sounds, 2 * TICKS) {
        let (a, b, both) = (&heard[i], &heard[j], shared(sounds[i], sounds[j]));
        let wide = a.pitch.abs_diff(b.pitch) == 13;
        out.push(Finding {
            wrong: wide || both >= 4 * TICKS,
            pos: b.note.start,
            text: format!("{}: 반음 충돌 {}칸", pair(a, b), cells(both)),
        });
    }
    for (i, a) in heard.iter().enumerate() {
        for (j, b) in heard.iter().enumerate().skip(i + 1) {
            if b.note.start >= a.note.start + a.note.dur {
                break;
            }
            let gap = a.pitch.abs_diff(b.pitch);
            if shared(sounds[i], sounds[j]) >= 2 * TICKS && a.pitch.max(b.pitch) < 50 && gap > 0 && gap < 7 {
                out.push(Finding { wrong: false, pos: b.note.start, text: format!("{}: 낮은 곳에서 붙어 뭉침", pair(a, b)) });
            }
        }
    }
    for c in &score.chords {
        // 코드가 바뀌는 순간 가장 낮은 음이 코드 음이어야 화음이 선다.
        let low = heard.iter().filter(|h| h.note.start == c.start).min_by_key(|h| h.pitch);
        if let Some(h) = low {
            if h.pitch < 55 && !c.has(h.pitch) {
                out.push(Finding { wrong: true, pos: c.start, text: format!("{} {}: {}의 첫 베이스가 코드 밖", h.part, pitch_name(h.pitch), c.name) });
            }
        }
    }
    out.sort_by(|a, b| b.wrong.cmp(&a.wrong).then(a.pos.cmp(&b.pos)));
    out
}

fn padded(s: &str, width: usize) -> String {
    let mut w = 0;
    for c in s.chars() {
        w += if (c as u32) < 0x1100 { 1 } else { 2 };
    }
    let mut out = s.to_string();
    while w < width {
        out.push(' ');
        w += 1;
    }
    out
}

fn tenth(x: f64) -> String {
    if x < -90.0 { "·".to_string() } else { format!("{:.1}", x) }
}

/// 악보 점검과 음량표를 묶은 글. 둘째 값은 고칠 것의 수.
pub fn report(score: &Score) -> (String, usize) {
    let mut out = String::new();
    let seconds = score.bars as f64 * BAR as f64 * score.tick();
    out.push_str(&format!("{} · {} BPM · {}마디 · {:.1}초\n", score.title, score.tempo, score.bars, seconds));
    let found = notes(score);
    let wrong = found.iter().filter(|f| f.wrong).count();
    out.push_str(&format!("\n고칠 것 {wrong} · 살펴볼 것 {}\n", found.len() - wrong));
    for f in found.iter().take(40) {
        out.push_str(&format!("  {} {}  {}\n", if f.wrong { "✗" } else { "·" }, at(f.pos), f.text));
    }
    if found.len() > 40 {
        out.push_str(&format!("  … {}개 더\n", found.len() - 40));
    }

    let mut p = Player::new(score);
    p.volume = Player::level(score, None);
    p.meter();
    let mut whole = Meter::new();
    let mut buf = [0.0; 2 * BLOCK];
    while !p.finished() {
        p.render(&mut buf);
        whole.feed(&buf);
    }
    let bar = BAR as f64 * score.tick();
    // 파트의 음량은 리미터 앞에서 재므로 같은 배율을 더해 견준다.
    let lift = power_db((p.volume as f64) * (p.volume as f64));
    let mut row = |name: &str, m: &Meter, lift: f64, tail: String| {
        out.push_str(&padded(name, 12));
        for s in &score.sections {
            let v = m.between(s.start as f64 * bar, (s.start + s.bars) as f64 * bar);
            out.push_str(&format!("{:>9}", tenth(if v < -90.0 { v } else { v + lift })));
        }
        out.push_str(&format!("{tail}\n"));
    };
    let mut head = padded("\n음량(LUFS)", 13);
    for s in &score.sections {
        head.push_str(&format!("{:>9}", s.name));
    }
    head.push_str("   최대 동시음\n");
    let mut table = String::new();
    std::mem::swap(&mut table, &mut head);
    // 표의 머리를 먼저 넣으려고 줄을 모은 뒤 합친다.
    row("전체", &whole, 0.0, String::new());
    for (i, part) in score.parts.iter().enumerate() {
        if let Some(m) = p.meter_of(i) {
            row(&part.name, m, lift, format!("{:>7}", p.most_voices(i)));
        }
    }
    let cut = out.find("전체").unwrap_or(out.len());
    out.insert_str(cut, &table);
    let mut table = padded("\n당김/첫박/셋째박(%)", 21);
    for s in &score.sections {
        table.push_str(&format!("{:>11}", s.name));
    }
    table.push('\n');
    for part in &score.parts {
        if part.layer_of.is_some() {
            continue;
        }
        table.push_str(&padded(&part.name, 20));
        for s in &score.sections {
            let (from, to) = (s.start as u32 * BAR, (s.start + s.bars) as u32 * BAR);
            let v = pushed(&part.notes, from, to).map(|v| format!("{:.0}", 100.0 * v));
            // 뒤의 두 수는 첫 박과 셋째 박을 친 마디의 비율. 여기가 비면 박의 기둥이 흐려진다.
            let on = |at: u32| (0..s.bars as u32).filter(|b| part.notes.iter().any(|n| n.start == from + b * BAR + at)).count() * 100 / s.bars;
            let cell = v.map_or("·".to_string(), |v| format!("{v}/{}/{}", on(0), on(BAR / 2)));
            table.push_str(&format!("{cell:>11}"));
        }
        table.push('\n');
    }
    out.push_str(&table);
    let deep = power_db((p.deepest() as f64) * (p.deepest() as f64));
    out.push_str(&format!("\n전체 {:.1} LUFS (목표 {}) · 리미터가 가장 눌린 때 {:.1} dB\n", whole.integrated(), score.loudness, deep));
    if deep < -6.0 {
        out.push_str("  · 리미터가 많이 눌립니다. 큰 파트를 줄이거나 loudness를 낮추세요.\n");
    }
    (out, wrong)
}

/// 곡 전체를 소리로 만든다.
pub fn render(score: &Score, on: Option<&[bool]>) -> Vec<f32> {
    render_at(score, on, Player::level(score, None))
}

/// 음량을 이미 알 때.
pub fn render_at(score: &Score, on: Option<&[bool]>, volume: f32) -> Vec<f32> {
    let mut p = Player::new(score);
    p.volume = volume;
    if let Some(on) = on {
        p.solo(on);
    }
    let mut out = Vec::new();
    let mut buf = [0.0; 2 * BLOCK];
    while !p.finished() {
        p.render(&mut buf);
        out.extend_from_slice(&buf);
    }
    // 영상에 맞춘 곡은 그 초에 정확히 끝난다. 마지막 울림을 1.2초에 걸쳐 거둔다.
    if let Some((_, seconds)) = score.fitted {
        let (n, tail) = ((seconds * 48000.0).round() as usize, 57600);
        out.resize(2 * n, 0.0);
        for i in 0..tail.min(n) {
            let x = i as f32 / tail as f32;
            let g = x * x * (3.0 - 2.0 * x);
            let k = n - 1 - i;
            out[2 * k] *= g;
            out[2 * k + 1] *= g;
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrong(body: &str) -> usize {
        let s = Score::parse(&format!("inst a: lead\ninst b: bass\n[x 1]\nchords: C\n{body}\nplay x")).unwrap();
        notes(&s).iter().filter(|f| f.wrong).count()
    }

    #[test]
    fn finds_what_clashes_and_leaves_the_rest() {
        assert_eq!(wrong("a: E5:4 D5:2 C5:2 G5:8\nb: C2:16"), 0);
        assert_eq!(wrong("a: F5:8 E5:8"), 1); // C의 E와 반음
        assert_eq!(wrong("a: C5:16\nb: B3:8 C2:8"), 1); // C5와 13반음
        assert_eq!(wrong("a: C5:16\nb: D2:16"), 1);
    }

    #[test]
    fn counts_what_is_pushed() {
        let of = |bar: &str| {
            let s = Score::parse(&format!("inst a: lead\n[x 4]\na: {bar} | % | % | %\nplay x")).unwrap();
            pushed(&s.parts[0].notes, 0, 4 * BAR)
        };
        assert_eq!(of("D5:4 D5:4 D5:4 D5:4"), Some(0.0));
        assert_eq!(of("D5:2 D5:2 D5:2 D5:2 D5:2 D5:2 D5:2 D5:2"), Some(0.0)); // 다음 박을 치면 당김이 아니다
        assert_eq!(of("-:2 D5:4 D5:4 D5:4 D5:2"), Some(1.0));
        assert_eq!(of("D5:16"), None);
    }

    #[test]
    fn plays_at_the_loudness_asked_for() {
        let src = "tempo 150\nloudness -16\ninst a: supersaw\ninst k: kick\n[x 4]\nchords: C | F | G | C\na: *:16 | % | % | %\nk: x...x...x...x... | % | % | %\nplay x";
        let s = Score::parse(src).unwrap();
        let out = render(&s, None);
        let mut m = Meter::new();
        m.feed(&out[..(s.bars as f64 * BAR as f64 * s.tick() * 96000.0) as usize]);
        assert!((m.integrated() + 16.0).abs() < 0.7, "{}", m.integrated());
        assert!(out.iter().all(|x| x.abs() <= 0.8801));
        assert_eq!(out, render(&s, None));
    }
}
