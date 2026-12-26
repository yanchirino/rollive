use std::path::Path;
use std::thread;
use std::time::Duration;

use chrono::TimeZone;
use rollive_desktop::encoding::{mix_settings, recording_request, stream_request};
use rollive_desktop::recording::{
    Naming, RecordingHandle, SessionStats, filename_context, recording_job, recordings_dir,
    safe_name, split_policy, track_titles,
};
use rollive_media::VideoPlanes;
use rollive_output::{EncoderPool, KeyedPicture, PictureKey, SplitPolicy};
use rollive_scene::SourceId;
use rollive_setup::{
    ColorFormat, Destination, Platform, RecordingContainer, RecordingQuality, Setup, SetupKind,
    X264Preset, X264Settings,
};

const SIZE: (u32, u32) = (64, 36);

fn setup() -> Setup {
    Setup::new("A", SetupKind::Record, "Escena")
}

fn small_setup() -> Setup {
    let mut s = setup();
    s.video.base_width = SIZE.0;
    s.video.base_height = SIZE.1;
    s.video.output_width = SIZE.0;
    s.video.output_height = SIZE.1;
    s.stream.encoder = rollive_setup::VideoEncoderSettings::X264(X264Settings {
        preset: X264Preset::Ultrafast,
        keyint_s: 1,
        bitrate_kbps: 400,
        ..X264Settings::default()
    });
    s.recording.container = RecordingContainer::HybridMp4;
    s
}

fn planes(shade: u8) -> Option<KeyedPicture> {
    let key = PictureKey {
        canvas: rollive_setup::OutputCanvas::Main,
        size: SIZE,
        color: small_setup().video.color,
    };
    KeyedPicture::new(key, sized_planes(shade, SIZE))
}

fn sized_planes(shade: u8, size: (u32, u32)) -> VideoPlanes {
    let shapes = ColorFormat::Nv12.planes(size.0, size.1);
    VideoPlanes {
        width: size.0,
        height: size.1,
        planes: shapes
            .iter()
            .enumerate()
            .map(|(i, s)| vec![if i == 0 { shade } else { 128 }; s.len()])
            .collect(),
    }
}

fn pump(pool: &EncoderPool, frames: u32) {
    for i in 0..frames {
        pool.push_video(planes(u8::try_from(i * 5 % 256).unwrap_or(0)));
        pool.push_audio(&[vec![0.0; 3200]]);
        thread::sleep(Duration::from_millis(3));
    }
}

#[test]
fn names_folders_and_jobs_come_from_the_setup() {
    let start = chrono::Local
        .with_ymd_and_hms(2026, 12, 1, 9, 5, 7)
        .unwrap();
    let mut s = setup();
    let naming = Naming {
        format: s.recording.filename_format.clone(),
        allow_spaces: false,
        context: filename_context(&s),
        suffix: "",
    };
    assert_eq!(naming.at(&start), "2026-12-01_09-05-07");
    assert_eq!(recordings_dir(&s, Path::new("/m")), Path::new("/m/Rollive"));
    s.recording.folder = "/r".into();
    assert_eq!(recordings_dir(&s, Path::new("/m")), Path::new("/r"));
    assert_eq!(track_titles(&s), [String::new()]);
    let job = recording_job(&s, Path::new("/r"));
    assert_eq!(job.plan.dir, Path::new("/r"));
    assert_eq!(job.size, (1920, 1080));
    assert_eq!(job.request.audio.len(), 1);
    assert_eq!(job.request.audio[0].kbps, 160);
    assert_eq!(job.request.video, stream_request(&s, &[]).video);
    s.recording.quality = RecordingQuality::Own;
    s.recording.encoder.set_bitrate_kbps(9000);
    assert_ne!(recording_request(&s).video, stream_request(&s, &[]).video);
    assert_eq!(safe_name("a/b:c"), "a-b-c");
}

#[test]
fn every_program_encoder_reads_the_one_picture_of_the_output_size() {
    let mut s = small_setup();
    s.recording.quality = RecordingQuality::Own;
    let stream = stream_request(&s, &[]).video.unwrap();
    let recording = recording_request(&s).video.unwrap();
    assert_ne!(stream, recording);
    let key = stream.picture_key();
    assert_eq!(key, recording.picture_key());
    let mix = mix_settings(&s, key);
    assert_eq!(
        (mix.output, mix.filter, mix.color),
        (s.video.output(), s.video.scale_filter, s.video.color)
    );
}

#[test]
fn splits_by_time_or_size() {
    let mut s = setup();
    assert_eq!(split_policy(&s), SplitPolicy::NONE);
    s.recording.split_minutes = 2;
    s.recording.split_megabytes = 5;
    assert_eq!(split_policy(&s).max_time_us, 120_000_000);
    assert_eq!(split_policy(&s).max_bytes, 0);
    s.recording.split_minutes = 0;
    assert_eq!(split_policy(&s).max_bytes, 5 * 1024 * 1024);
}

#[test]
fn the_vod_track_joins_twitch_streams() {
    let mut s = setup();
    s.stream.vod.enabled = true;
    assert_eq!(stream_request(&s, &[]).audio.len(), 1);
    let request = stream_request(&s, &[Destination::new(Platform::Twitch, "T", "")]);
    assert_eq!(request.audio.len(), 2);
    assert_eq!(request.audio[1].track, 1);
}

#[test]
fn handle_records_pauses_marks_splits_and_reports_status() {
    let dir = tempfile::tempdir().unwrap();
    let pool = EncoderPool::default();
    let handle = RecordingHandle::default();
    assert!(!handle.status().active);
    assert!(handle.stats().is_none());
    assert!(!handle.set_paused(true).paused);
    let s = small_setup();
    let started = handle.start(&pool, recording_job(&s, dir.path())).unwrap();
    assert!(started.active && started.started_at.is_some() && !started.fallback);
    assert_eq!(
        handle.start(&pool, recording_job(&s, dir.path())).unwrap(),
        started
    );
    assert!(handle.is_active() && pool.is_active());
    pump(&pool, 40);
    handle.mark("Tema");
    handle.cut("Escena".into());
    assert!(handle.set_paused(true).paused);
    pump(&pool, 20);
    handle.set_paused(false);
    handle.split();
    pump(&pool, 60);
    thread::sleep(Duration::from_millis(100));
    let stats = handle.stats().unwrap();
    assert!(stats.bytes > 0 && stats.elapsed_ms > 0 && stats.kbps() > 0);
    assert!(!handle.status().slow_disk);
    let (stopped, finished) = handle.stop().unwrap();
    assert!(!stopped.active);
    assert_eq!(stopped.files.len(), 2);
    assert!(stopped.files.iter().all(|f| Path::new(f).exists()));
    assert_eq!(finished.markers.len(), 1);
    assert_eq!(finished.cuts.len(), 1);
    assert!(!pool.is_active());
    assert_eq!(handle.stop().unwrap().0.files.len(), 0);
    assert_eq!(SessionStats::default().kbps(), 0);
}

#[test]
fn iso_sessions_record_each_source_and_a_timeline() {
    let dir = tempfile::tempdir().unwrap();
    let pool = EncoderPool::default();
    let handle = RecordingHandle::default();
    let mut s = small_setup();
    s.recording.iso = true;
    assert!(handle.iso_color().is_none());
    handle.start(&pool, recording_job(&s, dir.path())).unwrap();
    assert!(handle.has_iso());
    assert_eq!(handle.iso_color().unwrap().format, ColorFormat::Nv12);
    let cam = SourceId::default();
    let mic = SourceId(uuid::Uuid::new_v4());
    for i in 0..40_u8 {
        let shade = i * 5;
        handle.push_iso_video(cam, "Cam/1", sized_planes(shade, (32, 18)));
        handle.skip_iso_video(cam);
        handle.skip_iso_video(mic);
        handle.push_iso_audio(mic, "Mic", vec![0.0; 3200]);
        handle.push_iso_audio(cam, "Cam/1", vec![0.0; 3200]);
        pool.push_video(planes(shade));
        pool.push_audio(&[vec![0.0; 3200]]);
        thread::sleep(Duration::from_millis(3));
    }
    handle.set_paused(true);
    handle.set_paused(false);
    let (status, _) = handle.stop().unwrap();
    assert_eq!(status.files.len(), 4, "{:?}", status.files);
    assert!(status.files.iter().any(|f| f.ends_with(".fcpxml")));
    assert!(status.files.iter().any(|f| f.contains("Cam-1 1")));
    assert!(status.files.iter().any(|f| f.contains("Programa.mp4")));
}
