//! 음색표. 프리셋 이름 뒤에 `키=값`으로 덮어쓴다: `supersaw cut=6000 rev=0.3`.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Osc {
    Saw,
    Pulse,
    Tri,
    Sine,
    Fm,
    Noise,
    Table,
    Sync,
    String,
    /// 모음과 자음을 부르는 목소리.
    Sing,
    Singer,
    /// 활로 켜는 현.
    Bow,
    /// 해머가 때리는 현.
    Hammer,
    /// 모음으로 길게 노래하는 성악가.
    Vocal,
}

impl Osc {
    /// 서로 바꿔 끼울 수 있는 파형(`wave`). 줄, 활, 목소리는 소리 내는 법이 달라 끼지 않는다.
    pub const PLAIN: [Osc; 6] = [Osc::Saw, Osc::Pulse, Osc::Tri, Osc::Sine, Osc::Sync, Osc::Fm];
}

/// 목소리마다 하나씩 있는 필터의 꼴. `cut`과 `res`가 움직인다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Filter {
    Low,
    /// 두 번 거르는 가파른 로우패스(24 dB/옥타브).
    Steep,
    Band,
    High,
    Notch,
    /// 짧은 되먹임. `cut`의 음높이로 울린다.
    Comb,
    /// 다이오드 사다리. 공명을 올리면 우는 애시드 베이스의 필터.
    Diode,
}

impl Filter {
    /// `flt`가 부르는 차례.
    pub const ALL: [Filter; 7] = [Filter::Low, Filter::Steep, Filter::Band, Filter::High, Filter::Notch, Filter::Comb, Filter::Diode];
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drum {
    Kick,
    Snare,
    Clap,
    Hat,
    Open,
    Crash,
    Tom,
    Shaker,
    Riser,
    Swell,
    Thud,
    Dust,
    Rim,
    Tick,
    Stomp,
    Smack,
    /// 네 박 음악의 단단한 킥.
    Bang,
    Crunch,
    Snap,
    Metal,
    Metalo,
    Ride,
    Cow,
    Conga,
    Chipk,
    Chips,
    Chiph,
    Boom,
    /// 두드리는 소리가 또렷하고 꼬리가 짧은 킥.
    Knock,
    /// 여러 겹이 함께 터지는 두꺼운 스네어.
    Fat,
    /// 통의 울림이 여럿인 진짜 북 같은 스네어.
    Skin,
}

macro_rules! params {
    ($($name:ident = $default:expr, $about:expr;)*) => {
        #[derive(Clone, Debug)]
        pub struct Patch {
            pub preset: String,
            pub osc: Osc,
            pub drum: Option<Drum>,
            pub filter: Filter,
            $(pub $name: f32,)*
        }

        impl Patch {
            pub fn get(&self, key: &str) -> Option<f32> {
                match key {
                    $(stringify!($name) => Some(self.$name),)*
                    _ => None,
                }
            }

            fn new() -> Patch {
                Patch { preset: String::new(), osc: Osc::Saw, drum: None, filter: Filter::Low, $($name: $default,)* }
            }

            pub fn set(&mut self, key: &str, v: f32) -> bool {
                match key {
                    $(stringify!($name) => self.$name = v,)*
                    _ => return false,
                }
                true
            }
        }

        /// 설정 이름과 설명.
        pub const PARAMS: &[(&str, &str)] = &[$((stringify!($name), $about),)*];
    };
}

params! {
    uni = 1.0, "겹치는 파형 수 1~8";
    det = 0.0, "겹친 파형의 벌어짐(센트)";
    spread = 0.0, "좌우 폭 0~1";
    duty = 0.5, "펄스 폭";
    pwm = 0.0, "펄스 폭 흔들림";
    sub = 0.0, "한 옥타브 아래 사인";
    air = 0.0, "섞는 잡음";
    ratio = 1.0, "FM 변조비";
    index = 0.0, "FM 깊이";
    idxd = 0.3, "FM 깊이의 감쇠(초)";
    idxs = 0.0, "감쇠 뒤 남는 FM 깊이 비율";
    ratio2 = 1.0, "둘째 FM 변조비(타격음)";
    index2 = 0.0, "둘째 FM 깊이";
    pos = 0.0, "table: 파형표의 자리 0~1(사인 → 세모 → 네모 → 톱니 → 아 → 이 → 종 → 디지털)";
    sync = 2.0, "sync: 묶인 파형이 도는 배수 1~12. idxd·idxs로 줄어든다";
    damp = 0.4, "string: 줄이 어두워지는 정도 0~1. 울림의 길이는 d. hammer: 해머의 천 0(단단함)~1(두꺼움)";
    fold = 0.0, "넘친 파형을 접는 왜곡 0~1";
    a = 0.003, "어택(초)";
    d = 0.2, "디케이(초)";
    s = 0.7, "서스테인 0~1";
    r = 0.12, "릴리스(초)";
    cut = 18000.0, "로우패스(Hz). 타악에도 듣는다";
    res = 0.0, "공명 0~1";
    env = 0.0, "필터 엔벌로프(옥타브)";
    envd = 0.25, "필터 엔벌로프 감쇠(초)";
    hp = 0.0, "하이패스(Hz)";
    vib = 0.0, "비브라토(센트)";
    vibr = 5.6, "비브라토 속도(Hz)";
    vibd = 0.25, "비브라토가 시작되는 때(초)";
    penv = 0.0, "시작 음높이 차(반음)";
    pdec = 0.03, "음높이 감쇠(초)";
    glide = 0.045, "이어지는 음의 미끄러짐(초)";
    oct = 0.0, "옥타브 이동";
    gate = 0.96, "음 길이 비율";
    gain = -9.0, "음량(dB)";
    pan = 0.0, "좌우 -1~1";
    rev = 0.0, "리버브";
    dly = 0.0, "딜레이";
    cho = 0.0, "코러스";
    duck = 0.0, "킥에 눌리는 정도 0~1";
    drive = 0.0, "왜곡 0~1";
    amp = 0.0, "기타 앰프와 스피커 통 0~1. 0.2 살짝 거칠게, 0.8 꽉 찬 디스토션. string과 함께";
    wdep = 0.0, "워블(@)이 닫는 깊이(옥타브)";
    grit = 0.0, "필터 앞에서 음마다 거는 왜곡 0~1";
    ott = 0.0, "다대역 압축 0~1. 꽉 찬 요즘 소리";
    form = 0.0, "모음 필터를 섞는 정도 0~1(워블을 따라 우-아-이로 변한다)";
    late = 0.0, "박보다 늦게 치는 정도(밀리초)";
    loose = 3.0, "음마다 흩어지는 정도(밀리초)";
    trem = 0.0, "좌우로 오가는 트레몰로 0~1";
    bare = 0.0, "1이면 다섯 음 이상의 코드에서 5음 대신 근음을 뺀다(베이스가 칠 때)";
    ring = 0.0, "링 모듈레이터의 주파수(Hz). 쇳소리. 0이면 끔";
    crush = 0.0, "비트크러셔 0~1";
    pha = 0.0, "페이저를 섞는 정도 0~1";
    phat = 32.0, "페이저 한 바퀴의 길이(칸)";
    phaf = 0.5, "페이저의 되먹임(울림) 0~0.9";
    fla = 0.0, "플랜저를 섞는 정도 0~1";
    flat = 64.0, "플랜저 한 바퀴의 길이(칸)";
    flaf = 0.6, "플랜저의 되먹임 0~0.9";
    chop = 0.0, "소리를 끊는 게이트의 깊이 0~1";
    chopt = 2.0, "게이트 한 번의 길이(칸). 앞 절반만 열린다";
    del = 0.0, "이 파트만의 좌우 딜레이. 칠 때는 물러나고 쉴 때 드러난다";
    delt = 3.0, "그 딜레이의 간격(칸)";
    delf = 0.4, "그 딜레이가 되풀이되는 정도 0~0.9";
    live = 0.0, "타악을 칠 때마다 새로 만드는 정도 0~1. 세기에 따라 밝기도 달라진다";
    tune = 0.0, "타악의 높이(반음). live와 함께";
    jp = 0.0, "1이면 겹친 톱니를 고르지 않게 벌린다(det는 가장 바깥 겹)";
    acc = 0.0, "센 음(!)에서 필터가 더 열리는 정도 0~1";
    coarse = 0.0, "파형을 계단으로 만든다(계단 수). 게임기 삼각파는 16";
    plt = 0.0, "판 리버브로 보내는 정도";
    gat = 0.0, "문 닫는 잔향으로 보내는 정도";
    shim = 0.0, "한 옥타브씩 올라가며 피어나는 잔향으로 보내는 정도";
    amb = 1.0, "작은 방(room)으로 보내는 정도";
    rum = 0.0, "킥의 낮은 울림을 만드는 정도(테크노)";
    lp = 0.0, "이 파트 전체에 거는 가파른 로우패스(Hz). 0이면 끔. 손잡이로 돌리라고 있다";
    lpq = 0.0, "그 로우패스의 공명 0~1";
    vol = 0.0, "gain에 더하는 음량(dB). 믹싱을 건드리지 않고 올리고 내린다";
    husk = 0.2, "singer, vocal: 숨소리, bow: 활이 긁는 소리 0~1";
    bite = 1.0, "hammer: 나무통을 두드리는 소리 0~3";
    body = 1.0, "bow: 울림통. 1 바이올린, 0.8 비올라, 0.45 첼로";
    warm = 0.0, "hammer: 낮은 배음을 북돋는 정도(dB)";
    act = 0.0, "singer: 1이면 성우처럼 또렷하게 부른다";
    ah = 1.0, "vocal: 입을 벌린 정도 0(우)~0.5(오)~1(아). 음 뒤에 =a =o =u를 붙이면 그 음만 바꾼다";
    throat = 1.0, "singer, vocal: 목의 크기. 1보다 크면 어린 목소리, 작으면 굵은 목소리";
    mud = 0.0, "330 Hz 언저리의 이득(dB). 뭉치면 내린다";
    pres = 0.0, "3.2 kHz 언저리의 이득(dB). 올리면 앞으로 나온다";
    shine = 0.0, "7.5 kHz 위의 이득(dB)";
    front = 0.0, "1이면 이 파트가 주인공이다. give를 적은 파트가 비켜 준다";
    give = 0.0, "주인공이 울리는 동안 2 kHz 언저리를 비켜 주는 정도 0~1(9 dB까지)";
    flt = -1.0, "필터의 꼴: 0 low 1 steep 2 band 3 high 4 notch 5 comb 6 diode. 연주 중에 바꿀 때 쓴다";
    wave = -1.0, "파형: 0 saw 1 pulse 2 tri 3 sine 4 sync 5 fm. 연주 중에 바꿀 때 쓴다";
    center = 64.0, "* 로 짚는 화음의 중심 음(MIDI)";
}

/// (이름, 설정, 설명). 순서가 음색 견본의 순서다.
pub const PRESETS: &[(&str, &str, &str)] = &[
    ("supersaw", "saw uni=7 det=16 spread=0.9 a=0.004 d=0.5 s=0.8 r=0.2 cut=8500 env=0.6 envd=0.4 hp=180 rev=0.26 dly=0.12 duck=0.5 gain=-10", "퓨처베이스·애니송 화음"),
    ("lead", "saw uni=3 det=9 spread=0.5 a=0.004 d=0.3 s=0.8 r=0.14 cut=5500 res=0.15 env=0.9 vib=16 hp=200 rev=0.2 dly=0.24 gain=-9", "노래하는 신스 리드"),
    ("chip", "pulse duty=0.25 a=0.001 d=0.12 s=0.72 r=0.04 vib=14 vibd=0.18 cut=12000 hp=150 rev=0.08 dly=0.18 gain=-12", "게임기 펄스 리드"),
    ("chiparp", "pulse duty=0.125 a=0.001 d=0.09 s=0.25 r=0.03 cut=11000 gate=0.7 hp=200 rev=0.1 dly=0.2 gain=-14", "게임기 아르페지오"),
    ("tri", "tri a=0.002 d=0.2 s=0.85 r=0.05 vib=10 rev=0.12 gain=-8", "둥근 삼각파"),
    ("epiano", "fm ratio=1 index=1.1 idxd=0.7 idxs=0.15 ratio2=14 index2=0.35 a=0.002 d=1.4 s=0.12 r=0.22 cut=9000 cho=0.45 hp=110 rev=0.2 duck=0.2 gain=-9", "FM 전기피아노"),
    ("bell", "fm ratio=4 index=1.0 idxd=0.45 idxs=0.05 ratio2=7 index2=0.3 a=0.001 d=0.9 s=0 r=0.5 cut=14000 hp=300 rev=0.38 dly=0.26 gain=-13", "반짝이는 FM 벨"),
    ("musicbox", "fm ratio=4 index=0.7 idxd=0.12 ratio2=11 index2=0.25 a=0.001 d=0.6 s=0 r=0.4 hp=250 rev=0.36 dly=0.12 gain=-10", "오르골"),
    ("pluck", "saw uni=3 det=8 spread=0.7 a=0.001 d=0.26 s=0 r=0.16 cut=900 env=3.4 envd=0.13 res=0.22 hp=200 rev=0.24 dly=0.28 duck=0.3 gain=-8", "짧게 튀는 플럭"),
    ("strings", "saw uni=6 det=13 spread=1 a=0.09 d=0.5 s=0.85 r=0.35 cut=4200 env=0.3 hp=220 vib=6 rev=0.42 duck=0.35 gain=-13", "신스 스트링"),
    ("pad", "saw uni=5 det=11 spread=1 a=0.3 d=1 s=0.85 r=0.7 cut=1800 env=0.7 envd=1.5 hp=160 air=0.02 cho=0.4 rev=0.5 duck=0.4 gain=-13", "넓은 패드"),
    ("bass", "saw uni=2 det=5 sub=0.8 a=0.002 d=0.25 s=0.75 r=0.05 cut=420 env=2.6 envd=0.16 res=0.18 drive=0.35 duck=0.55 center=40 gain=-7", "묵직한 신스 베이스"),
    ("slap", "fm ratio=1 index=2.4 idxd=0.11 idxs=0.22 ratio2=3 index2=0.9 sub=0.45 a=0.001 d=0.35 s=0.5 r=0.04 cut=5200 drive=0.3 duck=0.3 center=40 gain=-8", "튕기는 FM 베이스"),
    ("rhodes", "fm ratio=1 index=0.42 idxd=1.1 idxs=0.35 ratio2=14 index2=0.012 a=0.028 d=2.6 s=0.3 r=0.4 cut=1700 env=0.15 envd=0.5 trem=0.35 cho=0.18 hp=120 rev=0.16 duck=0.25 loose=9 bare=1 center=62 gain=-9", "따뜻한 로즈 피아노"),
    ("vibes", "fm ratio=4 index=0.28 idxd=0.18 ratio2=10 index2=0.12 a=0.002 d=1.5 s=0 r=0.7 cut=4200 trem=0.3 hp=180 rev=0.34 dly=0.2 loose=8 gain=-10", "둥근 비브라폰"),
    ("flute", "tri uni=1 a=0.05 d=0.4 s=0.75 r=0.16 cut=1900 air=0.05 vib=14 vibd=0.3 glide=0.07 hp=220 rev=0.3 dly=0.16 loose=10 gain=-11", "숨 섞인 플루트"),
    ("round", "sine sub=0.25 a=0.006 d=0.7 s=0.6 r=0.07 drive=0.4 duck=0.3 late=6 loose=5 center=40 gain=-6", "둥근 손가락 베이스"),
    ("sub", "sine a=0.004 d=0.3 s=1 r=0.05 gate=0.98 duck=0.8 center=34 gain=-8", "덥스텝 서브 베이스"),
    ("wobble", "saw uni=5 det=14 spread=0.6 a=0.002 d=0.3 s=0.95 r=0.04 cut=5200 res=0.35 wdep=5 grit=0.35 hp=90 drive=0.35 duck=0.8 center=40 gain=-10", "워블 베이스"),
    ("growl", "fm ratio=1 uni=4 det=20 spread=0.9 index=3.6 idxd=1 idxs=0.8 ratio2=3 index2=1.4 a=0.002 d=0.3 s=0.95 r=0.04 cut=8500 wdep=2.5 grit=0.85 form=0.7 hp=100 ott=1 duck=0.85 center=40 gain=-10", "으르렁거리는 베이스"),
    ("reese", "saw uni=6 det=24 spread=1 a=0.004 d=0.3 s=1 r=0.06 cut=3200 res=0.2 wdep=3 grit=0.45 hp=110 ott=0.8 duck=0.85 center=40 gain=-12", "넓게 휘도는 저음 겹톱니"),
    ("wall", "saw uni=8 det=12 spread=1 a=0.005 d=0.5 s=0.85 r=0.045 cut=2600 env=0.7 envd=0.35 sub=0.3 hp=120 ott=0.25 duck=1 rev=0.05 center=62 gain=-10", "드롭의 넓은 화음 벽"),
    ("vox", "saw uni=5 det=13 spread=0.7 a=0.012 d=0.3 s=0.85 r=0.12 cut=6500 wdep=0.6 form=0.72 penv=-1.5 pdec=0.09 glide=0.09 hp=220 ott=0.6 duck=0.35 rev=0.34 dly=0.3 gain=-10", "잘라 붙인 목소리 같은 신스(@1과 함께)"),
    ("keyspace", "fm ratio=1 index=0.7 idxd=0.5 idxs=0.1 ratio2=3 index2=0.15 a=0.004 d=1.8 s=0 r=0.9 cut=3000 hp=200 rev=0.7 dly=0.25 loose=8 gain=-11", "멀리서 울리는 건반"),
    ("screech", "saw uni=3 det=22 spread=0.7 a=0.002 d=0.2 s=0.9 r=0.04 cut=9000 res=0.55 wdep=2.5 grit=0.5 form=0.5 penv=7 pdec=0.12 hp=300 drive=0.3 duck=0.6 rev=0.1 gain=-13", "날카로운 응답 신스"),
    ("acid", "saw steep a=0.002 d=0.3 s=0.5 r=0.03 cut=320 res=0.82 env=3 envd=0.16 glide=0.06 drive=0.45 duck=0.3 center=45 gain=-9", "찌르르 우는 베이스(~로 이어 미끄러뜨린다)"),
    ("prism", "table pos=0.35 uni=4 det=10 spread=0.9 a=0.01 d=0.5 s=0.8 r=0.25 cut=9000 hp=160 rev=0.25 duck=0.4 gain=-11", "파형이 변하는 웨이브테이블(lfo pos와 함께)"),
    ("scream", "sync sync=6 idxd=0.35 idxs=0.3 uni=2 det=8 spread=0.5 a=0.002 d=0.4 s=0.8 r=0.08 cut=11000 hp=180 vib=12 rev=0.15 dly=0.15 gain=-11", "찢고 나오는 싱크 리드"),
    ("anthem", "saw uni=7 det=13 spread=0.75 a=0.006 d=0.6 s=0.8 r=0.09 cut=5200 env=0.7 envd=0.25 hp=240 vib=10 vibd=0.3 glide=0.05 ott=0.3 duck=0.35 rev=0.16 gain=-10", "드롭에서 노래하는 넓은 겹톱니"),
    ("core", "saw uni=2 det=4 a=0.004 d=0.5 s=0.8 r=0.07 cut=3000 env=0.5 hp=200 vib=10 vibd=0.3 glide=0.05 duck=0.35 gain=-13", "리드 가운데를 채우는 심지(겹으로)"),
    ("sheen", "saw uni=7 det=18 spread=1 a=0.01 d=0.4 s=0.6 r=0.1 oct=1 cut=8000 hp=1200 vib=10 vibd=0.3 duck=0.35 rev=0.25 gain=-18", "리드 위의 얇은 윤기(겹으로)"),
    ("spark", "saw uni=6 det=11 spread=0.8 a=0.002 d=0.4 s=0.3 r=0.16 cut=1500 env=2.2 envd=0.2 hp=220 duck=0.3 rev=0.2 gain=-9", "또렷하게 튀는 리드"),
    ("chime", "fm ratio=2 index=0.8 idxd=0.25 idxs=0.1 ratio2=7 index2=0.15 a=0.002 d=0.7 s=0.2 r=0.25 hp=300 duck=0.3 rev=0.3 gain=-14", "부드러운 종(겹으로)"),
    ("velvet", "pulse duty=0.5 uni=3 det=7 spread=0.4 a=0.01 d=0.4 s=0.85 r=0.08 cut=2600 env=0.5 envd=0.2 hp=180 vib=16 vibd=0.22 glide=0.06 drive=0.15 duck=0.3 rev=0.18 gain=-11", "둥글고 속이 빈 네모파 리드"),
    ("b808", "sine a=0.002 d=1.4 s=0.3 r=0.08 penv=14 pdec=0.02 glide=0.09 drive=0.55 duck=0.2 center=36 gain=-7", "트랩의 길게 우는 808 베이스(~로 미끄러뜨린다)"),
    ("bloom", "saw uni=8 det=14 spread=1 a=0.008 d=0.5 s=0.85 r=0.06 cut=6500 wdep=2.4 penv=-1 pdec=0.09 hp=170 ott=0.35 duck=0.8 rev=0.14 center=64 gain=-11", "숨 쉬듯 출렁이는 퓨처 베이스 화음(@와 함께)"),
    ("bang", "bang live=0.4 gain=-3", "네 박 음악의 단단한 킥"),
    ("knock", "knock live=0.4 gain=-3", "두드리는 소리가 또렷하고 꼬리가 짧은 킥(하우스·트랜스)"),
    ("fat", "fat live=0.5 gain=-4", "여러 겹이 함께 터지는 두꺼운 스네어(드롭)"),
    ("skin", "skin live=1 gain=-5", "진짜 북 같은 스네어(드럼앤베이스·브레이크). 여린 음이 살아 있다"),
    ("crunch", "crunch live=0.3 gain=-4", "찌그러진 하드코어 킥"),
    ("snap", "snap live=0.7 gain=-4", "세기에 따라 밝아지는 스네어"),
    ("metal", "metal live=0.8 pan=0.1 gain=-8", "쇳소리 닫힌 하이햇"),
    ("metalo", "metalo live=0.6 pan=0.1 gain=-10", "쇳소리 열린 하이햇"),
    ("ride", "ride live=0.3 pan=-0.2 rev=0.08 gain=-12", "라이드 심벌"),
    ("cow", "cow live=0.4 pan=0.2 gain=-10", "카우벨"),
    ("conga", "conga live=0.8 pan=-0.2 rev=0.1 gain=-8", "콩가(tune으로 높이)"),
    ("chipk", "chipk gain=-6", "게임기 킥"),
    ("chips", "chips gain=-8", "게임기 스네어"),
    ("chiph", "chiph gain=-12", "게임기 하이햇"),
    ("boom", "boom rev=0.4 gain=-8", "구간이 바뀔 때 떨어지는 낮은 충격음"),
    ("super", "saw uni=7 det=19 jp=1 spread=1 a=0.003 d=0.6 s=0.85 r=0.16 cut=10500 env=0.4 envd=0.2 hp=220 plt=0.3 del=0.22 duck=0.5 gain=-12", "트랜스의 넓은 톱니 리드"),
    ("gem", "saw uni=2 det=9 spread=0.7 a=0.001 d=0.22 s=0 r=0.12 steep cut=650 env=3.4 envd=0.14 res=0.25 hp=180 plt=0.22 del=0.45 duck=0.4 gain=-9", "트랜스의 뜯는 아르페지오"),
    ("roll", "saw uni=2 det=6 sub=0.6 a=0.002 d=0.12 s=0.35 r=0.03 steep cut=330 env=2.3 envd=0.09 res=0.15 gate=0.5 duck=0.9 center=38 gain=-8", "굴러가는 트랜스 베이스"),
    ("silver", "saw diode a=0.002 d=0.45 s=0.25 r=0.02 cut=480 res=0.82 env=2.4 envd=0.22 acc=0.8 glide=0.06 gate=0.6 drive=0.55 hp=70 del=0.18 duck=0.35 center=45 gain=-10", "다이오드 필터로 우는 애시드 신스"),
    ("box", "pulse duty=0.5 diode a=0.002 d=0.4 s=0.25 r=0.02 cut=520 res=0.74 env=2.2 envd=0.2 acc=0.8 glide=0.06 gate=0.6 drive=0.5 hp=80 del=0.2 duck=0.35 center=48 gain=-11", "네모파 애시드 신스"),
    ("stab", "saw uni=4 det=14 spread=0.8 band a=0.001 d=0.16 s=0 r=0.09 cut=900 res=0.35 env=1.2 envd=0.1 hp=200 drive=0.3 plt=0.2 del=0.5 delf=0.6 duck=0.4 gain=-9", "어두운 테크노의 화음 찌르기"),
    ("organ", "fm ratio=2 index=0.9 idxd=0.18 idxs=0.45 ratio2=1 index2=0.35 sub=0.2 a=0.002 d=0.35 s=0.55 r=0.05 cut=5200 drive=0.25 hp=110 plt=0.12 duck=0.25 gain=-10", "하우스의 단단한 오르간"),
    ("coil", "pulse uni=2 det=5 sub=0.5 a=0.001 d=0.16 s=0.3 r=0.03 steep cut=420 env=2.6 envd=0.12 res=0.32 gate=0.8 cho=0.12 duck=0.35 center=38 gain=-8", "한 음마다 뺙 하고 튀는 옥타브 베이스"),
    ("tine", "fm uni=3 det=6 spread=0.9 ratio=1 index=0.8 idxd=0.45 idxs=0.22 ratio2=14 index2=0.05 a=0.003 d=0.9 s=0.28 r=0.12 cut=4200 cho=0.3 drive=0.12 hp=130 plt=0.2 del=0.18 duck=0.35 bare=1 gain=-10", "하우스의 넓고 따뜻한 전기피아노"),
    ("plum", "saw sub=0.9 a=0.003 d=0.16 s=0.4 r=0.025 steep cut=270 env=1.9 envd=0.12 res=0.2 gate=0.72 drive=0.45 duck=0.9 center=38 gain=-8", "짧게 끊어 튀는 하우스 베이스"),
    ("soar", "saw uni=7 det=20 jp=1 spread=1 a=0.004 d=0.7 s=0.85 r=0.14 cut=7000 env=0.5 envd=0.2 hp=190 cho=0.15 plt=0.4 del=0.3 duck=0.4 gain=-12", "두껍고 넓게 나는 트랜스 리드"),
    ("glow", "pulse uni=4 det=9 spread=0.7 pwm=0.18 a=0.01 d=0.5 s=0.85 r=0.2 glide=0.06 vib=20 vibd=0.35 cut=3600 env=0.7 envd=0.3 hp=170 cho=0.3 drive=0.15 plt=0.36 del=0.34 duck=0.12 gain=-11", "네온빛으로 번지는 넓은 네모파 리드"),
    ("fog", "noise band a=0.6 d=1 s=1 r=1.2 cut=600 res=0.45 hp=260 plt=0.5 duck=0.6 gain=-20", "창고를 채우는 넓은 바람(음높이 없음)"),
    ("drone", "saw uni=6 det=15 spread=1 steep a=0.5 d=1 s=0.9 r=0.8 cut=500 res=0.2 hp=140 drive=0.2 pha=0.4 phat=128 plt=0.45 duck=0.75 gain=-14", "테크노 뒤에서 천천히 도는 어두운 울림"),
    ("mew", "fm ratio=1 index=3.2 idxd=0.09 idxs=0.25 ratio2=2 index2=0.8 sub=0.4 a=0.001 d=0.2 s=0.4 r=0.03 gate=0.75 cut=4200 drive=0.4 duck=0.35 center=40 gain=-8", "뮹 하고 튀는 유로비트 베이스"),
    ("donk", "fm ratio=1.5 index=4 idxd=0.045 idxs=0.08 ratio2=0.5 index2=1.2 a=0.001 d=0.13 s=0.12 r=0.03 gate=0.7 penv=5 pdec=0.03 cut=5200 drive=0.35 duck=0.3 center=42 gain=-7", "통 하고 튀는 엇박 베이스"),
    ("neon", "saw uni=3 det=8 spread=0.35 a=0.012 d=0.5 s=0.85 r=0.18 glide=0.06 vib=24 vibd=0.38 vibr=5.4 cut=4200 env=0.6 envd=0.3 hp=190 cho=0.2 drive=0.2 plt=0.32 del=0.32 delt=3 duck=0.12 gain=-10", "밤길의 노래하는 리드(~로 음을 구부린다)"),
    ("ember", "saw steep uni=3 det=7 spread=0.45 sub=0.12 a=0.012 d=0.5 s=0.75 r=0.16 cut=1500 env=1.5 envd=0.28 res=0.12 glide=0.05 vib=14 vibd=0.35 drive=0.3 cho=0.22 hp=170 plt=0.25 del=0.22 duck=0.3 gain=-10", "따뜻한 아날로그 리드"),
    ("dusk", "saw steep uni=4 det=10 spread=0.9 a=0.003 d=0.42 s=0.22 r=0.2 cut=900 env=2.1 envd=0.2 res=0.14 drive=0.25 cho=0.35 hp=150 plt=0.18 del=0.2 duck=0.45 gain=-10", "딥 하우스의 둥근 화음"),
    ("cellar", "saw steep uni=2 det=4 sub=0.55 a=0.002 d=0.3 s=0.45 r=0.05 cut=260 env=2.2 envd=0.17 res=0.2 drive=0.4 acc=0.5 gate=0.85 duck=0.5 center=38 gain=-8", "아날로그 필터로 우는 하우스 베이스"),
    ("aurora", "saw steep uni=8 det=15 spread=1 sub=0.08 a=0.006 d=0.6 s=0.85 r=0.2 cut=4600 env=0.8 envd=0.3 drive=0.15 cho=0.28 hp=190 plt=0.3 del=0.18 duck=0.5 gain=-11", "따뜻하고 두꺼운 겹톱니(날카롭지 않은 트랜스·퓨처 화음)"),
    ("lantern", "fm ratio=2 uni=3 det=6 spread=0.8 index=0.9 idxd=0.35 idxs=0.12 ratio2=5 index2=0.22 sub=0.1 a=0.003 d=1.1 s=0.1 r=0.45 cut=3600 env=0.6 envd=0.2 drive=0.2 cho=0.3 trem=0.15 hp=170 plt=0.35 del=0.3 gain=-10", "어둡고 두꺼운 종(트랩·드럼앤베이스의 가락)"),
    ("breath", "fm ratio=2 index=0.4 idxd=0.1 idxs=0.35 ratio2=1 index2=0.5 air=0.05 a=0.035 d=0.4 s=0.8 r=0.14 penv=-0.7 pdec=0.06 cut=2600 env=0.8 envd=0.12 vib=22 vibd=0.32 vibr=5.1 glide=0.06 drive=0.2 hp=220 plt=0.35 del=0.25 gain=-10", "숨과 떨림이 있는 관악기"),
    ("pone", "pulse duty=0.25 a=0.001 d=0.25 s=0.6 r=0.02 vib=18 vibd=0.22 vibr=6 glide=0.03 gain=-12", "게임기 첫째 펄스"),
    ("ptwo", "pulse duty=0.5 a=0.001 d=0.18 s=0.5 r=0.02 gain=-15", "게임기 둘째 펄스"),
    ("ptri", "tri coarse=16 a=0.001 d=0.1 s=1 r=0.01 gate=0.92 center=43 gain=-8", "게임기 삼각파 베이스"),
    ("diva", "sing uni=2 det=6 spread=0.35 a=0.008 d=0.25 s=0.88 r=0.06 glide=0.045 vib=26 vibd=0.3 vibr=5.7 hp=190 drive=0.12 ott=0.45 duck=0.12 plt=0.22 del=0.16 gain=-10", "모음과 자음을 부르는 전자 목소리(~로 잇는다)"),
    ("idol", "singer a=0.004 d=0.2 s=1 r=0.05 glide=0.05 vib=38 vibd=0.28 vibr=5.6 loose=0 hp=170 plt=0.26 del=0.14 gain=-10", "가사를 부르는 목소리. 음 뒤에 =ra처럼 음절을 붙인다"),
    ("heroine", "singer act=1 a=0.004 d=0.2 s=1 r=0.06 glide=0.045 vib=30 vibd=0.32 vibr=5.8 husk=0.6 loose=0 hp=170 plt=0.2 del=0.12 gain=-15.7", "성우처럼 또렷하게 가사를 부르는 목소리"),
    ("chops", "sing uni=3 det=11 spread=0.8 a=0.004 d=0.16 s=0.6 r=0.07 glide=0.03 penv=-2 pdec=0.05 hp=260 ott=0.5 duck=0.35 plt=0.35 del=0.3 gain=-11", "잘라 붙인 목소리 조각"),
    ("violin", "bow a=0.03 r=0.2 vib=30 vibr=5.7 vibd=0.2 glide=0.075 husk=0.3 loose=4 hp=150 mud=1.5 pres=-3.5 rev=0.38 plt=0.3 gain=-6", "홀로 노래하는 바이올린. ~로 이으면 활을 떼지 않는다"),
    ("violins", "bow uni=6 det=9 spread=0.9 a=0.06 r=0.28 vib=20 vibr=5.6 vibd=0.15 glide=0.06 husk=0.22 loose=8 hp=150 rev=0.3 plt=0.25 gain=-8", "여럿이 함께 켜는 바이올린"),
    ("cello", "bow body=0.45 a=0.045 r=0.2 vib=20 vibr=5.2 vibd=0.22 glide=0.08 husk=0.2 loose=6 hp=50 rev=0.2 plt=0.18 gain=-6", "낮게 노래하는 첼로"),
    ("choir", "sing uni=6 det=16 spread=1 a=0.12 d=0.6 s=0.9 r=0.35 hp=200 vib=9 duck=0.35 plt=0.6 gain=-15", "멀리서 받치는 합창"),
    ("phonk", "fm ratio=1.48 index=1.5 idxd=0.12 idxs=0.55 ratio2=2.96 index2=0.7 a=0.001 d=0.3 s=0.12 r=0.09 cut=5200 hp=330 drive=0.55 plt=0.14 del=0.2 gain=-11", "음을 가진 카우벨 가락"),
    ("crunchy", "saw uni=2 det=9 spread=0.9 a=0.002 d=0.5 s=0.8 r=0.04 cut=3600 hp=130 grit=0.9 drive=0.35 gate=0.86 gain=-14", "근음과 5음을 긁는 전기 기타 자리"),
    ("soprano", "vocal a=0.05 r=0.3 vib=75 vibr=5.6 vibd=0.18 glide=0.13 husk=0.3 loose=4 hp=140 rev=0.2 plt=0.16 gain=-6", "가사 없이 노래하는 소프라노"),
    ("sopranos", "vocal uni=6 det=10 spread=0.9 ah=0.8 a=0.11 r=0.45 vib=45 vibr=5.4 vibd=0.25 glide=0.12 husk=0.4 loose=8 hp=160 rev=0.45 plt=0.4 gain=-9", "여럿이 함께 부르는 소프라노"),
    ("guitar", "string damp=0.18 det=1.5 spread=0 a=0.001 d=2.2 s=1 r=0.05 amp=0.75 loose=5 gain=-20", "앰프에 꽂아 일그러뜨린 전기 기타. 근음과 5음으로 친다"),
    ("jangle", "string damp=0.12 det=2.5 spread=0.3 a=0.001 d=2 s=1 r=0.12 amp=0.16 cho=0.2 loose=6 rev=0.1 plt=0.1 gain=-9", "맑게 튕기는 전기 기타"),
    ("picked", "string damp=0.5 det=0.6 spread=0 a=0.001 d=2.4 s=1 r=0.05 cut=420 env=2.2 envd=0.09 drive=0.5 hp=32 duck=0.25 loose=4 gain=2", "피크로 튕기는 전기 베이스"),
    ("piano", "hammer damp=0.05 det=0.9 spread=0.6 d=1 s=1 r=0.3 loose=6 hp=80 mud=-3 rev=0.14 plt=0.14 gain=-6", "그랜드피아노"),
    ("hush", "hammer damp=0.85 det=0.7 spread=0.5 warm=4 bite=1.4 d=1 s=1 r=0.5 loose=9 rev=0.3 plt=0.15 gain=-5", "천을 덧댄 여리고 두툼한 피아노"),
    ("grand", "string damp=0.3 det=2 spread=0.5 a=0.001 d=1.5 s=1 r=0.16 cut=6500 hp=90 plt=0.12 gain=-8", "밝은 피아노 자리의 현"),
    ("finger", "string damp=0.42 a=0.001 d=0.9 s=1 r=0.05 sub=0.35 cut=3200 drive=0.35 center=40 gain=-7", "손가락으로 뜯는 전기 베이스"),
    ("talker", "sing uni=4 det=17 spread=0.7 a=0.002 d=0.3 s=0.95 r=0.02 cut=7500 wdep=2.6 grit=0.9 hp=95 ott=1 duck=0.85 center=40 gain=-12", "모음으로 말하는 베이스(@와 함께)"),
    ("zap", "pulse uni=3 det=16 spread=0.6 a=0.001 d=0.28 s=0.55 r=0.02 cut=5200 wdep=2 penv=17 pdec=0.06 grit=0.7 hp=95 ott=0.8 duck=0.8 center=40 gain=-12", "위에서 내리꽂는 베이스"),
    ("bite", "fm ratio=1 uni=3 det=14 spread=0.8 index=4 idxd=0.5 idxs=0.6 ratio2=5 index2=2.2 a=0.001 d=0.3 s=0.85 r=0.02 cut=9000 wdep=2.2 grit=0.75 hp=95 ott=1 duck=0.8 center=40 gain=-12", "쇳소리로 무는 FM 베이스"),
    ("tear", "saw uni=8 det=30 spread=1 a=0.002 d=0.3 s=0.95 r=0.02 cut=6800 res=0.3 wdep=3.4 grit=0.95 form=0.35 hp=100 ott=1 cho=0.2 duck=0.85 center=40 gain=-12", "넓게 찢어지는 겹톱니 베이스(@와 함께)"),
    ("gargle", "saw uni=3 det=12 spread=0.9 comb a=0.002 d=0.3 s=0.95 r=0.02 cut=1100 res=0.72 wdep=2.6 grit=0.9 hp=95 ott=1 duck=0.85 center=40 gain=-13", "빗살 필터가 훑고 지나가는 베이스(@와 함께)"),
    ("clank", "table pos=0.8 uni=4 det=15 spread=1 a=0.001 d=0.28 s=0.7 r=0.02 cut=7500 res=0.2 wdep=2.2 penv=12 pdec=0.05 grit=0.8 hp=95 ott=1 duck=0.8 center=40 gain=-12", "디지털 파형이 부서지는 베이스(lfo pos와 함께)"),
    ("gust", "noise band a=0.3 d=1 s=1 r=0.03 cut=1000 res=0.35 hp=200 plt=0.1 gain=-20", "빌드에서 차오르는 바람(lfo cut과 gain으로 올린다)"),
    ("harp", "string damp=0.25 a=0.001 d=2.2 s=1 r=0.5 det=4 spread=0.7 hp=100 rev=0.3 gain=-7", "맑은 하프"),
    ("koto", "string damp=0.12 a=0.001 d=1.1 s=1 r=0.25 det=3 spread=0.4 penv=0.35 pdec=0.05 hp=160 rev=0.22 dly=0.1 gain=-7", "고토처럼 단단한 현"),
    ("nylon", "string damp=0.62 a=0.002 d=1.4 s=1 r=0.18 det=2 spread=0.3 hp=80 rev=0.14 loose=9 gain=-6", "부드러운 나일론 기타"),
    ("felt", "string damp=0.55 det=3 spread=0.5 a=0.012 d=2.2 s=1 r=0.9 cut=1400 hp=110 rev=0.4 plt=0.15 shim=0.12 loose=9 gain=-8", "천을 덧댄 것처럼 여린 피아노"),
    ("breeze", "noise band a=2.5 d=1 s=1 r=3 cut=900 res=0.25 hp=250 rev=0.5 gain=-16", "멀리서 부는 바람(lfo cut과 함께)"),
    ("bowl", "fm ratio=2.76 index=0.5 idxd=2.5 idxs=0.2 ratio2=5.4 index2=0.12 uni=2 det=4 spread=0.6 a=0.02 d=5 s=0 r=3 cut=5200 hp=120 rev=0.3 shim=0.3 duck=0 gain=-11", "문지르고 두드리는 그릇"),
    ("glass", "table pos=0.86 uni=2 det=5 spread=0.8 a=0.004 d=1.6 s=0.15 r=0.8 cut=9000 hp=250 cho=0.3 rev=0.45 gain=-13", "유리 같은 디지털 건반"),
    ("brass", "saw steep uni=3 det=8 spread=0.6 a=0.035 d=0.4 s=0.8 r=0.12 cut=900 env=1.9 envd=0.5 hp=110 vib=8 rev=0.2 gain=-9", "신스 브라스"),
    ("hoover", "pulse uni=7 det=28 spread=1 pwm=0.32 sub=0.35 a=0.006 d=0.3 s=0.95 r=0.1 cut=7000 penv=-5 pdec=0.12 cho=0.5 hp=90 duck=0.5 rev=0.12 gain=-13", "빨려 올라가는 레이브 신스"),
    ("folded", "sine fold=0.7 sub=0.4 a=0.002 d=0.3 s=0.9 r=0.04 cut=6000 wdep=2 hp=60 duck=0.7 center=40 gain=-9", "접어서 거친 사인 베이스"),
    ("hollow", "noise comb a=0.05 d=0.5 s=0.7 r=0.4 cut=262 res=0.97 hp=120 rev=0.4 gain=-14", "바람이 관을 울리는 소리"),
    ("stomp", "stomp gain=-3", "묵직한 킥"),
    ("smack", "smack rev=0.1 gain=-3", "터지는 덥스텝 스네어"),
    ("kick", "kick gain=-5", "킥"),
    ("thud", "thud loose=2 gain=-5", "먹먹한 로파이 킥"),
    ("dust", "dust rev=0 late=12 loose=3 gain=-4", "먼지 낀 스네어"),
    ("rim", "rim rev=0.14 late=8 gain=-9", "림 샷"),
    ("tick", "tick pan=0.12 loose=4 gain=-8", "부드러운 하이햇"),
    ("snare", "snare rev=0.14 gain=-4", "스네어"),
    ("clap", "clap rev=0.2 gain=-5", "박수"),
    ("hat", "hat pan=0.12 gain=-7", "닫힌 하이햇"),
    ("ohat", "ohat pan=0.12 rev=0.06 gain=-10", "열린 하이햇"),
    ("crash", "crash pan=-0.15 rev=0.2 gain=-14", "크래시"),
    ("tom", "tom rev=0.15 gain=-9", "탐"),
    ("shaker", "shaker pan=-0.25 gain=-10", "셰이커"),
    ("swell", "swell rev=0 plt=0.25 gain=-14", "거꾸로 돌린 심벌. 한 마디에 걸쳐 빨려 들어간다"),
    ("climb", "noise band a=5 d=1 s=1 r=0.04 loose=0 cut=600 res=0.4 hp=250 spread=1 plt=0.3 gain=-18", "네 마디에 걸쳐 차오르는 바람(lfo cut과 함께)"),
    ("riser", "riser rev=0.25 gain=-18", "한 마디 상승음"),
];

impl Patch {
    pub fn parse(def: &str) -> Result<Patch, String> {
        let mut words = def.split_whitespace();
        let name = words.next().ok_or("missing patch name")?;
        let mut patch = Patch::new();
        let Some(preset) = PRESETS.iter().find(|p| p.0 == name) else {
            let names: Vec<&str> = PRESETS.iter().map(|p| p.0).collect();
            return Err(format!("unknown patch {name:?}. Available: {}", names.join(" ")));
        };
        patch.preset = name.to_string();
        for word in preset.1.split_whitespace() {
            patch.word(word)?;
        }
        for word in words {
            patch.word(word)?;
        }
        patch.turn("flt", patch.flt);
        patch.turn("wave", patch.wave);
        patch.flt = Filter::ALL.iter().position(|f| *f == patch.filter).unwrap() as f32;
        patch.wave = Osc::PLAIN.iter().position(|o| *o == patch.osc).map_or(-1.0, |k| k as f32);
        Ok(patch)
    }

    /// 값을 바꾸고, 꼴을 고르는 값이면 꼴도 바꾼다.
    pub fn turn(&mut self, key: &str, v: f32) {
        self.set(key, v);
        match key {
            "flt" if v >= 0.0 => self.filter = Filter::ALL[(v as usize).min(6)],
            "wave" if v >= 0.0 && Osc::PLAIN.contains(&self.osc) => self.osc = Osc::PLAIN[(v as usize).min(5)],
            _ => {}
        }
    }

    fn word(&mut self, word: &str) -> Result<(), String> {
        let Some((key, value)) = word.split_once('=') else {
            match word {
                "saw" => self.osc = Osc::Saw,
                "pulse" => self.osc = Osc::Pulse,
                "tri" => self.osc = Osc::Tri,
                "sine" => self.osc = Osc::Sine,
                "fm" => self.osc = Osc::Fm,
                "noise" => self.osc = Osc::Noise,
                "table" => self.osc = Osc::Table,
                "sync" => self.osc = Osc::Sync,
                "string" => self.osc = Osc::String,
                "sing" => self.osc = Osc::Sing,
                "singer" => self.osc = Osc::Singer,
                "bow" => self.osc = Osc::Bow,
                "hammer" => self.osc = Osc::Hammer,
                "vocal" => self.osc = Osc::Vocal,
                "low" => self.filter = Filter::Low,
                "steep" => self.filter = Filter::Steep,
                "band" => self.filter = Filter::Band,
                "high" => self.filter = Filter::High,
                "notch" => self.filter = Filter::Notch,
                "comb" => self.filter = Filter::Comb,
                "diode" => self.filter = Filter::Diode,
                "kick" => self.drum = Some(Drum::Kick),
                "snare" => self.drum = Some(Drum::Snare),
                "clap" => self.drum = Some(Drum::Clap),
                "hat" => self.drum = Some(Drum::Hat),
                "ohat" => self.drum = Some(Drum::Open),
                "crash" => self.drum = Some(Drum::Crash),
                "tom" => self.drum = Some(Drum::Tom),
                "shaker" => self.drum = Some(Drum::Shaker),
                "swell" => self.drum = Some(Drum::Swell),
                "riser" => self.drum = Some(Drum::Riser),
                "thud" => self.drum = Some(Drum::Thud),
                "dust" => self.drum = Some(Drum::Dust),
                "rim" => self.drum = Some(Drum::Rim),
                "tick" => self.drum = Some(Drum::Tick),
                "stomp" => self.drum = Some(Drum::Stomp),
                "smack" => self.drum = Some(Drum::Smack),
                "bang" => self.drum = Some(Drum::Bang),
                "crunch" => self.drum = Some(Drum::Crunch),
                "snap" => self.drum = Some(Drum::Snap),
                "metal" => self.drum = Some(Drum::Metal),
                "metalo" => self.drum = Some(Drum::Metalo),
                "ride" => self.drum = Some(Drum::Ride),
                "cow" => self.drum = Some(Drum::Cow),
                "conga" => self.drum = Some(Drum::Conga),
                "chipk" => self.drum = Some(Drum::Chipk),
                "chips" => self.drum = Some(Drum::Chips),
                "chiph" => self.drum = Some(Drum::Chiph),
                "boom" => self.drum = Some(Drum::Boom),
                "knock" => self.drum = Some(Drum::Knock),
                "fat" => self.drum = Some(Drum::Fat),
                "skin" => self.drum = Some(Drum::Skin),
                _ => return Err(format!("unknown waveform {word:?}")),
            }
            return Ok(());
        };
        let v: f32 = value.parse().map_err(|_| format!("bad value: {word:?}"))?;
        if !v.is_finite() || v.abs() > 20000.0 {
            return Err(format!("value too large: {word:?}"));
        }
        if !self.set(key, v) {
            let names: Vec<&str> = PARAMS.iter().map(|p| p.0).collect();
            return Err(format!("unknown setting {key:?}. Available: {}", names.join(" ")));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_parses() {
        for p in PRESETS {
            Patch::parse(p.0).unwrap();
        }
        assert_eq!(Patch::parse("lead cut=900").unwrap().cut, 900.0);
        assert!(Patch::parse("lead cot=900").is_err() && Patch::parse("nope").is_err());
        assert!(Patch::parse("lead cut=nan").is_err());
        let mut p = Patch::parse("lead flt=2 wave=1").unwrap();
        assert!(p.filter == Filter::Band && p.osc == Osc::Pulse);
        p.turn("flt", 6.0);
        assert!(p.filter == Filter::Diode && Patch::parse("acid").unwrap().flt >= 0.0);
        // 활은 톱니가 되지 않는다.
        let mut v = Patch::parse("violin").unwrap();
        v.turn("wave", 0.0);
        assert!(v.osc == Osc::Bow && Patch::parse("violin").unwrap().wave < 0.0);
    }
}
