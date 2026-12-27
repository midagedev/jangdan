//! 박자. 무엇을 보장하는지는 `proof/contracts/rhythm`에 있고 `tools/prove.sh`가 증명한다.

/// 16분음표 하나의 틱. 셋·다섯잇단음표와 128분음표까지 정수로 떨어진다.
pub const TICKS: u32 = 240;

/// 길이들을 빈틈없이 늘어놓은 시작 자리. 길이가 0이거나 합이 `whole`이 아니면 없다.
pub fn starts(lengths: &[u32], whole: u32) -> Option<Vec<u32>> {
    let mut out = Vec::new();
    let mut at = 0;
    for &length in lengths {
        if length == 0 || length > whole - at {
            return None;
        }
        out.push(at);
        at += length;
    }
    if at == whole { Some(out) } else { None }
}

/// 유클리드 리듬: `steps`칸에 `hits`번을 가장 고르게 친다. 3과 8이면 `x..x..x.`.
pub fn euclid(hits: u32, steps: u32) -> Vec<bool> {
    let mut out = Vec::new();
    let mut k = 0;
    while k < steps {
        out.push(k * hits % steps < hits);
        k += 1;
    }
    out
}

/// 스윙: 16분음표 둘마다 뒤엣것을 `late`틱 늦춘다. 그 사이의 자리는 비례해서 옮긴다.
pub fn swing(at: u32, late: u32) -> u32 {
    let inside = at % (2 * TICKS);
    let moved = if inside < TICKS {
        inside * (TICKS + late) / TICKS
    } else {
        TICKS + late + (inside - TICKS) * (TICKS - late) / TICKS
    };
    at - inside + moved
}
