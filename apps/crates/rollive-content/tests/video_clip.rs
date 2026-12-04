use std::io::Write;
use std::path::Path;

use rollive_content::{ContentError, VideoClip};

const SIDE: usize = 16;
const FRAMES: u8 = 10;

/// A 10 fps clip whose frame `n` has luma `n * 20`, written as raw YUV4MPEG.
fn clip(path: &Path) {
    let mut file = std::fs::File::create(path).unwrap();
    writeln!(file, "YUV4MPEG2 W{SIDE} H{SIDE} F10:1 Ip A1:1 C420jpeg").unwrap();
    for n in 0..FRAMES {
        writeln!(file, "FRAME").unwrap();
        file.write_all(&[n * 20; SIDE * SIDE]).unwrap();
        file.write_all(&[128; SIDE * SIDE / 2]).unwrap();
    }
}

fn luma(clip: &mut VideoClip, ms: u64) -> u8 {
    clip.frame_at(ms).unwrap().rgba[0]
}

#[test]
fn plays_forward_by_elapsed_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("stinger.y4m");
    clip(&path);
    let mut video = VideoClip::open(&path).unwrap();
    assert_eq!(video.duration_ms(), Some(1_000));
    let first = luma(&mut video, 0);
    let third = luma(&mut video, 250);
    assert!(third > first);
    assert_eq!(luma(&mut video, 250), third);
    let last = luma(&mut video, 5_000);
    assert!(last > third);
    assert_eq!(video.frame_at(9_000).unwrap().width, 16);
}

#[test]
fn rejects_files_without_video() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty.y4m");
    std::fs::write(&path, b"not a video").unwrap();
    assert!(matches!(
        VideoClip::open(&path),
        Err(ContentError::Video(_))
    ));
}
