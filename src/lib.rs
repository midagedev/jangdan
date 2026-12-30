//! 샘플 없는 신스 시퀀서. 텍스트 악보(`score`)를 읽어 점검하고(`lint`) 소리로 만든다(`player`).
//!
//! 같은 소스가 `rustc`와 Rattle 양쪽에서 컴파일된다. 그래서 외부 의존이 없고, 순서가 정해지지 않은
//! 해시맵을 쓰지 않으며, 초월함수는 `math`에 직접 둔다(플랫폼의 libm이 달라도 소리가 같다).

pub mod act;
pub mod amp;
pub mod arp;
pub mod bow;
pub mod desk;
pub mod drums;
pub mod fit;
pub mod fx;
pub mod hammer;
pub mod harmony;
pub mod lint;
pub mod live;
pub mod make;
pub mod loud;
pub mod math;
pub mod midi;
pub mod moves;
pub mod patch;
pub mod player;
pub mod rhythm;
pub mod room;
pub mod score;
pub mod sing;
pub mod swap;
pub mod theory;
pub mod vocal;
pub mod voice;
pub mod wav;

pub const RATE: f32 = 48000.0;
pub const BLOCK: usize = 128;
