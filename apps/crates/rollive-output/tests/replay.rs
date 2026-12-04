mod support;

use rollive_output::{EncoderPool, REPLAY_TAG, ReplayBuffer, Track, scan};
use rollive_setup::RecordingContainer;
use support::{FPS, audio, packets, pump, request, streams, subscribe, track_packet, video, x264};

const SIZE: (u32, u32) = (160, 90);

fn buffer(seconds: u32, megabytes: u32, tracks: usize, frames: u32, kbps: u32) -> ReplayBuffer {
    let pool = EncoderPool::default();
    let audio = (0..tracks).map(|t| audio(t, 128)).collect();
    let (subscription, events) = subscribe(
        &pool,
        &request(Some(video(SIZE.0, SIZE.1, x264(kbps))), audio),
    );
    let mut replay = ReplayBuffer::new(subscription.specs().to_vec(), seconds, megabytes);
    pump(&pool, SIZE, frames, tracks);
    drop(subscription);
    for packet in packets(&events) {
        replay.push(packet);
    }
    replay
}

#[test]
fn keeps_only_the_last_seconds_from_a_keyframe() {
    let replay = buffer(2, 512, 1, 150, 1500);
    let held = replay.held_seconds();
    // Pruning drops whole one-second GOPs: more than `seconds - 1` survives, never over `seconds`.
    assert!(held > 1.0 && held <= 2.0 + 1.0 / f64::from(FPS), "{held}");
}

#[test]
fn the_memory_limit_wins_over_time_but_keeps_two_keyframes() {
    let roomy = buffer(60, 512, 1, 120, 8000);
    let tight = buffer(60, 1, 1, 120, 8000);
    assert!(tight.held_bytes() < roomy.held_bytes());
    assert!(tight.held_seconds() < roomy.held_seconds());
    assert!(
        tight.held_seconds() >= 1.0,
        "two one-second keyframe intervals"
    );
}

#[test]
fn saved_replays_carry_every_track_and_the_replay_tag() {
    let dir = tempfile::tempdir().unwrap();
    let replay = buffer(20, 512, 3, 60, 1500);
    let saved = replay
        .save(dir.path(), "Clip 1", RecordingContainer::HybridMp4, true)
        .unwrap();
    assert!(saved.to_string_lossy().ends_with("Clip 1.mp4"));
    let (video_streams, audio_streams, _) = streams(&saved);
    assert_eq!((video_streams, audio_streams), (1, 3));
    let again = replay
        .save(dir.path(), "Clip 1", RecordingContainer::HybridMp4, false)
        .unwrap();
    assert!(again.to_string_lossy().ends_with("Clip 1_2.mp4"));
    let library = scan(dir.path()).unwrap();
    assert_eq!(library.len(), 2);
    assert!(library.iter().all(|r| r.replay));
    let input = ffmpeg_next::format::input(&saved).unwrap();
    assert_eq!(input.metadata().get("comment"), Some(REPLAY_TAG));
}

#[test]
fn an_empty_buffer_has_nothing_to_save() {
    let dir = tempfile::tempdir().unwrap();
    let mut replay = ReplayBuffer::new(Vec::new(), 20, 512);
    assert!(
        replay
            .save(dir.path(), "x", RecordingContainer::Mkv, true)
            .is_err()
    );
    assert!(replay.held_seconds().abs() < f64::EPSILON);
    replay.push(support_packet());
}

fn support_packet() -> rollive_output::TrackPacket {
    track_packet(
        Track::Audio(0),
        &[1, 2, 3],
        0,
        ffmpeg_next::Rational(1, 48_000),
        rollive_output::NalPriority::Highest,
    )
}

#[test]
fn a_snapshot_is_written_after_the_buffer_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let replay = buffer(20, 512, 1, 60, 1500);
    let snapshot = replay.snapshot();
    drop(replay);
    let saved = snapshot
        .save(dir.path(), "Clip", RecordingContainer::Mkv, true)
        .unwrap();
    let (video_streams, audio_streams, _) = streams(&saved);
    assert_eq!((video_streams, audio_streams), (1, 1));
}
