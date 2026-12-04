mod support;

use rollive_output::{EncoderPool, Recorder, RecordingPlan, SplitPolicy, recover, scan, thumbnail};
use rollive_setup::RecordingContainer;
use support::{audio, packets, pump, request, subscribe, video, x264};

const SIZE: (u32, u32) = (160, 90);

fn record(dir: &std::path::Path, name: &'static str, container: RecordingContainer, finish: bool) {
    let pool = EncoderPool::default();
    let (subscription, events) = subscribe(
        &pool,
        &request(Some(video(SIZE.0, SIZE.1, x264(300))), vec![audio(0, 128)]),
    );
    pump(&pool, SIZE, 90, 1);
    let specs = subscription.specs().to_vec();
    drop(subscription);
    let plan = RecordingPlan {
        dir: dir.to_path_buf(),
        container,
        split: SplitPolicy::NONE,
        titles: Vec::new(),
        comment: None,
        allow_spaces: true,
    };
    let mut recorder = Recorder::start(plan, specs, Box::new(move || name.to_string())).unwrap();
    for (i, packet) in packets(&events).into_iter().enumerate() {
        if i == 40 {
            recorder.mark("Uno".into());
        }
        recorder.write(packet).unwrap();
    }
    if finish {
        recorder.finish().unwrap();
    } else {
        std::mem::forget(recorder);
    }
}

#[test]
fn scans_loose_files_sessions_and_recovered_ones() {
    let dir = tempfile::tempdir().unwrap();
    record(dir.path(), "suelta", RecordingContainer::HybridMov, true);
    record(dir.path(), "plana", RecordingContainer::Mkv, true);
    let session = dir.path().join("sesion");
    record(&session, "Programa", RecordingContainer::HybridMp4, true);
    record(&session, "Cámara 1", RecordingContainer::HybridMp4, true);
    record(dir.path(), "corte", RecordingContainer::HybridMp4, false);
    recover(dir.path()).unwrap();
    let list = scan(dir.path()).unwrap();
    assert_eq!(list.len(), 4);
    let loose = list.iter().find(|r| r.name == "suelta").unwrap();
    assert_eq!((loose.width, loose.height), (160, 90));
    assert!((loose.fps - 30.0).abs() < 0.5, "{}", loose.fps);
    assert_eq!(loose.codec, "h264");
    assert!(loose.duration_ms > 2500 && loose.size_bytes > 0);
    assert_eq!(loose.markers[0].title, "Uno");
    assert!(!loose.recovered && !loose.replay && loose.folder.is_none());
    let grouped = list.iter().find(|r| r.name == "sesion").unwrap();
    assert_eq!(grouped.iso_tracks, ["Cámara 1"]);
    assert!(grouped.folder.is_some());
    assert!(list.iter().find(|r| r.name == "corte").unwrap().recovered);
    assert!(list.iter().any(|r| r.name == "plana"));
    assert_eq!(scan(&dir.path().join("missing")).unwrap().len(), 0);
}

#[test]
fn thumbnail_keeps_aspect_ratio() {
    let dir = tempfile::tempdir().unwrap();
    record(dir.path(), "t", RecordingContainer::HybridMp4, true);
    let (w, h, pixels) = thumbnail(&dir.path().join("t.mp4"), 80).unwrap();
    assert_eq!((w, h), (80, 45));
    assert_eq!(pixels.len(), 80 * 45 * 4);
    assert!(thumbnail(&dir.path().join("none.mp4"), 80).is_err());
}
