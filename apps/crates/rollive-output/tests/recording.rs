mod support;

use std::fs;
use std::path::{Path, PathBuf};

use ffmpeg_next::{format, media};
use rollive_output::{
    EncoderPool, Recorder, RecordingPlan, SplitPolicy, Track, TrackPacket, final_path,
    find_best_filename, in_progress_path, is_in_progress, mdat_header, offsets_box, recover,
};
use rollive_setup::RecordingContainer;
use support::{audio, packet_counts, packets, pump, request, streams, subscribe, video, x264};

const SIZE: (u32, u32) = (160, 90);

fn plan(dir: &Path, container: RecordingContainer, split: SplitPolicy) -> RecordingPlan {
    RecordingPlan {
        dir: dir.to_path_buf(),
        container,
        split,
        titles: vec!["Mezcla".into(), String::new()],
        comment: None,
        allow_spaces: true,
    }
}

/// Encodes `frames` frames with `tracks` audio tracks and returns the packets.
fn encode(frames: u32, tracks: usize) -> Vec<TrackPacket> {
    let pool = EncoderPool::default();
    let audio = (0..tracks).map(|t| audio(t, 128)).collect();
    let (subscription, events) = subscribe(
        &pool,
        &request(Some(video(SIZE.0, SIZE.1, x264(800))), audio),
    );
    pump(&pool, SIZE, frames, tracks);
    let specs = subscription.specs().to_vec();
    drop(subscription);
    SPECS.with(|s| *s.borrow_mut() = specs);
    packets(&events)
}

thread_local! {
    static SPECS: std::cell::RefCell<Vec<rollive_output::StreamSpec>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

fn specs() -> Vec<rollive_output::StreamSpec> {
    SPECS.with(|s| s.borrow().clone())
}

fn names(base: &'static str) -> Box<dyn FnMut() -> String + Send> {
    Box::new(move || base.to_string())
}

fn chapters(path: &Path) -> Vec<(i64, String)> {
    let input = format::input(path).unwrap();
    input
        .chapters()
        .map(|c| {
            let base = c.time_base();
            let ms = c.start() * 1000 * i64::from(base.numerator()) / i64::from(base.denominator());
            (
                ms,
                c.metadata().get("title").unwrap_or_default().to_string(),
            )
        })
        .collect()
}

#[test]
fn hybrid_files_finish_in_place_and_read_back() {
    for container in [RecordingContainer::HybridMp4, RecordingContainer::HybridMov] {
        let dir = tempfile::tempdir().unwrap();
        let fed = encode(60, 2);
        let mut recorder = Recorder::start(
            plan(dir.path(), container, SplitPolicy::NONE),
            specs(),
            names("toma"),
        )
        .unwrap();
        for (i, packet) in fed.iter().enumerate() {
            if i == fed.len() / 2 {
                recorder.mark("Mitad".into());
            }
            recorder.write(packet.clone()).unwrap();
        }
        assert!(recorder.bytes_written() > 0);
        assert!(recorder.elapsed_ms() > 1500);
        let files = recorder.finish().unwrap();
        assert_eq!(files.len(), 1);
        let extension = container.extension();
        assert_eq!(files[0], dir.path().join(format!("toma.{extension}")));
        let (video_streams, audio_streams, seconds) = streams(&files[0]);
        assert_eq!((video_streams, audio_streams), (1, 2));
        assert!((1.7..2.4).contains(&seconds), "{seconds}");
        let counts = packet_counts(&files[0]);
        let fed_video = fed.iter().filter(|p| p.track == Track::Video).count();
        assert_eq!(counts[0], fed_video);
        let fed_audio = fed
            .iter()
            .filter(|p| p.track == Track::Audio(0) && p.packet.pts() >= Some(0))
            .count();
        assert_eq!(counts[1], fed_audio, "{container:?}");
        let marks = chapters(&files[0]);
        assert_eq!(marks.len(), 1, "{container:?}");
        assert_eq!(marks[0].1, "Mitad");
        assert!(marks[0].0 > 500);
        let input = format::input(&files[0]).unwrap();
        let titles: Vec<_> = input
            .streams()
            .filter(|s| s.parameters().medium() == media::Type::Audio)
            .map(|s| s.metadata().get("handler_name").map(str::to_string))
            .collect();
        assert_eq!(titles[0].as_deref(), Some("Mezcla"));
        let bytes = fs::read(&files[0]).unwrap();
        let top: Vec<[u8; 4]> = rollive_output::children(&bytes)
            .iter()
            .map(|(kind, _)| *kind)
            .collect();
        assert_eq!(top, [*b"ftyp", *b"mdat", *b"moov"]);
    }
}

#[test]
fn every_libav_container_is_written() {
    let fed = encode(20, 1);
    for container in [
        RecordingContainer::Flv,
        RecordingContainer::Mkv,
        RecordingContainer::Mp4,
        RecordingContainer::Mov,
        RecordingContainer::FragmentedMp4,
        RecordingContainer::FragmentedMov,
        RecordingContainer::MpegTs,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut recorder = Recorder::start(
            plan(dir.path(), container, SplitPolicy::NONE),
            specs(),
            names("salida"),
        )
        .unwrap();
        recorder.mark("Uno".into());
        for packet in &fed {
            recorder.write(packet.clone()).unwrap();
        }
        let files = recorder.finish().unwrap();
        assert!(files[0].to_string_lossy().ends_with(container.extension()));
        assert_eq!(streams(&files[0]).0, 1, "{container:?}");
    }
}

#[test]
fn splits_by_time_size_and_request_lose_no_packets() {
    let fed = encode(150, 1);
    let fed_video = fed.iter().filter(|p| p.track == Track::Video).count();
    let fed_audio = fed
        .iter()
        .filter(|p| p.track != Track::Video && p.packet.pts() >= Some(0))
        .count();
    let by_time = SplitPolicy {
        max_time_us: 2_000_000,
        max_bytes: 0,
    };
    let by_size = SplitPolicy {
        max_time_us: 0,
        max_bytes: 60_000,
    };
    for (policy, manual) in [
        (by_time, false),
        (by_size, false),
        (SplitPolicy::NONE, true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let container = RecordingContainer::HybridMp4;
        let mut recorder =
            Recorder::start(plan(dir.path(), container, policy), specs(), names("parte")).unwrap();
        for (i, packet) in fed.iter().enumerate() {
            if manual && i == fed.len() / 3 {
                recorder.split();
            }
            recorder.write(packet.clone()).unwrap();
        }
        assert!(recorder.total_bytes() > recorder.bytes_written());
        let files = recorder.finish().unwrap();
        assert!(files.len() >= 2, "{policy:?} {files:?}");
        assert!(files[1].to_string_lossy().ends_with("parte (2).mp4"));
        let mut video_total = 0;
        let mut audio_total = 0;
        for file in &files {
            let counts = packet_counts(file);
            video_total += counts[0];
            audio_total += counts[1];
            let mut input = format::input(file).unwrap();
            let (stream, first) = input.packets().find(|(s, _)| s.index() == 0).unwrap();
            assert!(first.is_key(), "{file:?} starts on a keyframe");
            let _ = stream;
        }
        assert_eq!(video_total, fed_video, "{policy:?}");
        assert_eq!(audio_total, fed_audio, "{policy:?}");
    }
}

#[test]
fn names_never_overwrite_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("toma.mov"), b"x").unwrap();
    fs::write(in_progress_path(dir.path(), "toma (2)", "mov"), b"x").unwrap();
    assert_eq!(
        find_best_filename(dir.path(), "toma", "mov", true),
        "toma (3)"
    );
    assert_eq!(
        find_best_filename(dir.path(), "toma", "mov", false),
        "toma_2"
    );
    assert_eq!(
        find_best_filename(dir.path(), "nueva", "mov", true),
        "nueva"
    );
    let fed = encode(10, 1);
    let mut recorder = Recorder::start(
        plan(dir.path(), RecordingContainer::HybridMov, SplitPolicy::NONE),
        specs(),
        names("toma"),
    )
    .unwrap();
    for packet in &fed {
        recorder.write(packet.clone()).unwrap();
    }
    let files = recorder.finish().unwrap();
    assert_eq!(files[0], dir.path().join("toma (3).mov"));
    assert_eq!(fs::read(dir.path().join("toma.mov")).unwrap(), b"x");
}

#[test]
fn an_interrupted_hybrid_file_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let fed = encode(90, 1);
    let mut recorder = Recorder::start(
        plan(dir.path(), RecordingContainer::HybridMp4, SplitPolicy::NONE),
        specs(),
        names("corte"),
    )
    .unwrap();
    for packet in &fed {
        recorder.write(packet.clone()).unwrap();
    }
    let in_progress = in_progress_path(dir.path(), "corte", "mp4");
    assert!(is_in_progress(&in_progress));
    let copy = dir.path().join("copia.recording.mp4");
    fs::copy(&in_progress, &copy).unwrap();
    let length = fs::metadata(&copy).unwrap().len();
    let file = fs::OpenOptions::new().write(true).open(&copy).unwrap();
    file.set_len(length - 500).unwrap();
    drop(file);
    drop(recorder);
    let _ = fs::remove_file(&in_progress);
    let recovered = recover(dir.path()).unwrap();
    assert_eq!(recovered, [final_path(&copy)]);
    let (video_streams, _, seconds) = streams(&recovered[0]);
    assert_eq!(video_streams, 1);
    assert!(seconds > 1.0, "{seconds}");
    assert_eq!(
        final_path(Path::new("/r/a.recording.mov")),
        PathBuf::from("/r/a.mov")
    );
    assert_eq!(final_path(Path::new("/r/b")), PathBuf::from("/r/b"));
}

#[test]
fn large_files_switch_to_64_bit_sizes_and_offsets() {
    assert_eq!(
        mdat_header(1000),
        [0, 0, 0x03, 0xe8, b'm', b'd', b'a', b't']
    );
    let large = 5_u64 << 30;
    let header = mdat_header(large);
    assert_eq!(&header[..8], [0, 0, 0, 1, b'm', b'd', b'a', b't']);
    assert_eq!(u64::from_be_bytes(header[8..].try_into().unwrap()), large);
    let small = offsets_box(&[40, 4000]);
    assert_eq!(&small[4..8], b"stco");
    assert_eq!(small.len(), 16 + 8);
    let wide = offsets_box(&[40, large]);
    assert_eq!(&wide[4..8], b"co64");
    assert_eq!(wide.len(), 16 + 16);
    assert_eq!(u64::from_be_bytes(wide[24..32].try_into().unwrap()), large);
}

#[test]
fn audio_only_recordings_fragment_by_time() {
    let dir = tempfile::tempdir().unwrap();
    let pool = EncoderPool::default();
    let (subscription, events) = subscribe(&pool, &request(None, vec![audio(0, 128)]));
    for _ in 0..3 {
        pool.push_audio(&[support::tone(1.0)]);
    }
    let specs = subscription.specs().to_vec();
    drop(subscription);
    let mut recorder = Recorder::start(
        plan(dir.path(), RecordingContainer::HybridMp4, SplitPolicy::NONE),
        specs,
        names("voz"),
    )
    .unwrap();
    recorder.pause();
    recorder.resume();
    for packet in packets(&events) {
        recorder.write(packet).unwrap();
    }
    let files = recorder.finish().unwrap();
    let (video_streams, audio_streams, seconds) = streams(&files[0]);
    assert_eq!((video_streams, audio_streams), (0, 1));
    assert!((2.5..3.2).contains(&seconds), "{seconds}");
}

#[test]
fn streams_declare_their_colour() {
    use ffmpeg_next::color::{Primaries, Range, Space, TransferCharacteristic};
    use rollive_output::VideoEncoder;
    use rollive_setup::{ColorRange, ColorSettings, ColorSpace};

    let declared = |color: ColorSettings| {
        let mut settings = video(SIZE.0, SIZE.1, x264(500));
        settings.color = color;
        let spec = VideoEncoder::open(&settings).unwrap().spec();
        ffmpeg_next::codec::context::Context::from_parameters(spec.parameters)
            .unwrap()
            .decoder()
            .video()
            .unwrap()
    };
    let full = declared(ColorSettings {
        range: ColorRange::Full,
        space: ColorSpace::Bt601,
        ..ColorSettings::default()
    });
    assert_eq!(full.color_range(), Range::JPEG);
    assert_eq!(full.color_space(), Space::SMPTE170M);
    assert_eq!(full.color_primaries(), Primaries::SMPTE170M);
    assert_eq!(
        full.color_transfer_characteristic(),
        TransferCharacteristic::SMPTE170M
    );
    for space in [
        ColorSpace::Bt709,
        ColorSpace::Srgb,
        ColorSpace::Bt2100Pq,
        ColorSpace::Bt2100Hlg,
    ] {
        let stream = declared(ColorSettings {
            space,
            ..ColorSettings::default()
        });
        assert_ne!(
            stream.color_transfer_characteristic(),
            TransferCharacteristic::Unspecified,
            "{space:?}"
        );
    }
}

#[test]
fn flv_headers_declare_the_frame_rate() {
    let fed = encode(5, 1);
    let dir = tempfile::tempdir().unwrap();
    let mut recorder = Recorder::start(
        plan(dir.path(), RecordingContainer::Flv, SplitPolicy::NONE),
        specs(),
        names("salida"),
    )
    .unwrap();
    for packet in &fed {
        recorder.write(packet.clone()).unwrap();
    }
    let bytes = fs::read(&recorder.finish().unwrap()[0]).unwrap();
    let key = b"framerate\x00";
    let at = bytes.windows(key.len()).position(|w| w == key).unwrap() + key.len();
    let rate = f64::from_be_bytes(bytes[at..at + 8].try_into().unwrap());
    let base = specs()[0].time_base;
    assert!((rate - f64::from(base.denominator()) / f64::from(base.numerator())).abs() < 1e-6);
}
