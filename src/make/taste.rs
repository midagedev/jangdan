//! 장르마다 다른 연출 취향: 두 번째 산, 이음매, 손잡이, 끝맺음.
//!
//! 바탕은 콘텐츠 플레이북 40~47장의 장르 문법이고, 도입을 저음 없이 여는 비율(`veil`)은 비교 곡 140곡을, 달리는 중에 저음을 비우는 비율(`hole`)은 다른 121곡을 재고 귀로 견줘 이긴 장르에만 남긴 값이다.
//! 덥스텝과 퓨처베이스는 베이스의 연타가 그 자리를 채워서, 비우면 구멍이 된다.

use super::direct::Taste;
use super::direct::{End, Seam, Turn};
use Seam::*;

/// 큰 드롭 없이 묶음 끝에서 킥을 빼고 필터로 긴장을 만든다. 한 번에 하나만 바꾼다.
const HOUSE: Taste = Taste {
    free: 1.0,
    hole: 0.15,
    twice: 0.7,
    veil: 0.85,
    breath: 2,
    long: 135.0,
    swap: 0.6,
    linger: 0.8,
    wet: 0.5,
    up: &[(Rise, 2.0), (Gap, 1.5), (Plain, 1.0)],
    down: &[(Throw, 2.0), (Shut, 1.5), (Plain, 1.0)],
    small: &[(Plain, 3.0), (Lift, 0.5), (Throw, 1.0), (Stutter, 0.4)],
    opening: 0.9,
    climb: 1.0,
    bite: 0.5,
    busy: 0.6,
    reach: 2,
    turns: &[(Turn::Breathe, 2.0), (Turn::Squelch, 0.7), (Turn::Open, 1.0)],
    ends: &[(End::Twist, 3.0), (End::Dark, 1.0)],
};

/// 변하는 것은 하나, 303의 필터. 오래 걸려 연다.
const TECHNO: Taste = Taste {
    hole: 0.45,
    veil: 0.4,
    reach: 6,
    swap: 0.0,
    up: &[(Rise, 2.0), (Gap, 1.0), (Plain, 1.0), (Stutter, 0.5)],
    small: &[(Plain, 3.0), (Lift, 0.5), (Throw, 1.0)],
    bite: 0.9,
    busy: 0.9,
    turns: &[(Turn::Squelch, 3.0), (Turn::Breathe, 1.0), (Turn::Open, 1.0)],
    ..HOUSE
};

const TRANCE: Taste = Taste {
    hole: 0.4,
    veil: 0.4,
    breath: 1,
    swap: 0.2,
    linger: 0.4,
    up: &[(Rise, 2.0), (Gap, 2.0)],
    down: &[(Throw, 3.0), (Plain, 1.0)],
    small: &[(Plain, 3.0), (Throw, 1.0)],
    bite: 0.4,
    busy: 0.3,
    turns: &[(Turn::Open, 2.0), (Turn::Breathe, 1.0)],
    ends: &[(End::Dark, 2.0), (End::Twist, 1.0), (End::Plain, 1.0)],
    ..HOUSE
};

/// 기다렸다가 터진다. 드롭 안은 건드리지 않는다.
const DROP: Taste = Taste {
    free: 0.7,
    hole: 0.0,
    twice: 0.75,
    veil: 0.5,
    breath: 1,
    long: 115.0,
    swap: 0.0,
    linger: 0.4,
    wet: 0.4,
    up: &[(Gap, 2.0), (Rise, 1.5), (Void, 0.8)],
    down: &[(Throw, 2.0), (Plain, 1.0), (Shut, 1.0)],
    small: &[(Plain, 4.0), (Throw, 0.7), (Stutter, 0.6)],
    opening: 0.9,
    climb: 0.9,
    bite: 0.35,
    busy: 0.15,
    reach: 2,
    turns: &[(Turn::Breathe, 1.0)],
    ends: &[(End::Dark, 1.5), (End::Plain, 2.0)],
};

const SONG: Taste = Taste {
    free: 0.5,
    hole: 0.12,
    twice: 0.6,
    veil: 0.3,
    breath: 1,
    long: 110.0,
    swap: 0.0,
    linger: 0.3,
    wet: 0.2,
    up: &[(Gap, 1.5), (Plain, 1.5), (Rise, 0.7)],
    down: &[(Throw, 1.5), (Plain, 2.0)],
    small: &[(Plain, 4.0), (Throw, 0.7)],
    opening: 0.7,
    climb: 0.6,
    bite: 0.1,
    busy: 0.2,
    reach: 2,
    turns: &[(Turn::Breathe, 1.0), (Turn::Open, 1.0)],
    ends: &[(End::Plain, 3.0), (End::Dark, 1.0)],
};

/// 쉼은 젖고 넓게, 드롭은 마르고 짧게.
const HARD: Taste = Taste { hole: 0.2, veil: 0.6, wet: 0.8, up: &[(Gap, 2.0), (Rise, 1.5)], ..DROP };

/// 저음은 여덟 마디쯤 뒤에 온다. 그전에는 패드와 브레이크만.
const DNB: Taste = Taste { hole: 0.4, veil: 0.5, long: 100.0, ..DROP };

/// 드롭 앞의 멈춤은 반 마디까지 길게.
const DUB: Taste = Taste { veil: 0.2, up: &[(Void, 2.0), (Gap, 1.0), (Hush, 1.0), (Rise, 1.0)], wet: 0.3, ..DROP };

/// 게임기에는 필터도 잔향도 없다. 빈 박만 쓴다.
const CHIP: Taste = Taste {
    veil: 0.1,
    // 맨 끝에 제 정점(fly)이 있다. 그것을 한 번 더 돌면 되풀이로 들린다.
    long: 95.0,
    up: &[(Gap, 1.0), (Plain, 1.5)],
    down: &[(Plain, 1.0)],
    small: &[(Plain, 1.0)],
    opening: 0.0,
    climb: 0.0,
    busy: 0.0,
    ends: &[(End::Plain, 1.0)],
    ..SONG
};

/// 절에서 닫힌 필터가 후렴 앞에서 열린다.
const NEON: Taste = Taste { hole: 0.0, opening: 1.0, climb: 0.9, busy: 0.4, wet: 0.4, turns: &[(Turn::Open, 1.0)], ends: &[(End::Dark, 2.0), (End::Plain, 1.0)], ..SONG };

/// 훅 앞에서 드럼과 808을 한 마디 비우는 것만으로 충분하다.
const TRAP: Taste = Taste {
    hole: 0.45,
    veil: 0.6,
    up: &[(Lift, 2.0), (Gap, 1.5), (Void, 1.0)],
    down: &[(Throw, 2.0), (Shut, 1.0)],
    small: &[(Plain, 3.0), (Lift, 0.8), (Stutter, 0.5)],
    ends: &[(End::Dark, 1.5), (End::Plain, 1.0)],
    ..DROP
};

/// 층이 가만히 드나든다. 구간의 마지막 스네어 한 번만 멀리 울린다.
const LOFI: Taste = Taste {
    hole: 0.0,
    veil: 0.0,
    long: 0.0,
    up: &[(Plain, 1.0)],
    down: &[(Plain, 3.0), (Throw, 1.0)],
    small: &[(Plain, 1.0)],
    opening: 0.5,
    climb: 0.4,
    bite: 0.0,
    busy: 0.0,
    ends: &[(End::Dark, 2.0), (End::Plain, 1.0)],
    ..SONG
};

/// 비운 도입이 곧 연출이다. 드롭 앞에서 숨을 멈추고, 그 뒤로는 크게 건드리지 않는다.
const FILM: Taste = Taste {
    hole: 0.0,
    veil: 0.9,
    long: 100.0,
    linger: 0.6,
    wet: 0.5,
    up: &[(Gap, 2.0), (Rise, 1.0), (Void, 0.7)],
    small: &[(Plain, 4.0), (Throw, 0.8)],
    bite: 0.0,
    busy: 0.1,
    ends: &[(End::Plain, 3.0), (End::Dark, 1.0)],
    ..DROP
};

/// 피아노로 여는 도입과 쉼은 적은 그대로 비워 둔다. 노래 앞에서 숨만 고른다.
const ARIA: Taste = Taste { veil: 0.0, linger: 0.0, opening: 0.0, climb: 0.0, busy: 0.0, swap: 0.0, ..FILM };

pub(super) fn of(genre: &str) -> Option<&'static Taste> {
    Some(match genre {
        "house" => &HOUSE,
        "techno" => &TECHNO,
        "trance" => &TRANCE,
        "dubstep" => &DUB,
        "futurebass" => &DROP,
        "dnb" => &DNB,
        "hardcore" => &HARD,
        "synthwave" => &NEON,
        "eurobeat" | "vocaloid" => &SONG,
        "chiptune" => &CHIP,
        "trap" => &TRAP,
        "lofi" => &LOFI,
        "electronica" | "twostep" => &FILM,
        "aria" | "vesper" | super::shanty::NAME => &ARIA,
        // 앰비언트는 길이가 다른 고리들이 겹치며 스스로 흘러간다.
        _ => return None,
    })
}
