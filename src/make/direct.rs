//! 디렉터: 장르가 쓴 구간들을 재료로 삼아 곡을 연출한다.
//!
//! 1. 장르가 적은 차례는 지킨다. 빌드 뒤에는 드롭이 오고, 들어온 층은 까닭 없이 사라지지 않는다.
//!    (토막을 마음대로 섞어 보았더니 예전 구성에 0 대 11로 졌다. 모두 인과가 깨졌다는 평이었다.)
//! 2. 산이 하나뿐인 곡은 쉼과 정점을 한 번 더 돌고, 두 번째에는 층을 더한다.
//! 3. 여덟 마디 구간의 새 층은 두 번에 나눠 들이고, 쉼에는 앞의 층 하나를 남겨 넘긴다.
//! 4. 이음매와 손잡이는 이유가 있는 자리에만 둔다: 커지기 전, 꺼질 때, 쉼에서 정점으로 갈 때, 끝.
//!
//! 음은 새로 쓰지 않는다.

use super::*;
use crate::patch::Drum;
use crate::rhythm::TICKS;
use crate::score::BAR;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Role {
    Kick,
    /// 스네어와 박수.
    Beat,
    /// 하이햇과 작은 타악.
    Top,
    /// 크래시, 라이저. 세기로 치지 않는다.
    Fx,
    Bass,
    Lead,
    Chord,
    Arp,
    Pad,
}

struct Who {
    /// 저음을 맡는다.
    low: bool,
    /// 자동화에 쓸 이름. 겹친 층까지 `+`로 잇는다.
    all: String,
    name: String,
    role: Role,
    plt: f32,
}

struct Scene {
    name: String,
    bars: usize,
    chords: Option<Vec<String>>,
    /// (`Stuff::who`의 자리, 마디들)
    lines: Vec<(usize, Vec<String>)>,
}

struct Stuff {
    who: Vec<Who>,
    scenes: Vec<Scene>,
    /// 장르가 적은 차례.
    order: Vec<usize>,
    /// 가장 센 토막의 무게.
    most: f32,
}

/// 네 마디 토막 하나.
#[derive(Clone, PartialEq)]
struct Block {
    scene: usize,
    from: usize,
    len: usize,
    /// 끈 악기들.
    off: u64,
    /// 다른 토막에서 빌려 온 층: (구간, 첫 마디, 악기).
    carry: Vec<(usize, usize, usize)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Seam {
    /// 그냥 넘어간다.
    Plain,
    /// 마지막 마디에서 킥과 베이스를 뺀다.
    Lift,
    /// 마지막 마디에 주인공과 효과만 남긴다.
    Hush,
    /// 마지막 한 박의 정적. 잔향은 남는다.
    Gap,
    /// 마지막 반 마디의 정적.
    Void,
    /// 두 마디에 걸쳐 저음을 깎아 올리고 한 번에 놓는다.
    Rise,
    /// 두 마디에 걸쳐 어두워지다가 활짝 열린다.
    Shut,
    /// 마지막 박을 잘게 되풀이한다.
    Stutter,
    /// 테이프가 멈춘다.
    Stop,
    /// 마지막 박의 소리를 잔향 속으로 던진다.
    Throw,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Turn {
    /// 닫힌 데서 활짝.
    Open,
    /// 열면서 공명도 세운다.
    Bite,
    /// 네 마디에 한 번 열렸다 닫힌다.
    Breathe,
    /// 공명을 세우고 이리저리 비튼다.
    Squelch,
    /// 잔향 속으로 멀어진다.
    Drown,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum End {
    /// 드럼과 베이스를 빼고 남은 것 전체를 공명 필터로 비틀다가 연다.
    Twist,
    /// 천천히 어두워진다.
    Dark,
    /// 장르가 적은 끝 그대로.
    Plain,
    /// 테이프가 멈춘다.
    Tape,
}

pub(super) struct Taste {
    /// 형식을 씨앗마다 바꾸는 정도, 산이 둘일 확률.
    pub free: f32,
    pub twice: f32,
    /// 첫 네 마디를 저음 없이 열 확률.
    pub veil: f32,
    /// 두 번째 쉼이 이 토막 수보다 길면 앞을 자른다.
    pub breath: usize,
    /// 달리는 중에 여덟 마디마다 한 마디 저음을 비울 확률.
    pub hole: f32,
    /// 산을 하나 더 만들어도 되는 길이(초).
    pub long: f32,
    /// 주인공이 처음 나올 때 화음이 비켜 설 확률, 쉼에 잔타악을 남길 확률.
    pub swap: f32,
    pub linger: f32,
    /// 쉼에서 한 층을 잔향 속으로 물릴 확률.
    pub wet: f32,
    /// 돌아올 때, 꺼질 때, 달리는 중의 이음매.
    pub up: &'static [(Seam, f32)],
    pub down: &'static [(Seam, f32)],
    pub small: &'static [(Seam, f32)],
    /// 첫머리를 열며 시작할 확률, 쉼에서 열어 올릴 확률, 그때 공명까지 세울 확률.
    pub opening: f32,
    pub climb: f32,
    pub bite: f32,
    /// 달리는 동안 손잡이를 돌릴 확률과 방법.
    pub busy: f32,
    /// 한 손짓이 이어지는 토막 수.
    pub reach: usize,
    pub turns: &'static [(Turn, f32)],
    pub ends: &'static [(End, f32)],
}

/// 한 악기만의 소리인지, 화음인지, 얼마나 길게 끄는지로 맡은 일을 짐작한다.
fn role(part: &crate::score::Part) -> Role {
    if let Some(kind) = part.patch.drum {
        return match kind {
            Drum::Kick | Drum::Thud | Drum::Stomp | Drum::Bang | Drum::Knock | Drum::Crunch | Drum::Chipk => Role::Kick,
            Drum::Snare | Drum::Clap | Drum::Smack | Drum::Snap | Drum::Fat | Drum::Skin | Drum::Dust | Drum::Rim | Drum::Chips => Role::Beat,
            Drum::Crash | Drum::Riser | Drum::Swell | Drum::Boom => Role::Fx,
            _ => Role::Top,
        };
    }
    let n = part.notes.len().max(1) as f32;
    let pitch = part.notes.iter().map(|x| x.pitch as f32).sum::<f32>() / n + 12.0 * part.patch.oct;
    let long = part.notes.iter().map(|x| x.dur as f32).sum::<f32>() / n / TICKS as f32;
    let mut starts: Vec<u32> = part.notes.iter().map(|x| x.start).collect();
    starts.dedup();
    let hand = n / starts.len().max(1) as f32;
    let mut bars: Vec<u32> = starts.iter().map(|s| s / BAR).collect();
    bars.dedup();
    let busy = starts.len() as f32 / bars.len().max(1) as f32;
    if part.patch.front > 0.0 || matches!(part.name.as_str(), "lead" | "song" | "voice" | "one") {
        Role::Lead
    } else if part.name == "acid" {
        // 비틀라고 있는 소리다. 저음은 킥의 울림이 맡는다.
        Role::Arp
    } else if part.name == "bass" || pitch < 48.0 {
        // 높은 조에서는 베이스의 평균이 C3을 넘는다. 이름이 베이스면 베이스다.
        Role::Bass
    } else if hand >= 1.8 {
        if long >= 11.0 { Role::Pad } else { Role::Chord }
    } else if busy >= 6.0 {
        Role::Arp
    } else if long >= 11.0 {
        Role::Pad
    } else {
        Role::Arp
    }
}

fn weight(role: Role) -> f32 {
    match role {
        Role::Kick => 2.2,
        Role::Beat => 0.9,
        Role::Top => 0.5,
        Role::Fx => 0.0,
        Role::Bass => 1.8,
        Role::Lead => 1.7,
        Role::Chord => 1.4,
        Role::Arp => 0.9,
        Role::Pad => 0.8,
    }
}

fn read(song: &Song, score: &Score) -> Option<Stuff> {
    let mut who: Vec<Who> = Vec::new();
    for p in &score.parts {
        if let Some(of) = p.layer_of {
            let of = score.parts[of].name.clone();
            if let Some(w) = who.iter_mut().find(|w| w.name == of) {
                w.all.push('+');
                w.all.push_str(&p.name);
            }
            continue;
        }
        let role = role(p);
        who.push(Who { low: role == Role::Bass || p.patch.rum > 0.0, all: p.name.clone(), name: p.name.clone(), role, plt: p.patch.plt });
    }
    let mut scenes: Vec<Scene> = Vec::new();
    let mut order = Vec::new();
    for line in song.body.lines() {
        let line = line.trim();
        if let Some(head) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let (name, bars) = head.split_once(' ')?;
            scenes.push(Scene { name: name.to_string(), bars: bars.trim().parse().ok()?, chords: None, lines: Vec::new() });
        } else if let Some(play) = line.strip_prefix("play ") {
            for name in play.split_whitespace() {
                order.push(scenes.iter().position(|s| s.name == name)?);
            }
        } else if let Some((name, text)) = line.split_once(':') {
            let mut bars: Vec<String> = Vec::new();
            for bar in text.split('|') {
                let bar = bar.trim();
                bars.push(if bar == "%" { bars.last()?.clone() } else { bar.to_string() });
            }
            let scene = scenes.last_mut()?;
            if bars.len() != scene.bars {
                return None;
            }
            if name.trim() == "chords" {
                scene.chords = Some(bars);
            } else {
                scene.lines.push((who.iter().position(|w| w.name == name.trim())?, bars));
            }
        }
    }
    let mut stuff = Stuff { who, scenes, order, most: 1.0 };
    let most = windows(&stuff).iter().map(|b| mass(&stuff, b)).fold(1.0, f32::max);
    stuff.most = most;
    (stuff.who.len() <= 64 && !stuff.order.is_empty()).then_some(stuff)
}

/// 구간마다 네 마디씩 자른 모든 토막.
fn windows(s: &Stuff) -> Vec<Block> {
    let mut out = Vec::new();
    for (k, scene) in s.scenes.iter().enumerate() {
        let mut from = 0;
        while from < scene.bars {
            let len = (scene.bars - from).min(4);
            out.push(Block { scene: k, from, len, off: 0, carry: Vec::new() });
            from += len;
        }
    }
    out
}

/// 이 토막에서 실제로 소리 나는 악기들.
fn heard(s: &Stuff, b: &Block) -> u64 {
    let mut on = 0;
    for (w, bars) in &s.scenes[b.scene].lines {
        if b.off >> *w & 1 == 0 && bars[b.from..b.from + b.len].iter().any(|x| x != "-") {
            on |= 1 << *w;
        }
    }
    for (_, _, w) in &b.carry {
        on |= 1 << *w;
    }
    on
}

fn sum(s: &Stuff, on: u64, f: impl Fn(Role) -> bool) -> f32 {
    s.who.iter().enumerate().filter(|(k, w)| on >> *k & 1 == 1 && f(w.role)).map(|(_, w)| weight(w.role)).sum()
}

/// 토막의 무게. 같은 일을 하는 악기가 겹치면 뒤의 것은 덜 센다.
fn mass(s: &Stuff, b: &Block) -> f32 {
    let on = heard(s, b);
    [Role::Kick, Role::Beat, Role::Top, Role::Bass, Role::Lead, Role::Chord, Role::Arp, Role::Pad]
        .iter()
        .map(|r| {
            let n = (sum(s, on, |x| x == *r) / weight(*r)).round();
            weight(*r) * if n > 1.0 { 1.0 + 0.35 * (n - 1.0) } else { n }
        })
        .sum()
}

fn has(s: &Stuff, on: u64, role: Role) -> bool {
    sum(s, on, |r| r == role) > 0.0
}

fn deep(s: &Stuff, on: u64) -> bool {
    s.who.iter().enumerate().any(|(k, w)| w.low && on >> k & 1 == 1)
}

/// 결정마다 따로 굴리는 주사위. 악기나 무늬 하나를 바꿔도 다른 결정은 그대로 남는다.
#[derive(Clone, Copy)]
pub(super) struct Fate(pub(super) u32);

impl Fate {
    /// 무엇을, 몇 번째 자리에서 정하는가.
    fn at(self, what: &str, i: usize) -> Dice {
        Dice::new(self.0, mark(what).wrapping_add(7919 * i as u32))
    }

    /// 이름으로 고른다. 목록에서 다른 것이 빠져도 고른 것은 바뀌지 않는다.
    fn choose(self, what: &str, i: usize, all: &[usize], name: &dyn Fn(usize) -> String) -> usize {
        let luck = |k: &usize| self.at(&format!("{what} {}", name(*k)), i).unit();
        all.iter().copied().max_by(|a, b| luck(a).total_cmp(&luck(b))).unwrap_or(0)
    }
}

fn mark(text: &str) -> u32 {
    text.bytes().fold(2_166_136_261, |h, b| (h ^ b as u32).wrapping_mul(16_777_619))
}

/// 장르의 차례를 네 마디 토막으로 펴고, 층이 드나드는 때를 정한다.
fn stage(fate: Fate, s: &Stuff, taste: &Taste, bar: f32) -> Vec<Block> {
    let all = windows(s);
    let part = |k: usize| s.who[k].name.clone();
    let of = |scene: usize| all.iter().filter(|b| b.scene == scene).cloned().collect::<Vec<_>>();
    let full = |scene: usize| of(scene).iter().map(|b| mass(s, b)).fold(0.0, f32::max);
    let quiet = |scene: usize| of(scene).iter().all(|b| !deep(s, heard(s, b)) || b.from + b.len == s.scenes[scene].bars && s.scenes[scene].bars > 4);
    let mut order = s.order.clone();
    let n = order.len();
    // 정점: 가장 무거운 구간 가운데 마지막. 쉼: 그 앞의, 저음이 없는 구간.
    let top = (0..n - 1).fold(0, |a, i| if full(order[i]) >= full(order[a]) - 0.3 { i } else { a });
    // 쉼이 두 구간에 걸치면(쉼과 빌드) 둘 다 돈다. 짧은 쉼 뒤의 정점은 덜 반갑다.
    let rest = (1..top).rev().find(|i| quiet(order[*i])).map(|mut i| {
        while i > 1 && quiet(order[i - 1]) {
            i -= 1;
        }
        i
    });
    let seconds: f32 = order.iter().map(|k| s.scenes[*k].bars as f32 * bar).sum();
    let mut again = usize::MAX;
    let peak = full(order[top]);
    // 첫 쉼의 자리.
    let mut stay = rest.unwrap_or(0);
    if let Some(rest) = rest {
        let more: f32 = order[rest..=top].iter().map(|k| s.scenes[*k].bars as f32 * bar).sum();
        // 쉼을 사이에 둔 센 덩어리가 벌써 둘이면 한 번 더 도는 것은 늘어질 뿐이다. 그래도 너무 짧은 곡이면 돈다.
        let strong = |i: usize| full(order[i]) >= 0.8 * full(order[top]);
        let arcs = (1..n - 1).filter(|i| strong(*i) && !strong(*i - 1) && (*i == 1 || quiet(order[*i - 1]))).count();
        if (arcs < 2 || seconds < 80.0) && seconds + more < taste.long && top - rest <= 4 && fate.at("twice", 0).yes(taste.twice) {
            again = top + 1;
            for (k, x) in order[rest..=top].to_vec().into_iter().enumerate() {
                order.insert(again + k, x);
            }
        }
        // 형식도 씨앗마다 다르다. 산이 하나면 정점을 길게 머물고, 둘이면 첫 산으로 가는 길을 줄이기도 한다.
        let twice = again != usize::MAX;
        if !twice && seconds + s.scenes[order[top]].bars as f32 * bar < taste.long && fate.at("stay", 0).yes(0.7 * taste.free) {
            order.insert(top + 1, order[top]);
        }
        let road: Vec<usize> = (1..rest).filter(|i| !quiet(order[*i])).collect();
        if road.len() >= 2 && fate.at("skip", 0).yes(if twice { 0.5 } else { 0.25 } * taste.free) {
            // 길 하나를 건너뛴다. 뒤에 나오는 재료라서 잃는 것은 없다.
            let k = road[fate.at("skip", 1).below(road.len() - 1)];
            order.remove(k);
            again = if twice { again - 1 } else { again };
            stay -= 1;
        }
    }
    let mut plan: Vec<Block> = Vec::new();
    let mut seen = 0u64;
    let mut was = 0u64;
    let last = order.len() - 1;
    for (i, scene) in order.iter().enumerate() {
        let mut blocks = of(*scene);
        let on = blocks.iter().map(|b| heard(s, b)).fold(0, |a, b| a | b);
        let calm = quiet(*scene);
        if i == 0 && fate.at("veil", 0).yes(taste.veil) {
            // 첫 네 마디는 저음 없이. 뒤에 올 화음이나 잔타악이 먼저 얼굴을 비치고, 킥과 베이스가 들어올 때 곡이 열린다.
            let next = order[1..].iter().find(|k| !quiet(**k)).copied();
            let b = &mut blocks[0];
            for (k, w) in s.who.iter().enumerate() {
                if matches!(w.role, Role::Kick | Role::Bass) || w.low {
                    b.off |= 1 << k;
                }
            }
            let mut mine = heard(s, b);
            for role in [Role::Chord, Role::Arp, Role::Pad, Role::Top] {
                if mine.count_ones() >= 3 {
                    break;
                }
                let Some(from) = next else { break };
                let lines = &s.scenes[from].lines;
                if let Some((w, _)) = lines.iter().find(|l| s.who[l.0].role == role && mine >> l.0 & 1 == 0 && l.1.len() >= b.len && l.1[..b.len].iter().all(|x| x != "-")) {
                    b.carry.push((from, 0, *w));
                    mine |= 1 << w;
                }
            }
            if mine.count_ones() < 2 {
                *b = of(*scene)[0].clone();
            } else if fate.at("far", 0).yes(0.35 * taste.free) && blocks[0].len == 4 {
                // 더 멀리서 시작한다: 한 층만으로 네 마디 먼저.
                let mut far = blocks[0].clone();
                let keep = (0..s.who.len()).filter(|k| mine >> k & 1 == 1).max_by_key(|k| matches!(s.who[*k].role, Role::Pad | Role::Chord | Role::Arp)).unwrap_or(0);
                far.off |= !(1u64 << keep);
                far.carry.retain(|c| c.2 == keep);
                blocks.insert(0, far);
                if s.scenes[*scene].bars <= 4 {
                    blocks.push(of(*scene)[0].clone());
                }
            } else if s.scenes[*scene].bars <= 4 {
                // 원래의 도입은 그 뒤에 이어 온다.
                blocks.push(of(*scene)[0].clone());
            }
        }
        if i > 0 && i == stay && calm {
            // 첫 쉼은 한 토막 짧거나, 한 토막 더 비어 있다가 시작한다.
            let x = fate.at("rest", 0).unit();
            if x < 0.3 * taste.free && blocks.len() > 1 {
                blocks.remove(0);
            } else if x > 1.0 - 0.35 * taste.free {
                let mut bare = blocks[0].clone();
                for (k, w) in s.who.iter().enumerate() {
                    let left = heard(s, &bare) & !(1 << k);
                    if !matches!(w.role, Role::Pad | Role::Chord) && sum(s, left, |r| matches!(r, Role::Pad | Role::Chord | Role::Arp)) > 0.0 {
                        bare.off |= 1 << k;
                    }
                }
                if heard(s, &bare) != heard(s, &blocks[0]) {
                    blocks.insert(0, bare);
                }
            }
        }
        if again != usize::MAX && i == again && blocks.len() > taste.breath {
            // 두 번째 쉼은 짧게, 정점으로 가는 뒤쪽 절반만.
            blocks.remove(0);
        }
        if i == again && calm {
            // 두 번째 쉼에서는 주인공이 쉰다. 정점에서 돌아올 때 반갑다.
            for (k, w) in s.who.iter().enumerate() {
                let left = on & !(1 << k);
                if w.role == Role::Lead && sum(s, left, |r| matches!(r, Role::Chord | Role::Arp | Role::Pad)) > 0.0 {
                    blocks[0].off |= 1 << k;
                }
            }
        }
        if i > 0 && i < last && !calm && blocks.len() > 1 {
            // 처음 들어오는 층 가운데 하나둘은 뒤 네 마디에 온다. 먼저 있던 층은 건드리지 않는다.
            let fresh: Vec<usize> = (0..s.who.len())
                .filter(|k| on >> k & 1 == 1 && was >> k & 1 == 0 && heard(s, &blocks[0]) >> k & 1 == 1)
                .filter(|k| matches!(s.who[*k].role, Role::Top | Role::Arp | Role::Pad | Role::Chord))
                .collect();
            let hold = if fresh.len() >= 4 { 2 } else { (fresh.len() >= 2) as usize };
            let mut fresh = fresh;
            // 주인공이 처음 나올 때는 화음이 비켜 섰다가 돌아온다.
            let enters = (0..s.who.len()).any(|k| s.who[k].role == Role::Lead && on >> k & 1 == 1 && seen >> k & 1 == 0);
            if enters && fate.at("swap", i).yes(taste.swap) && has(s, on, Role::Bass) {
                for (k, w) in s.who.iter().enumerate() {
                    if w.role == Role::Chord && was >> k & 1 == 1 {
                        blocks[0].off |= 1 << k;
                    }
                }
            }
            for h in 0..hold {
                if fate.at("hold", 10 * i + h).yes(0.8) {
                    let k = fate.choose("late", i, &fresh, &part);
                    fresh.retain(|x| *x != k);
                    blocks[0].off |= 1 << k;
                }
            }
        }
        if calm && i > 0 && i < last && fate.at("linger", i).yes(taste.linger) {
            // 쉼의 앞 네 마디에는 잔타악 하나가 남아 속도를 이어 준다. 그다음에 마저 빠진다.
            let from = plan.last().map(|b| (b.scene, b.from));
            let tops: Vec<usize> = (0..s.who.len()).filter(|k| s.who[*k].role == Role::Top && was >> k & 1 == 1 && on >> k & 1 == 0).collect();
            if let (Some((a, f)), false, true) = (from, tops.is_empty(), blocks.len() > 1) {
                let k = fate.choose("linger", i, &tops, &part);
                if s.scenes[a].lines.iter().any(|l| l.0 == k) {
                    blocks[0].carry.push((a, f, k));
                }
            }
        }
        if again != usize::MAX && i > again && !calm && i < last && full(*scene) >= peak - 0.3 {
            // 두 번째 정점은 같은 것이 아니다: 북의 무늬를 다른 센 구간에서 빌리거나, 주인공이 네 마디 뒤에 온다.
            let other: Vec<usize> = (0..s.scenes.len()).filter(|k| k != scene && order.contains(k) && !quiet(*k) && full(*k) > 0.6 * full(*scene)).collect();
            if !other.is_empty() && fate.at("lend", i).yes(0.7) {
                let from = fate.choose("lend", i, &other, &|k| s.scenes[k].name.clone());
                for (w, bars) in s.scenes[from].lines.iter().filter(|l| matches!(s.who[l.0].role, Role::Beat | Role::Top)) {
                    for b in blocks.iter_mut().filter(|b| b.from + b.len <= bars.len() && on >> w & 1 == 1) {
                        if bars[b.from..b.from + b.len].iter().all(|x| x != "-") {
                            b.off |= 1 << w;
                            b.carry.push((from, b.from, *w));
                        }
                    }
                }
            }
            if blocks.len() > 1 && fate.at("wait", i).yes(0.6) {
                for (k, w) in s.who.iter().enumerate() {
                    if w.role == Role::Lead && has(s, on, Role::Chord) {
                        blocks[0].off |= 1 << k;
                    }
                }
            }
            // 두 번째 정점에는 앞에서 쓰고 여기서는 쉬던 층 하나를 얹는다.
            let idle: Vec<(usize, usize)> = s.scenes.iter().enumerate().filter(|(k, _)| k != scene).flat_map(|(k, x)| x.lines.iter().map(move |l| (k, l.0)))
                .filter(|(_, w)| on >> w & 1 == 0 && matches!(s.who[*w].role, Role::Top | Role::Arp)).collect();
            if !idle.is_empty() {
                let all: Vec<usize> = (0..idle.len()).collect();
                let (from, w) = idle[fate.choose("more", i, &all, &|k| format!("{} {}", s.scenes[idle[k].0].name, s.who[idle[k].1].name))];
                for b in blocks.iter_mut() {
                    let bars = &s.scenes[from].lines.iter().find(|l| l.0 == w).unwrap().1;
                    if b.from + b.len <= bars.len() && bars[b.from..b.from + b.len].iter().all(|x| x != "-") {
                        b.carry.push((from, b.from, w));
                    }
                }
            }
        }
        seen |= on;
        plan.extend(blocks);
        was = heard(s, &plan[plan.len() - 1]);
    }
    plan
}

/// 다 쓴 구간 하나: 이름, 화음, 악기의 마디들, 손잡이 줄들.
struct Page {
    name: String,
    len: usize,
    chords: Option<Vec<String>>,
    lines: Vec<(usize, Vec<String>)>,
    rides: Vec<(String, Vec<String>)>,
}

impl Page {
    /// 같은 손잡이를 이미 잡고 있으면 새것은 버린다.
    fn ride(&mut self, head: String, bars: Vec<String>) -> bool {
        let (who, key) = head.split_once('.').unwrap_or(("", ""));
        for (h, _) in &self.rides {
            let (a, k) = h.split_once('.').unwrap_or(("", ""));
            if k == key && a.split('+').any(|x| who.split('+').any(|y| x == y)) {
                return false;
            }
        }
        self.rides.push((head, bars));
        true
    }

    /// 마지막 마디에만 적는 손잡이.
    fn last(&mut self, head: String, rest: &str, text: &str) -> bool {
        let mut bars = vec!["-".to_string(); self.len];
        bars[0] = format!("{rest}!");
        bars[self.len - 1] = text.to_string();
        self.ride(head, bars)
    }

    fn names(&self, s: &Stuff, f: impl Fn(Role) -> bool) -> String {
        self.lines.iter().filter(|l| f(s.who[l.0].role)).map(|l| s.who[l.0].all.clone()).collect::<Vec<_>>().join("+")
    }

    fn cut_last(&mut self, s: &Stuff, f: impl Fn(Role) -> bool) {
        let end = self.len - 1;
        for (w, bars) in self.lines.iter_mut() {
            if f(s.who[*w].role) {
                bars[end] = "-".to_string();
            }
        }
    }
}

/// 로그 자리에서 a와 b 사이.
fn between(a: f32, b: f32, x: f32) -> f32 {
    a * crate::math::exp2(x * crate::math::log2((b / a) as f64) as f32)
}

/// 두 마디에 걸친 움직임. 앞은 놓아 둔다.
fn sweep(len: usize, a: f32, b: f32) -> Vec<String> {
    let n = len.min(2);
    (0..len)
        .map(|k| {
            if k + n < len {
                return if k == 0 { format!("{a:.0}!") } else { "-".to_string() };
            }
            let at = (k + n - len) as f32;
            // 끝으로 갈수록 빨라진다.
            (0..4).map(|q| (at + q as f32 / 3.0 * 0.98) / n as f32).map(|x| format!("{:.0}", between(a, b, x * (0.55 + 0.45 * x)))).collect::<Vec<_>>().join(" ")
        })
        .collect()
}

/// `n` 마디짜리 길에서 `b`째 마디의 점들(0~1). 마지막 마디는 촘촘하고, 끝점이 꼭 1이다.
fn along(b: usize, n: usize) -> impl Iterator<Item = f32> {
    let (many, over) = if b + 1 == n { (16, 15) } else { (8, 8) };
    (0..many).map(move |q| (b as f32 + q as f32 / over as f32) / n as f32)
}

/// 조였다가 휘어 올라와 다음 첫 박에 닿는 한 동작. 0~1의 자리에서 (열린 정도 0~1, 공명 0~1).
/// `down`까지 닫히고, `up`부터 점점 빨리 열린다. 공명은 가장 좁은 데서 울다가 다 열리기 전에 사라진다.
fn swoop(x: f32, down: f32, up: f32) -> (f32, f32) {
    if x < down {
        let t = x / down;
        let ease = t * t * (3.0 - 2.0 * t);
        return (1.0 - ease, ease * ease);
    }
    if x < up {
        // 바닥에서도 숨은 쉰다.
        let t = (x - down) / (up - down);
        return (0.12 * 4.0 * t * (1.0 - t), 1.0);
    }
    let t = ((x - up) / (1.0 - up)).min(1.0);
    let open = t.powi(2) * (0.4 + 0.6 * t);
    (open, (1.0 - (open - 0.35).max(0.0) / 0.55).clamp(0.0, 1.0))
}

fn seam(d: &mut Dice, s: &Stuff, page: &mut Page, kind: Seam) {
    match kind {
        Seam::Plain => {}
        Seam::Lift => page.cut_last(s, |r| matches!(r, Role::Kick | Role::Bass)),
        Seam::Hush => page.cut_last(s, |r| !matches!(r, Role::Lead | Role::Fx | Role::Arp)),
        Seam::Gap | Seam::Void => {
            let all = page.names(s, |r| r != Role::Fx);
            if !all.is_empty() {
                page.last(format!("{all}.vol"), "0", if kind == Seam::Gap { "0! 0! 0! -60!" } else { "0! 0! -60! -60!" });
            }
        }
        Seam::Rise => {
            let len = page.len;
            if page.ride("mix.hp".to_string(), sweep(len, 25.0, d.between(350.0, 900.0))) {
                page.last("mix.res".to_string(), "0", &format!("0.1 {:.2}", d.between(0.3, 0.6)));
            }
        }
        Seam::Shut => {
            // 마지막 두 마디에 닫혔다가, 끝의 두 박에 걸쳐 휘어 올라와 드롭의 첫 박에 활짝 열린다.
            let (len, low, sing) = (page.len, d.between(260.0, 500.0), d.between(0.3, 0.6));
            let n = len.min(2);
            let bars = |what: &dyn Fn(f32) -> String, rest: &str| -> Vec<String> {
                (0..len)
                    .map(|k| {
                        if k + n < len {
                            return if k == 0 { rest.to_string() } else { "-".to_string() };
                        }
                        along(k + n - len, n).map(what).collect::<Vec<_>>().join(" ")
                    })
                    .collect()
            };
            let (down, up) = (0.62, 1.0 - 0.55 / n as f32);
            if page.ride("mix.lp".to_string(), bars(&|x| format!("{:.0}", between(low, 17000.0, swoop(x, down, up).0)), "17000!")) {
                page.ride("mix.res".to_string(), bars(&|x| format!("{:.2}", sing * swoop(x, down, up).1), "0!"));
            }
        }
        Seam::Stutter => {
            let text = d.pick(&[("0! 0! 0! 1!", 1.0), ("0! 0! 0! 0! 0! 0! 2! 1!", 1.5), ("0! 0! 2! 1!", 1.0)]);
            page.last("mix.rep".to_string(), "0", text);
        }
        Seam::Stop => {
            page.last("mix.stop".to_string(), "0", "0! 0! 0! 0! 0! 0! 0.1 0.95!");
        }
        Seam::Throw => {
            for role in [Role::Lead, Role::Beat, Role::Chord] {
                let Some((w, _)) = page.lines.iter().find(|l| s.who[l.0].role == role && l.1[page.len - 1] != "-") else { continue };
                let who = &s.who[*w];
                let head = format!("{}.plt", who.all);
                let rest = format!("{:.2}", who.plt);
                page.last(head, &rest, &format!("{rest}! {rest}! {rest}! 0.9!"));
                break;
            }
        }
    }
}

/// 한 손으로 이어서 돌리는 값 0~1. 마디마다 두 점, 한 번에 크게 뛰지 않는다.
fn wander(d: &mut Dice, points: usize) -> Vec<f32> {
    let (mut x, mut v) = (d.between(0.1, 0.4), 0.15f32);
    (0..points)
        .map(|_| {
            v = 0.55 * v + d.between(-0.28, 0.32);
            x += v;
            if x > 1.0 || x < 0.0 {
                v = -0.6 * v;
                x = x.clamp(0.0, 1.0);
            }
            x
        })
        .collect()
}

/// 이어진 토막들에서 한 악기의 손잡이를 돌린다.
fn turn(d: &mut Dice, s: &Stuff, pages: &mut [Page], from: usize, count: usize, w: usize, kind: Turn) {
    let who = &s.who[w];
    let bars: usize = pages[from..from + count].iter().map(|p| p.len).sum();
    let floor = match who.role {
        Role::Bass => d.between(180.0, 320.0),
        Role::Top | Role::Beat => d.between(900.0, 1800.0),
        _ => d.between(260.0, 480.0),
    };
    let top = d.between(7000.0, 14000.0);
    let twist = if matches!(kind, Turn::Squelch | Turn::Bite) { d.between(0.6, 0.85) } else { d.between(0.1, 0.45) };
    let path = wander(d, bars * 2);
    let mut at = 0;
    for page in pages[from..from + count].iter_mut() {
        let mut lp = Vec::new();
        let mut plt = Vec::new();
        for _ in 0..page.len {
            let x = [at as f32, at as f32 + 0.5].map(|b| b / bars as f32);
            let y = match kind {
                Turn::Open | Turn::Bite => x.map(|x| x * (0.6 + 0.4 * x)),
                Turn::Breathe => x.map(|x| 1.0 - 0.75 * (1.0 - (2.0 * x - 1.0).abs())),
                // 마지막 마디는 다시 열리며 제자리로 돌아온다.
                Turn::Squelch if at + 1 == bars => [0.45, 1.0],
                Turn::Squelch => [path[2 * at], path[2 * at + 1]],
                Turn::Drown => x,
            };
            lp.push(y.map(|y| format!("{:.0}", between(floor, if kind == Turn::Squelch && at + 1 < bars { 0.5 * top } else { top }, y))).join(" "));
            plt.push(y.map(|y| format!("{:.2}", who.plt + (0.85 - who.plt).max(0.0) * y)).join(" "));
            at += 1;
        }
        if kind == Turn::Drown {
            page.ride(format!("{}.plt", who.all), plt);
        } else if page.ride(format!("{}.lp", who.all), lp) {
            let len = page.len;
            page.ride(format!("{}.lpq", who.all), (0..len).map(|k| if k == 0 { format!("{twist:.2}!") } else { "-".to_string() }).collect());
        }
    }
}

fn finish(d: &mut Dice, pages: &mut [Page], kind: End) {
    let n = pages.len();
    match kind {
        End::Twist => {
            // 뚝 꺾지 않는다. 베이스가 빠진 네 마디의 뒤쪽 절반에 걸쳐 닫아 들어온다.
            let thin = &mut pages[n - 3];
            if thin.len >= 4 {
                let mut lp = vec!["-".to_string(); thin.len];
                lp[thin.len - 2] = "15000 7000".into();
                lp[thin.len - 1] = "3000 1100".into();
                thin.rides.retain(|r| !r.0.starts_with("mix."));
                thin.ride("mix.lp".to_string(), lp);
            }
            let page = &mut pages[n - 2];
            // 저음을 뺀 자리에서 남은 것 전체를 한 번만, 길게 비튼다: 더 조이고, 바닥에서 울고, 휘어 올라와 끝 구간의 첫 박에 닿는다.
            let len = page.len;
            let (low, sing) = (d.between(230.0, 340.0), d.between(0.82, 0.93));
            let (down, up) = (d.between(0.35, 0.45), d.between(0.55, 0.62));
            let mut lp = Vec::new();
            let mut res = Vec::new();
            for b in 0..len {
                // 앞 네 마디가 1100까지 닫아 두었으니 거기서 이어 간다.
                lp.push(along(b, len).map(|x| (x, swoop(x, down, up).0)).map(|(x, y)| format!("{:.0}", between(low, if x < down { 1100.0 } else { 17000.0 }, y))).collect::<Vec<_>>().join(" "));
                res.push(along(b, len).map(|x| format!("{:.2}", sing * swoop(x, down, up).1)).collect::<Vec<_>>().join(" "));
            }
            page.rides.retain(|r| !r.0.starts_with("mix."));
            page.ride("mix.lp".to_string(), lp);
            page.ride("mix.res".to_string(), res);
        }
        End::Dark => {
            let bars: usize = pages[n - 2..].iter().map(|p| p.len).sum();
            let low = d.between(280.0, 600.0);
            let mut at = 0;
            for page in pages[n - 2..].iter_mut() {
                page.rides.retain(|r| r.0 != "mix.lp");
                let lp = (0..page.len)
                    .map(|_| {
                        at += 1;
                        [at as f32 - 1.0, at as f32 - 0.5].map(|x| format!("{:.0}", between(17000.0, low, x / bars as f32))).join(" ")
                    })
                    .collect();
                page.ride("mix.lp".to_string(), lp);
            }
        }
        End::Plain => {}
        End::Tape => {
            let page = &mut pages[n - 1];
            page.rides.retain(|r| r.0 != "mix.stop");
            page.last("mix.stop".to_string(), "0", "0! 0! 0 0.98!");
        }
    }
}

/// 장르의 구간들을 새로 연출한 본문. 재료를 못 읽으면 없다.
pub(super) fn direct(fate: Fate, song: &Song, taste: &Taste) -> Option<String> {
    let score = Score::parse(&song.text()).ok()?;
    let s = read(song, &score)?;
    let mut plan = stage(fate, &s, taste, (score.tick() * BAR as f64) as f32);
    let end = fate.at("end", 0).pick(taste.ends);
    let n = plan.len();
    if n < 4 {
        return None;
    }
    let hide = |b: &mut Block, f: &dyn Fn(Role) -> bool| {
        for (k, w) in s.who.iter().enumerate() {
            if f(w.role) {
                b.off |= 1 << k;
                b.carry.retain(|c| c.2 != k);
            }
        }
    };
    let main = plan[..n - 1].iter().max_by(|a, b| mass(&s, a).total_cmp(&mass(&s, b))).cloned();
    if let (End::Twist, Some(main)) = (end, main) {
        // 정점이 끝나면 베이스가 먼저 빠지고, 그다음 화음과 박수만 남겨 비튼다. 끝 구간은 마지막 타격만 쓴다.
        let last = plan.pop()?;
        while plan.last().is_some_and(|b| b.scene == last.scene) {
            plan.pop();
        }
        let mut thin = main.clone();
        hide(&mut thin, &|r| matches!(r, Role::Bass | Role::Lead));
        let mut bare = main;
        hide(&mut bare, &|r| matches!(r, Role::Bass | Role::Kick | Role::Top | Role::Fx));
        plan.push(thin);
        plan.push(bare);
        plan.push(Block { from: last.from + last.len - 1, len: 1, ..last });
    }
    let n = plan.len();
    let on: Vec<u64> = plan.iter().map(|b| heard(&s, b)).collect();
    let force: Vec<f32> = plan.iter().map(|b| 9.0 * mass(&s, b) / s.most).collect();
    let low: Vec<bool> = on.iter().map(|x| deep(&s, *x)).collect();
    let mut pages: Vec<Page> = plan
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let scene = &s.scenes[b.scene];
            let mut lines: Vec<(usize, Vec<String>)> = scene.lines.iter().filter(|l| b.off >> l.0 & 1 == 0).map(|l| (l.0, l.1[b.from..b.from + b.len].to_vec())).collect();
            for (from, bar, w) in &b.carry {
                if let Some(l) = s.scenes[*from].lines.iter().find(|l| l.0 == *w && !lines.iter().any(|x| x.0 == *w && x.1.iter().any(|t| t != "-"))) {
                    lines.retain(|x| x.0 != *w);
                    lines.push((*w, l.1[*bar..*bar + b.len].to_vec()));
                }
            }
            Page {
                name: format!("{}-{}", i + 1, scene.name),
                len: b.len,
                chords: scene.chords.as_ref().map(|c| c[b.from..b.from + b.len].to_vec()),
                lines,
                rides: Vec::new(),
            }
        })
        .collect();
    finish(&mut fate.at("finish", 0), &mut pages, end);

    let most = force.iter().fold(0.0f32, |a, b| a.max(*b));
    let mut before = Seam::Plain;
    let mut marked = vec![false; n];
    for i in 0..n - 1 {
        if end == End::Twist && i + 3 >= n {
            break;
        }
        let kinds = if !low[i] && low[i + 1] && force[i + 1] > 0.75 * most {
            // 기다리던 것이 돌아온다.
            taste.up
        } else if low[i] && !low[i + 1] && i + 2 < n {
            taste.down
        } else if plan[i].scene != plan[i + 1].scene && low[i] && low[i + 1] {
            taste.small
        } else {
            continue;
        };
        let d = &mut fate.at("seam", i);
        let mut kind = d.pick(kinds);
        for _ in 0..4 {
            if kind != before || kind == Seam::Plain {
                break;
            }
            kind = d.pick(kinds);
        }
        seam(d, &s, &mut pages[i], kind);
        // 가장 크게 돌아오는 자리는 오르는 필터와 정적을 겹치기도 한다.
        if kinds.as_ptr() == taste.up.as_ptr() && matches!(kind, Seam::Rise) && d.yes(0.5) {
            seam(d, &s, &mut pages[i], Seam::Gap);
        }
        if kind != Seam::Plain {
            before = kind;
            marked[i] = true;
        }
    }

    // 달리는 동안에도 여덟 마디쯤에 한 번은 한 마디 저음을 비운다. 다음 첫 박이 다시 터진다.
    let mut since = 0;
    for i in 0..n - 1 {
        since = if low[i] { since + pages[i].len } else { 0 };
        if taste.hole <= 0.0 || since < 7 || marked[i] || !low[i + 1] || pages[i].len < 4 || (end == End::Twist && i + 3 >= n) || !fate.at("hole", i).yes(taste.hole) {
            continue;
        }
        let end = pages[i].len - 1;
        let left = |f: &dyn Fn(Role) -> bool| pages[i].lines.iter().filter(|l| l.1[end] != "-" && f(s.who[l.0].role)).count();
        let bare = left(&|r| matches!(r, Role::Lead | Role::Arp));
        if left(&|r| !matches!(r, Role::Kick | Role::Bass | Role::Fx)) < 2 {
            continue;
        }
        let d = &mut fate.at("break", i);
        let kind = if bare > 0 && d.yes(0.35) { Seam::Hush } else { Seam::Lift };
        seam(d, &s, &mut pages[i], kind);
        if d.yes(0.4) {
            // 돌아오기 직전의 한 박은 온통 비운다.
            seam(d, &s, &mut pages[i], Seam::Gap);
        }
        since = 0;
    }

    let part = |k: usize| s.who[k].name.clone();
    // 손잡이. 자리마다 돌리는 까닭이 있다.
    let can = |i: usize, roles: &[Role]| (0..s.who.len()).filter(|k| on[i] >> k & 1 == 1 && roles.contains(&s.who[*k].role)).collect::<Vec<usize>>();
    let run = |i: usize, w: usize, f: &dyn Fn(usize) -> bool| (i..n - 1).take_while(|k| on[*k] >> w & 1 == 1 && f(*k)).count();
    // 1. 첫머리는 닫힌 데서 열며 들어온다.
    let first = can(0, &[Role::Arp, Role::Chord, Role::Pad, Role::Bass]);
    if !first.is_empty() && fate.at("opening", 0).yes(taste.opening) {
        let w = fate.choose("opening", 0, &first, &part);
        let len = run(0, w, &|k| k < 4 && force[k] < 0.8 * most).max(1);
        turn(&mut fate.at("turn", 0), &s, &mut pages, 0, len, w, Turn::Open);
    }
    let mut i = 1;
    while i + 2 < n {
        let len = (i..n - 1).take_while(|k| !low[*k]).count();
        if len > 0 && i + len < n - 1 {
            // 2. 쉼에서 정점으로: 정점까지 이어지는 층을 닫았다가 끝까지 연다.
            let w = can(i + len - 1, &[Role::Chord, Role::Arp, Role::Pad]);
            if !w.is_empty() && fate.at("climb", i).yes(taste.climb) {
                let w = fate.choose("climb", i, &w, &part);
                let back = (0..len).rev().take_while(|k| on[i + k] >> w & 1 == 1).count().max(1);
                let kind = if fate.at("bite", i).yes(taste.bite) { Turn::Bite } else { Turn::Open };
                turn(&mut fate.at("rise", i), &s, &mut pages, i + len - back, back, w, kind);
            }
            let far = can(i, &[Role::Pad, Role::Chord, Role::Lead]);
            if !far.is_empty() && fate.at("wet", i).yes(taste.wet) {
                let w = fate.choose("wet", i, &far, &part);
                let len = run(i, w, &|k| k < i + len).max(1);
                turn(&mut fate.at("drown", i), &s, &mut pages, i, len, w, Turn::Drown);
            }
            i += len;
            continue;
        }
        // 3. 달리는 동안: 여덟 마디에 걸쳐 한 손으로 천천히. 가장 큰 토막은 비트는 악기만 돌린다.
        if low[i] && fate.at("busy", i).yes(taste.busy) {
            let w = can(i, &[Role::Arp, Role::Chord]);
            if !w.is_empty() {
                let w = fate.choose("busy", i, &w, &part);
                let len = run(i, w, &|k| low[k] && k < i + taste.reach);
                let kind = fate.at("kind", i).pick(taste.turns);
                turn(&mut fate.at("hand", i), &s, &mut pages, i, len.max(1), w, kind);
                i += len.max(1);
                continue;
            }
        }
        i += 1;
    }

    let mut out = String::new();
    for p in &pages {
        out += &format!("\n[{} {}]\n", p.name, p.len);
        if let Some(c) = &p.chords {
            out += &format!("chords: {}\n", repeat(c));
        }
        for (w, bars) in &p.lines {
            if bars.iter().any(|b| b != "-") {
                out += &format!("{}: {}\n", s.who[*w].name, repeat(bars));
            }
        }
        for (head, bars) in &p.rides {
            out += &format!("{head}: {}\n", bars.join(" | "));
        }
    }
    out += &format!("\nplay {}\n", pages.iter().map(|p| p.name.clone()).collect::<Vec<_>>().join(" "));
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_changed_sound_leaves_the_direction_alone() {
        for seed in 1..12u32 {
            let song = |swap: bool| {
                let mut x = arrange("dnb", &|_| seed, 0).unwrap();
                if swap {
                    // 하이햇의 무늬 하나만 다르다.
                    x.body = x.body.replace("X.x.X.x.X.x.X.x.", "x.X.x.X.x.X.x.X.");
                }
                direct(Fate(seed), &x, taste::of("dnb").unwrap()).unwrap()
            };
            let rest = |t: String| t.lines().filter(|l| !["ride", "hat"].iter().any(|k| l.starts_with(k))).map(|l| l.to_string()).collect::<Vec<_>>();
            let (a, b) = (rest(song(false)), rest(song(true)));
            assert_eq!(a, b, "씨앗 {seed}");
        }
    }
}
