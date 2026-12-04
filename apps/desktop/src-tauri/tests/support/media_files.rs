#![allow(clippy::cast_possible_truncation, reason = "test media")]

use std::io::Write;
use std::path::Path;

/// A 1 s, 10 fps 16×16 clip whose frame `n` has luma `n * 20`.
pub fn video(path: &Path) {
    let mut file = std::fs::File::create(path).unwrap();
    writeln!(file, "YUV4MPEG2 W16 H16 F10:1 Ip A1:1 C420jpeg").unwrap();
    for n in 0..10_u8 {
        writeln!(file, "FRAME").unwrap();
        file.write_all(&[n * 20; 256]).unwrap();
        file.write_all(&[128; 128]).unwrap();
    }
}

/// 0.5 s of mono 16-bit square wave at 8 kHz.
pub fn sound(path: &Path) {
    let samples: Vec<u8> = (0..4_000_u32)
        .flat_map(|i| (if i % 20 < 10 { 8_000_i16 } else { -8_000 }).to_le_bytes())
        .collect();
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + samples.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16_u32.to_le_bytes());
    wav.extend(1_u16.to_le_bytes());
    wav.extend(1_u16.to_le_bytes());
    wav.extend(8_000_u32.to_le_bytes());
    wav.extend(16_000_u32.to_le_bytes());
    wav.extend(2_u16.to_le_bytes());
    wav.extend(16_u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend((samples.len() as u32).to_le_bytes());
    wav.extend(samples);
    std::fs::write(path, wav).unwrap();
}
