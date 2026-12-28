//! jd: 악보를 점검하고 WAV로 만든다.

use jangdan_seq::loud::Meter;
use jangdan_seq::math::gain;
use jangdan_seq::patch::{PARAMS, PRESETS};
use jangdan_seq::score::Score;
use jangdan_seq::{lint, make, wav};

const HELP: &str = "jd make GENRE SEED out.jd [BRANCH=SEED ...]      write a song
    genres:   electronica twostep house techno synthwave futurebass dubstep trance vocaloid chiptune dnb trap lofi ambient
    branches: harmony rhythm melody form sound direct
jd again in.jd out.jd BRANCH=SEED ...            rewrite only those branches; the rest and all edits stay
jd fit in.jd out.jd SECONDS [drop=SECONDS] [bed] cut or stretch it to a video; bed = no tune, for under a voice
                                                 drop=10,24 drops twice: the last one is the big one
jd show song.jd                                  sections with bar numbers, chords, and where each part plays
jd chords song.jd CHORD [part,part]              chords that could replace CHORD, and which clash with those parts
jd check song.jd                                 report on harmony and levels (exit code 1: something to fix)
jd render song.jd out.wav [part,part]            render the song, or only those parts
jd midi song.jd out.mid [part,part]              export MIDI
jd levels song.jd                                loudness of each part before the master
jd patches                                       all sounds and settings
jd audition out.wav                              every sound, one after another
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("jd: {e}");
            std::process::exit(2);
        }
    }
}

fn load(path: &str) -> Result<Score, String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Score::parse(&src).map_err(|e| format!("{path} {e}"))
}

fn save(path: &str, frames: &[f32]) -> Result<(), String> {
    std::fs::write(path, wav::encode(frames)).map_err(|e| format!("{path}: {e}"))
}

fn run(args: &[String]) -> Result<i32, String> {
    let words: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    match words.as_slice() {
        ["check", path] => {
            let (text, wrong) = lint::report(&load(path)?);
            print!("{text}");
            Ok(if wrong > 0 { 1 } else { 0 })
        }
        ["render", path, out] => {
            save(out, &lint::render(&load(path)?, None))?;
            Ok(0)
        }
        ["render", path, out, parts] => {
            let score = load(path)?;
            let on = chosen(&score, parts)?;
            save(out, &lint::render(&score, Some(&on)))?;
            Ok(0)
        }
        ["make", genre, seed, out, knobs @ ..] => {
            let whole = |s: &str| s.parse::<u32>().map_err(|_| format!("씨앗은 0 이상의 정수: {s:?}"));
            let mut turned = Vec::new();
            for k in knobs {
                let (key, v) = k.split_once('=').ok_or_else(|| format!("갈래=씨앗: {k:?}"))?;
                turned.push((key.to_string(), whole(v)?));
            }
            let text = make::song(genre, whole(seed)?, &turned)?;
            std::fs::write(out, text).map_err(|e| format!("{out}: {e}"))?;
            Ok(0)
        }
        ["again", from, out, change @ ..] => {
            let old = std::fs::read_to_string(from).map_err(|e| format!("{from}: {e}"))?;
            let mut turned = Vec::new();
            for k in change {
                let (key, v) = k.split_once('=').ok_or_else(|| format!("갈래=씨앗: {k:?}"))?;
                turned.push((key.to_string(), v.parse::<u32>().map_err(|_| format!("씨앗은 0 이상의 정수: {v:?}"))?));
            }
            let text = make::again(&old, &turned)?;
            std::fs::write(out, text).map_err(|e| format!("{out}: {e}"))?;
            Ok(0)
        }
        ["fit", from, out, want @ ..] => {
            let old = std::fs::read_to_string(from).map_err(|e| format!("{from}: {e}"))?;
            let kept: Vec<&str> = old.lines().filter(|l| !l.starts_with("fit ")).collect();
            let text = format!("{}\nfit {}\n", kept.join("\n").trim_end(), want.join(" "));
            let (before, s) = (Score::parse(&kept.join("\n")).map_err(|e| format!("{from} {e}"))?, Score::parse(&text)?);
            std::fs::write(out, text).map_err(|e| format!("{out}: {e}"))?;
            if let Some((_, end)) = s.fitted {
                let drops: Vec<String> = s.drops.iter().map(|d| format!("{d:.2} s")).collect();
                println!("drops at {}, ends at {end:.2} s, {:.1} BPM (was {:.1})", drops.join(" and "), s.tempo, before.tempo);
            }
            Ok(0)
        }
        ["midi", path, out] => {
            std::fs::write(out, load(path)?.midi()).map_err(|e| format!("{out}: {e}"))?;
            Ok(0)
        }
        ["midi", path, out, parts] => {
            let mut score = load(path)?;
            let on = chosen(&score, parts)?;
            score.parts.iter_mut().zip(on).filter(|x| !x.1).for_each(|x| x.0.notes.clear());
            std::fs::write(out, score.midi()).map_err(|e| format!("{out}: {e}"))?;
            Ok(0)
        }
        ["chords", path, name] => chords(path, name, ""),
        ["chords", path, name, keep] => chords(path, name, keep),
        ["show", path] => {
            print!("{}", show(&load(path)?));
            Ok(0)
        }
        ["levels", path] => {
            let score = load(path)?;
            for (p, l) in score.parts.iter().zip(make::levels(&score)) {
                println!("{:<10} {l:.1}", p.name);
            }
            Ok(0)
        }
        ["audition", out] => audition(out),
        ["patches"] => {
            for p in PRESETS {
                println!("{:<10} {}\n           {}", p.0, p.2, p.1);
            }
            println!("\n설정:");
            for p in PARAMS {
                println!("  {:<7} {}", p.0, p.1);
            }
            Ok(0)
        }
        _ => {
            print!("{HELP}");
            Ok(2)
        }
    }
}

/// `render`와 `midi`에 적은 파트들.
fn chosen(score: &Score, names: &str) -> Result<Vec<bool>, String> {
    let mut on = vec![false; score.parts.len()];
    for name in names.split(',') {
        let i = score.parts.iter().position(|p| p.name == name).ok_or_else(|| format!("no part {name:?}"))?;
        on[i] = true;
    }
    Ok(on)
}

/// 그 코드 대신 쓸 만한 코드를 느낌과 함께. `keep`의 파트를 그대로 두었을 때 새로 생기는 '고칠 것'의 수를 붙인다.
fn chords(path: &str, name: &str, keep: &str) -> Result<i32, String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let score = load(path)?;
    let i = score.chords.iter().position(|c| c.name == name).ok_or_else(|| format!("no chord {name:?} in this song"))?;
    let wrong = |s: &Score| lint::notes(s).iter().filter(|f| f.wrong).count();
    let before = wrong(&score);
    let tail = if keep.is_empty() { String::new() } else { format!(" keep {}", keep.replace(',', " ")) };
    for (mood, c) in score.offers(i) {
        let line = format!("swap {name}: {}{tail}", c.name);
        let after = wrong(&Score::parse(&format!("{}\n{line}\n", src.trim_end()))?);
        let worse = after.saturating_sub(before);
        println!("{mood:<9} {line:<44} {}", if worse == 0 { "fits".to_string() } else { format!("{worse} clashes") });
    }
    Ok(0)
}

/// 곡의 지도: 구간의 마디 번호와 코드, 파트마다 어느 구간에서 몇 번 치는가.
fn show(score: &Score) -> String {
    const BAR: u32 = 3840;
    let bars = score.sections.last().map_or(0, |s| s.start + s.bars);
    let mut out = format!("{}, {} BPM, {bars} bars\n\nsection            bars      chords\n", score.title, score.tempo);
    for s in &score.sections {
        let (a, b) = (s.start as u32 * BAR, (s.start + s.bars) as u32 * BAR);
        let names: Vec<&str> = score.chords.iter().filter(|c| c.start >= a && c.start < b).map(|c| c.name.as_str()).collect();
        out += &format!("{:<18} {:<9} {}\n", s.name, format!("{}-{}", s.start + 1, s.start + s.bars), names.join(" "));
    }
    out += "\npart       kind   notes per section, in the order above\n";
    for p in &score.parts {
        let kind = if p.patch.drum.is_some() { "drum" } else if p.layer_of.is_some() { "layer" } else { "notes" };
        let hits: Vec<String> = score.sections.iter().map(|s| {
            let (a, b) = (s.start as u32 * BAR, (s.start + s.bars) as u32 * BAR);
            let n = p.notes.iter().filter(|n| n.start >= a && n.start < b).count();
            if n == 0 { "-".to_string() } else { n.to_string() }
        }).collect();
        out += &format!("{:<10} {kind:<6} {}\n", p.name, hits.join(" "));
    }
    out
}

fn audition(path: &str) -> Result<i32, String> {
    let mut all: Vec<f32> = Vec::new();
    for p in PRESETS {
        let drum = jangdan_seq::patch::Patch::parse(p.0)?.drum.is_some();
        let low = p.0 == "bass" || p.0 == "slap";
        let bars = if p.0 == "riser" || p.0 == "crash" {
            "x: X............... | -".to_string()
        } else if drum {
            "x: x...x...x...x... | X..ox.x.x.x.xxxx".to_string()
        } else if low {
            "x: D2:3 D2:1 D3:2 D2:2 F#2:2 A2:2 D3:4 | G1:4 A1:4 D2:8".to_string()
        } else {
            "x: D5:2 E5:2 F#5:2 A5:2 B5:4 A5:4 | [D4 F#4 A4 C#5]:16".to_string()
        };
        let src = format!("tempo 124\ninst x: {}\n[s 2]\n{bars}\nplay s", p.0);
        let mut one = lint::render(&Score::parse(&src)?, None);
        // 짧고 성긴 소리는 전체 음량이 들쭉날쭉해 다시 한 번 맞춘다.
        let mut m = Meter::new();
        m.feed(&one);
        let g = gain((-17.0 - m.integrated()).clamp(-24.0, 12.0) as f32);
        for x in one.iter_mut() {
            *x = (*x * g).clamp(-0.9, 0.9);
        }
        println!("{:>5.1}초  {:<10} {}", all.len() as f32 / 96000.0, p.0, p.2);
        let keep = one.len().min((96000.0 * 4.6) as usize);
        all.extend_from_slice(&one[..keep]);
    }
    save(path, &all)?;
    Ok(0)
}
