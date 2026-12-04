use rollive_desktop::stats::StatsProbe;

#[test]
fn samples_own_process() {
    let mut probe = StatsProbe::new().unwrap();
    let stats = probe.sample();
    assert!(stats.ram_mb > 0);
    assert!(stats.cpu_percent >= 0.0);
}

#[test]
fn includes_total_memory() {
    let stats = StatsProbe::new().unwrap().sample();
    assert!(stats.ram_used_mb >= stats.ram_mb);
    assert!(stats.ram_total_mb >= stats.ram_used_mb);
    assert!(stats.fps.abs() < f32::EPSILON);
}

#[test]
fn cpu_is_a_share_of_the_whole_machine() {
    let mut probe = StatsProbe::new().unwrap();
    probe.sample();
    let busy = std::time::Instant::now();
    while busy.elapsed() < std::time::Duration::from_millis(300) {
        std::hint::black_box(busy.elapsed());
    }
    let stats = probe.sample();
    assert!((0.0..=100.0).contains(&stats.cpu_percent));
    assert!((0.0..=100.0).contains(&stats.system_cpu_percent));
}

#[test]
fn disk_estimates_use_video_plus_every_recorded_track() {
    use rollive_desktop::stats::{estimate_kbps, seconds_left};
    use rollive_setup::{Setup, SetupKind};

    let mut setup = Setup::new("A", SetupKind::Record, "Escena");
    setup.stream.encoder.set_bitrate_kbps(6000);
    setup.recording.tracks = 0b111;
    assert_eq!(estimate_kbps(&setup), 6480);
    assert_eq!(seconds_left(36_000_000_000, 8000), Some(36_000));
    assert_eq!(seconds_left(1, 0), None);
}

#[test]
fn free_space_is_read_again_only_when_stale_or_moved() {
    use rollive_desktop::stats::DiskFreeCache;
    use std::path::Path;
    use std::time::{Duration, Instant};

    let mut cache = DiskFreeCache::default();
    let start = Instant::now();
    let a = Path::new("/a");
    assert_eq!(cache.free_bytes(a, start, |_| 10), 10);
    assert_eq!(
        cache.free_bytes(a, start + Duration::from_secs(9), |_| 20),
        10
    );
    assert_eq!(cache.free_bytes(Path::new("/b"), start, |_| 30), 30);
    assert_eq!(cache.free_bytes(a, start, |_| 40), 40);
    assert_eq!(
        cache.free_bytes(a, start + Duration::from_secs(10), |_| 50),
        50
    );
}

#[test]
fn sources_fill_render_timings_and_an_idle_recording_queue() {
    use std::sync::Mutex;

    use rollive_desktop::preview::{PreviewHandle, RenderStats};
    use rollive_desktop::recording::RecordingHandle;
    use rollive_desktop::setups::SetupFeed;
    use rollive_desktop::stats::{DiskFreeCache, StatsSources, SystemStats};
    use rollive_output::EncoderPool;
    use rollive_setup::AppPrefs;

    let preview = PreviewHandle::default();
    preview.set_render_stats(RenderStats {
        fps: 60.0,
        render_ms: 4.2,
        readback_ms: 1.1,
        rendered_frames: 9,
        lagged_frames: 1,
    });
    let sources = StatsSources {
        preview: &preview,
        pool: &EncoderPool::default(),
        recording: &RecordingHandle::default(),
        disk: &Mutex::new(DiskFreeCache::default()),
        setups: &SetupFeed::new(None, AppPrefs::default()),
    };
    let machine = SystemStats {
        ram_mb: 5,
        ..SystemStats::default()
    };
    let stats = sources.collect(machine, None);
    assert_eq!((stats.render_ms, stats.readback_ms), (4.2, 1.1));
    assert_eq!(
        (stats.rendered_frames, stats.lagged_frames, stats.ram_mb),
        (9, 1, 5)
    );
    assert_eq!((stats.recording_queue_ms, stats.slow_disk), (0, false));
    assert_eq!((stats.disk_free_bytes, stats.disk_seconds_left), (0, None));
}
