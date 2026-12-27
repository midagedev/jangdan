//! 누르고 있는 음을 박자에 맞춰 하나씩 펼치는 손. 브라우저의 건반이 쓴다.
//!
//! 악보의 `arp` 줄은 곡을 읽을 때 음으로 펼치고, 이쪽은 연주하는 동안 펼친다.

use crate::math::Rng;
use crate::rhythm::{TICKS, swing};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    Up,
    Down,
    UpDown,
    Played,
    Random,
}

impl Order {
    pub fn of(k: i32) -> Option<Order> {
        [Order::Up, Order::Down, Order::UpDown, Order::Played, Order::Random].get(usize::try_from(k).ok()?).copied()
    }
}

#[derive(Clone, Copy)]
pub struct Way {
    pub order: Order,
    /// 한 음에서 다음 음까지의 틱.
    pub every: u32,
    pub octaves: i32,
    /// 한 칸에서 소리 내는 몫.
    pub gate: f32,
    /// 손을 떼도 이어 간다. 다시 누르면 새 화음으로 바뀐다.
    pub hold: bool,
}

pub struct Arp {
    way: Way,
    /// 펼칠 음과 세기(누른 차례대로).
    keys: Vec<(i32, f32)>,
    down: Vec<i32>,
    fresh: bool,
    step: usize,
    cell: i64,
    ringing: Option<i32>,
    rng: Rng,
}

impl Arp {
    pub fn new(way: Way) -> Arp {
        Arp { way, keys: Vec::new(), down: Vec::new(), fresh: false, step: 0, cell: -1, ringing: None, rng: Rng(0x9e37_79b9) }
    }

    /// 누르고 있는 음은 그대로 두고 방식만 바꾼다.
    pub fn turn(&mut self, way: Way) {
        if self.way.every != way.every {
            self.fresh = !self.keys.is_empty();
        }
        self.way = way;
        if !way.hold {
            let down = &self.down;
            self.keys.retain(|k| down.contains(&k.0));
        }
    }

    pub fn press(&mut self, pitch: i32, vel: f32) {
        if self.way.hold && self.down.is_empty() {
            // 이어 가던 화음을 새 화음으로 바꿀 때는 박을 끊지 않는다.
            self.fresh = self.keys.is_empty();
            self.keys.clear();
            self.step = 0;
        }
        if self.keys.is_empty() && self.ringing.is_none() {
            self.fresh = true;
            self.step = 0;
        }
        if !self.down.contains(&pitch) {
            self.down.push(pitch);
        }
        if !self.keys.iter().any(|k| k.0 == pitch) {
            self.keys.push((pitch, vel));
        }
    }

    pub fn lift(&mut self, pitch: i32) {
        self.down.retain(|p| *p != pitch);
        if !self.way.hold {
            self.keys.retain(|k| k.0 != pitch);
        }
    }

    pub fn stop(&mut self) -> Option<i32> {
        self.keys.clear();
        self.down.clear();
        self.ringing.take()
    }

    pub fn busy(&self) -> bool {
        !self.keys.is_empty() || self.ringing.is_some()
    }

    pub fn ringing(&self) -> Option<i32> {
        self.ringing
    }

    fn next(&mut self) -> (i32, f32) {
        let mut keys = self.keys.clone();
        if self.way.order != Order::Played {
            keys.sort_by_key(|k| k.0);
        }
        let one = keys.len();
        let n = one * self.way.octaves.clamp(1, 4) as usize;
        let k = match self.way.order {
            Order::Up | Order::Played => self.step % n,
            Order::Down => n - 1 - self.step % n,
            Order::UpDown => {
                let round = (2 * n).saturating_sub(2).max(1);
                let k = self.step % round;
                if k < n { k } else { round - k }
            }
            Order::Random => (self.rng.next_u32() >> 8) as usize % n,
        };
        self.step += 1;
        let (pitch, vel) = keys[k % one];
        (pitch + 12 * (k / one) as i32, vel)
    }

    /// 지금 틱에서 할 일: 뗄 음과 누를 음. `strict`면 곡의 칸에 맞추고, 아니면 첫 음을 바로 낸다.
    pub fn at(&mut self, tick: f64, late: u32, strict: bool) -> (Option<i32>, Option<(i32, f32)>) {
        let every = self.way.every.max(30);
        // 셋잇단은 스윙하지 않는다.
        let late = if every % (TICKS / 2) == 0 { late } else { 0 };
        let start = |k: i64| swing(k.max(0) as u32 * every, late) as f64;
        let mut k = (tick / every as f64) as i64;
        if tick < start(k) {
            k -= 1;
        }
        let into = ((tick - start(k)) / every as f64) as f32;
        if self.fresh {
            self.fresh = false;
            // 조금 늦게 누른 것은 이 칸으로 치고, 많이 늦었으면 다음 칸을 기다린다.
            self.cell = if strict && into > 0.35 { k } else { k - 1 };
        }
        if self.keys.is_empty() {
            return (self.ringing.take(), None);
        }
        if k != self.cell {
            self.cell = k;
            let (pitch, vel) = self.next();
            let beat = (k.max(0) as u32 * every) % (4 * TICKS) == 0;
            return (self.ringing.replace(pitch), Some((pitch, if beat { vel } else { vel * 0.86 })));
        }
        if into >= self.way.gate.clamp(0.05, 1.0) { (self.ringing.take(), None) } else { (None, None) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(order: Order, octaves: i32) -> Way {
        Way { order, every: TICKS, octaves, gate: 0.5, hold: false }
    }

    /// 다섯 틱씩 가며 낸 음과 그 자리를 모은다.
    fn run(a: &mut Arp, from: u32, to: u32, late: u32) -> Vec<(u32, i32)> {
        let mut out = Vec::new();
        for t in (from..to).step_by(5) {
            if let Some((p, _)) = a.at(t as f64, late, true).1 {
                out.push((t, p));
            }
        }
        out
    }

    #[test]
    fn it_walks_the_held_keys_on_the_grid() {
        let walk = |order, octaves| {
            let mut a = Arp::new(way(order, octaves));
            for p in [67, 60, 64] {
                a.press(p, 0.8);
            }
            let got = run(&mut a, 0, 6 * TICKS, 0);
            assert!(got.iter().enumerate().all(|(i, x)| x.0 == i as u32 * TICKS), "{got:?}");
            got.iter().map(|x| x.1).collect::<Vec<_>>()
        };
        assert_eq!(walk(Order::Up, 1), [60, 64, 67, 60, 64, 67]);
        assert_eq!(walk(Order::Up, 2), [60, 64, 67, 72, 76, 79]);
        assert_eq!(walk(Order::Down, 1), [67, 64, 60, 67, 64, 60]);
        assert_eq!(walk(Order::UpDown, 1), [60, 64, 67, 64, 60, 64]);
        assert_eq!(walk(Order::Played, 1), [67, 60, 64, 67, 60, 64]);
        assert!(walk(Order::Random, 2).iter().all(|p| [0, 4, 7].contains(&(p % 12))));
    }

    #[test]
    fn a_late_press_waits_and_swing_is_followed() {
        let mut a = Arp::new(way(Order::Up, 1));
        a.press(60, 0.8);
        assert_eq!(run(&mut a, 150, 3 * TICKS, 40).iter().map(|x| x.0).collect::<Vec<_>>(), [280, 480]);
        let mut a = Arp::new(way(Order::Up, 1));
        a.press(60, 0.8);
        assert_eq!(run(&mut a, 50, TICKS, 0)[0].0, 50);
    }

    #[test]
    fn hold_keeps_going_and_takes_the_next_chord() {
        let mut a = Arp::new(Way { hold: true, ..way(Order::Up, 1) });
        a.press(60, 0.8);
        a.lift(60);
        assert_eq!(run(&mut a, 0, 2 * TICKS, 0).len(), 2);
        a.press(65, 0.8);
        a.press(69, 0.8);
        a.lift(65);
        a.lift(69);
        assert_eq!(run(&mut a, 2 * TICKS, 4 * TICKS, 0), [(480, 65), (720, 69)]);
        a.turn(way(Order::Up, 1));
        assert_eq!(run(&mut a, 4 * TICKS, 6 * TICKS, 0), []);
        assert!(!a.busy());
    }
}
