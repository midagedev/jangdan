//! 16비트 스테레오 WAV.

pub fn encode(frames: &[f32]) -> Vec<u8> {
    let bytes = frames.len() * 2;
    let mut out = Vec::with_capacity(44 + bytes);
    let word = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_le_bytes());
    out.extend_from_slice(b"RIFF");
    word(&mut out, 36 + bytes as u32);
    out.extend_from_slice(b"WAVEfmt ");
    word(&mut out, 16);
    word(&mut out, 1 | 2 << 16);
    word(&mut out, 48000);
    word(&mut out, 48000 * 4);
    word(&mut out, 4 | 16 << 16);
    out.extend_from_slice(b"data");
    word(&mut out, bytes as u32);
    for x in frames {
        let v = (x.clamp(-1.0, 1.0) * 32767.0) as i32 as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}
