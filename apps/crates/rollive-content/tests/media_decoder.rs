#![allow(clippy::cast_possible_truncation, reason = "test media")]

use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use rollive_content::{ContentError, Decoded, MediaDecoder};
use rollive_media::units::AUDIO_RATE;
use rollive_scene::{MediaColorRange, MediaInput, MediaSettings};

const SIDE: usize = 16;
const RATE: u32 = 8_000;

/// A 1 s, 10 fps clip whose frame `n` has luma `n * 20`.
fn video(path: &Path, colour: &str) {
    let mut file = std::fs::File::create(path).unwrap();
    writeln!(file, "YUV4MPEG2 W{SIDE} H{SIDE} F10:1 Ip A1:1 {colour}").unwrap();
    for n in 0..10_u8 {
        writeln!(file, "FRAME").unwrap();
        file.write_all(&[n * 20 + 16; SIDE * SIDE]).unwrap();
        file.write_all(&[128; SIDE * SIDE / 2]).unwrap();
    }
}

/// One second of mono 16-bit square wave.
fn sound(path: &Path) {
    let samples: Vec<u8> = (0..RATE)
        .flat_map(|i| (if i % 20 < 10 { 8_000_i16 } else { -8_000 }).to_le_bytes())
        .collect();
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + samples.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16_u32.to_le_bytes());
    wav.extend(1_u16.to_le_bytes());
    wav.extend(1_u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    wav.extend(2_u16.to_le_bytes());
    wav.extend(16_u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend((samples.len() as u32).to_le_bytes());
    wav.extend(samples);
    std::fs::write(path, wav).unwrap();
}

fn open(settings: &MediaSettings) -> Result<MediaDecoder, ContentError> {
    MediaDecoder::open(settings, Arc::new(AtomicBool::new(false)))
}

fn local(path: &Path) -> MediaSettings {
    MediaSettings::local(&path.to_string_lossy())
}

fn network(url: &str, format: &str, options: &str, seekable: bool) -> MediaSettings {
    MediaSettings {
        input: MediaInput::Network {
            url: url.into(),
            format: format.into(),
            buffering_mb: 0,
            reconnect_delay_sec: 10,
            seekable,
            ffmpeg_options: options.into(),
        },
        ..MediaSettings::default()
    }
}

fn steps(decoder: &mut MediaDecoder) -> Vec<Decoded> {
    std::iter::from_fn(|| decoder.next_step()).collect()
}

#[test]
fn video_frames_are_stamped_from_zero_at_the_playback_speed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    video(&path, "C420jpeg");
    let mut decoder = open(&local(&path)).unwrap();
    assert!(decoder.has_video() && !decoder.has_audio() && decoder.is_seekable());
    assert_eq!(decoder.duration_ms(), Some(1_000));
    let stamps: Vec<i64> = steps(&mut decoder)
        .into_iter()
        .map(|step| match step {
            Decoded::Video { at_ms, frame } => {
                assert_eq!((frame.width, frame.height), (16, 16));
                at_ms
            }
            Decoded::Audio { .. } => unreachable!(),
        })
        .collect();
    assert_eq!(stamps, (0..10).map(|n| n * 100).collect::<Vec<_>>());
    let slow = MediaSettings {
        speed_percent: 50,
        ..local(&path)
    };
    let mut decoder = open(&slow).unwrap();
    assert_eq!(decoder.duration_ms(), Some(2_000));
    let Some(Decoded::Video { .. }) = decoder.next_step() else {
        unreachable!()
    };
    let Some(Decoded::Video { at_ms, .. }) = decoder.next_step() else {
        unreachable!()
    };
    assert_eq!(at_ms, 200);
}

#[test]
fn seeking_resumes_from_the_wanted_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    video(&path, "C420jpeg");
    let mut decoder = open(&local(&path)).unwrap();
    steps(&mut decoder);
    decoder.seek(500).unwrap();
    let Some(Decoded::Video { at_ms, .. }) = decoder.next_step() else {
        unreachable!()
    };
    assert!(at_ms <= 500, "{at_ms}");
    let last = steps(&mut decoder).len();
    assert!(last >= 4, "{last}");
}

#[test]
fn colour_range_follows_the_file_or_the_override() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    video(&path, "C420mpeg2 XCOLORRANGE=LIMITED");
    let luma = |range| {
        let mut decoder = open(&MediaSettings {
            color_range: range,
            ..local(&path)
        })
        .unwrap();
        match decoder.next_step() {
            Some(Decoded::Video { frame, .. }) => frame.rgba[0],
            _ => unreachable!(),
        }
    };
    assert_eq!(luma(MediaColorRange::Partial), 0);
    assert_eq!(luma(MediaColorRange::Auto), 0);
    assert!(luma(MediaColorRange::Full) > 10);
}

#[test]
fn audio_is_stereo_at_the_delivery_rate_and_follows_the_speed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tone.wav");
    sound(&path);
    let count = |speed_percent| {
        let mut decoder = open(&MediaSettings {
            speed_percent,
            ..local(&path)
        })
        .unwrap();
        assert!(decoder.has_audio() && !decoder.has_video());
        steps(&mut decoder)
            .into_iter()
            .map(|step| match step {
                Decoded::Audio { samples, .. } => samples.len() / 2,
                Decoded::Video { .. } => unreachable!(),
            })
            .sum::<usize>()
    };
    let normal = count(100);
    assert!(normal.abs_diff(AUDIO_RATE as usize) < 600, "{normal}");
    let half = count(50);
    assert!(half.abs_diff(2 * AUDIO_RATE as usize) < 1_200, "{half}");
    let mut decoder = open(&local(&path)).unwrap();
    decoder.seek(500).unwrap();
    let Some(Decoded::Audio { at_ms, .. }) = decoder.next_step() else {
        unreachable!()
    };
    assert!((450..=500).contains(&at_ms), "{at_ms}");
}

#[test]
fn hardware_decoding_falls_back_to_software() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    video(&path, "C420jpeg");
    let mut decoder = open(&MediaSettings {
        hw_decode: true,
        linear_alpha: true,
        ..local(&path)
    })
    .unwrap();
    assert_eq!(steps(&mut decoder).len(), 10);
}

#[test]
fn bad_inputs_fail_to_open() {
    let dir = tempfile::tempdir().unwrap();
    assert!(open(&local(&dir.path().join("missing.mp4"))).is_err());
    let text = dir.path().join("notes.txt");
    std::fs::write(&text, "hola").unwrap();
    assert!(open(&local(&text)).is_err());
    let unknown = network("tcp://127.0.0.1:9", "no-such-demuxer", "", false);
    assert!(matches!(open(&unknown), Err(ContentError::UnknownFormat)));
    let started = Instant::now();
    let refused = network("tcp://127.0.0.1:9", "", "timeout=500000 bad", false);
    assert!(open(&refused).is_err());
    let with_format = network("tcp://127.0.0.1:9", "mpegts", "timeout=500000", false);
    assert!(open(&with_format).is_err());
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
fn network_inputs_only_seek_when_marked_seekable() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.y4m");
    video(&path, "C420jpeg");
    let url = format!("file:{}", path.to_string_lossy());
    let mut fixed = open(&MediaSettings {
        input: MediaInput::network(&url),
        ..MediaSettings::default()
    })
    .unwrap();
    assert!(matches!(fixed.seek(100), Err(ContentError::NotSeekable)));
    let mut seekable = open(&network(&url, "yuv4mpegpipe", "", true)).unwrap();
    assert!(seekable.seek(100).is_ok());
}

#[test]
#[ignore = "needs the ffmpeg command line tool and a hardware video decoder"]
fn hardware_decoding_decodes_h264_through_the_system_decoder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("clip.mp4");
    let made = std::process::Command::new("ffmpeg")
        .args(["-loglevel", "error", "-f", "lavfi", "-i"])
        .arg("testsrc=size=320x240:rate=10:duration=1")
        .args(["-pix_fmt", "yuv420p", "-c:v", "h264"])
        .arg(&path)
        .status()
        .unwrap();
    assert!(made.success());
    let mut decoder = open(&MediaSettings {
        hw_decode: true,
        ..local(&path)
    })
    .unwrap();
    let frames = steps(&mut decoder)
        .into_iter()
        .filter(|step| matches!(step, Decoded::Video { frame, .. } if frame.width == 320))
        .count();
    assert_eq!(frames, 10);
}
