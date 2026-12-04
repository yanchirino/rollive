mod support;

use std::sync::Arc;
use std::thread;

use rollive_output::{EncoderPool, Inbox, KeyedPicture, Track};
use rollive_setup::EncoderId;
use support::{
    FRAME_GAP, audio, key, keyed, packets, planes, pump, request, subscribe, video, x264,
};

const SIZE: (u32, u32) = (64, 36);
const LARGE: (u32, u32) = (128, 72);

#[test]
fn outputs_of_one_quality_share_one_encoder() {
    let pool = EncoderPool::default();
    assert!(!pool.is_active());
    let stream = request(Some(video(SIZE.0, SIZE.1, x264(500))), vec![audio(0, 160)]);
    let (a, events_a) = subscribe(&pool, &stream);
    let (b, events_b) = subscribe(&pool, &stream);
    let (c, events_c) = subscribe(&pool, &stream);
    assert_eq!((pool.video_encoders(), pool.audio_encoders()), (1, 1));
    assert_eq!(a.specs().len(), 2);
    assert!(a.has_video() && !a.fallback());
    pump(&pool, SIZE, 45, 1);
    drop((a, b, c));
    assert!(!pool.is_active());
    let counts: Vec<usize> = [events_a, events_b, events_c]
        .iter()
        .map(|e| {
            packets(e)
                .iter()
                .filter(|p| p.track == Track::Video)
                .count()
        })
        .collect();
    assert!(counts[0] >= 30, "{counts:?}");
    assert!(counts.windows(2).all(|w| w[0] <= w[1]), "{counts:?}");
    assert_eq!(counts[2], 45);
    let stats = pool.stats();
    assert_eq!(stats.total_frames, 45);
}

#[test]
fn an_own_quality_opens_a_second_encoder() {
    let pool = EncoderPool::default();
    let stream = request(Some(video(SIZE.0, SIZE.1, x264(500))), vec![audio(0, 160)]);
    let recording = request(Some(video(SIZE.0, SIZE.1, x264(900))), vec![audio(0, 160)]);
    let (_s, _) = subscribe(&pool, &stream);
    let (_r, _) = subscribe(&pool, &recording);
    let (_replay, _) = subscribe(&pool, &recording);
    assert_eq!((pool.video_encoders(), pool.audio_encoders()), (2, 1));
}

#[test]
fn outputs_come_and_go_without_cutting_the_others() {
    let pool = EncoderPool::default();
    let shared = request(Some(video(SIZE.0, SIZE.1, x264(500))), vec![audio(0, 160)]);
    let (stream, stream_events) = subscribe(&pool, &shared);
    pump(&pool, SIZE, 20, 1);
    let (late, late_events) = subscribe(&pool, &shared);
    pump(&pool, SIZE, 40, 1);
    drop(stream);
    assert_eq!(pool.video_encoders(), 1);
    pump(&pool, SIZE, 20, 1);
    drop(late);
    let early: Vec<_> = packets(&stream_events)
        .into_iter()
        .filter(|p| p.track == Track::Video)
        .collect();
    let joined: Vec<_> = packets(&late_events)
        .into_iter()
        .filter(|p| p.track == Track::Video)
        .collect();
    assert!(joined.first().unwrap().is_video_key());
    let pts: Vec<i64> = joined.iter().filter_map(|p| p.packet.pts()).collect();
    let mut sorted = pts.clone();
    sorted.sort_unstable();
    assert!(sorted.windows(2).all(|w| w[1] == w[0] + 1), "{sorted:?}");
    assert!(early.len() >= 55 && joined.len() >= 40);
    assert!(*sorted.last().unwrap() >= 75);
}

#[test]
fn audio_joins_on_the_shared_timeline() {
    let pool = EncoderPool::default();
    let video_only = request(Some(video(SIZE.0, SIZE.1, x264(500))), Vec::new());
    let (_v, _) = subscribe(&pool, &video_only);
    pump(&pool, SIZE, 30, 1);
    let with_audio = request(Some(video(SIZE.0, SIZE.1, x264(500))), vec![audio(1, 128)]);
    let (late, events) = subscribe(&pool, &with_audio);
    assert_eq!(late.specs()[1].track, Track::Audio(0));
    pump(&pool, SIZE, 10, 2);
    drop(late);
    let first_audio = packets(&events)
        .into_iter()
        .find(|p| p.track == Track::Audio(0))
        .unwrap();
    let samples = i32::try_from(first_audio.packet.pts().unwrap()).unwrap();
    let seconds = f64::from(samples) / 48_000.0;
    assert!((0.95..1.2).contains(&seconds), "{seconds}");
}

#[test]
fn a_missing_encoder_falls_back_to_x264() {
    let pool = EncoderPool::default();
    let mut nvenc = EncoderId::NvencH264.defaults();
    nvenc.set_bitrate_kbps(700);
    if rollive_output::available_encoders().contains(&EncoderId::NvencH264) {
        return;
    }
    let (subscription, _) = subscribe(&pool, &request(Some(video(SIZE.0, SIZE.1, nvenc)), vec![]));
    assert!(subscription.fallback());
    let inbox = Inbox::<()>::new(support::ROOMY_MS);
    let broken = request(None, vec![audio(0, 160)]);
    let mut no_channels = broken.clone();
    no_channels.audio[0].channels = 0;
    assert!(pool.subscribe(&no_channels, &inbox).is_err());
}

#[test]
fn x264_is_always_available() {
    let available = rollive_output::available_encoders();
    assert!(available.contains(&EncoderId::X264));
    if cfg!(target_os = "macos") {
        assert!(available.contains(&EncoderId::VideoToolboxH264));
    }
}

#[test]
fn concurrent_outputs_of_one_quality_end_up_on_one_encoder() {
    let pool = EncoderPool::default();
    let wanted = request(Some(video(SIZE.0, SIZE.1, x264(500))), vec![audio(0, 160)]);
    let joined: Vec<_> = (0..4)
        .map(|_| {
            let (pool, wanted) = (pool.clone(), wanted.clone());
            thread::spawn(move || subscribe(&pool, &wanted))
        })
        .collect::<Vec<_>>()
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    assert_eq!((pool.video_encoders(), pool.audio_encoders()), (1, 1));
    pump(&pool, SIZE, 30, 1);
    let (subscriptions, inboxes): (Vec<_>, Vec<_>) = joined.into_iter().unzip();
    drop(subscriptions);
    assert!(!pool.is_active());
    let counts: Vec<usize> = inboxes
        .iter()
        .map(|inbox| {
            packets(inbox)
                .iter()
                .filter(|p| p.track == Track::Video)
                .count()
        })
        .collect();
    assert_eq!(counts.last(), Some(&30), "{counts:?}");
    assert!(counts.iter().all(|c| *c >= 20), "{counts:?}");
}

#[test]
fn frames_keep_flowing_while_another_quality_opens() {
    let pool = EncoderPool::default();
    let running = request(Some(video(SIZE.0, SIZE.1, x264(500))), Vec::new());
    let (subscription, inbox) = subscribe(&pool, &running);
    let opener = {
        let pool = pool.clone();
        thread::spawn(move || {
            for kbps in [600, 700, 800] {
                let other = request(Some(video(1920, 1080, x264(kbps))), vec![audio(0, 96)]);
                drop(subscribe(&pool, &other));
            }
        })
    };
    pump(&pool, SIZE, 60, 1);
    opener.join().unwrap();
    drop(subscription);
    let video = packets(&inbox)
        .iter()
        .filter(|p| p.track == Track::Video)
        .count();
    assert!(video >= 55, "{video}");
    assert!(pool.stats().total_frames >= 60);
}

#[test]
fn outputs_share_each_packet_instead_of_copying_it() {
    let pool = EncoderPool::default();
    let first = request(Some(video(SIZE.0, SIZE.1, x264(500))), vec![audio(0, 160)]);
    let second = request(None, vec![audio(1, 96), audio(0, 160)]);
    let (a, inbox_a) = subscribe(&pool, &first);
    let (b, inbox_b) = subscribe(&pool, &second);
    pump(&pool, SIZE, 20, 2);
    drop((a, b));
    let audio_a: Vec<_> = packets(&inbox_a)
        .into_iter()
        .filter(|p| p.track == Track::Audio(0))
        .collect();
    let audio_b: Vec<_> = packets(&inbox_b)
        .into_iter()
        .filter(|p| p.track == Track::Audio(1))
        .collect();
    assert!(!audio_a.is_empty() && audio_a.len() <= audio_b.len());
    assert!(
        audio_a
            .iter()
            .zip(&audio_b)
            .all(|(x, y)| Arc::ptr_eq(&x.packet, &y.packet))
    );
}

fn video_packets(inbox: &Inbox<()>) -> usize {
    packets(inbox)
        .iter()
        .filter(|p| p.track == Track::Video)
        .count()
}

#[test]
fn each_size_reads_only_pictures_of_its_own_size() {
    let pool = EncoderPool::default();
    let (small, small_inbox) = subscribe(
        &pool,
        &request(Some(video(SIZE.0, SIZE.1, x264(500))), Vec::new()),
    );
    let (large, large_inbox) = subscribe(
        &pool,
        &request(Some(video(LARGE.0, LARGE.1, x264(900))), Vec::new()),
    );
    let mut keys = pool.picture_keys();
    keys.sort_by_key(|k| k.size);
    assert_eq!(keys, [key(SIZE), key(LARGE)]);
    for shade in 0..30 {
        pool.push_video(
            [keyed(SIZE, shade), keyed(LARGE, shade)]
                .into_iter()
                .flatten(),
        );
        thread::sleep(FRAME_GAP);
    }
    assert_eq!(pool.stats().skipped_frames, 0);
    for shade in 0..10 {
        pool.push_video(keyed(LARGE, shade));
        thread::sleep(FRAME_GAP);
    }
    let stats = pool.stats();
    assert_eq!((stats.total_frames, stats.skipped_frames), (40, 10));
    drop((small, large));
    assert_eq!(
        (video_packets(&small_inbox), video_packets(&large_inbox)),
        (30, 40)
    );
}

#[test]
fn a_picture_of_another_size_cannot_be_keyed() {
    assert!(KeyedPicture::new(key(LARGE), planes(SIZE.0, SIZE.1, 0)).is_none());
}
