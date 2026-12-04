use std::fs::File;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use image::codecs::gif::GifEncoder;
use image::{Delay, Frame as GifFrame, Rgba, RgbaImage};
use rollive_desktop::preview::{
    ContentCache, IMAGE_CHECK_INTERVAL, ImageChange, ImageContent, TextFileWatcher,
};
use rollive_scene::{ImageSettings, SourceKind, TextInput, TextSettings};
use rollive_setup::{Setup, SetupKind};

fn png(path: &Path, rgba: [u8; 4]) {
    RgbaImage::from_pixel(2, 2, Rgba(rgba)).save(path).unwrap();
}

/// Moves the file's modification time on, as a save a moment later would.
fn touch_later(path: &Path, seconds: u64) {
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() + Duration::from_secs(seconds))
        .unwrap();
}

fn shown(change: Option<ImageChange>) -> [u8; 4] {
    match change {
        Some(ImageChange::Show(frame)) => frame.rgba[..4].try_into().unwrap(),
        other => panic!("expected a picture, got {other:?}"),
    }
}

#[test]
fn images_reload_when_their_file_changes_and_recover_from_broken_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("logo.png");
    std::fs::write(&path, "roto").unwrap();
    let start = Instant::now();
    let mut image = ImageContent::new(ImageSettings::file(&path.to_string_lossy()), start);
    assert_eq!(image.update(true, true, start), None);
    png(&path, [255, 0, 0, 255]);
    touch_later(&path, 5);
    assert_eq!(
        image.update(true, true, start + Duration::from_millis(500)),
        None
    );
    let later = start + IMAGE_CHECK_INTERVAL;
    assert_eq!(shown(image.update(true, true, later)), [255, 0, 0, 255]);
    assert_eq!(image.update(true, true, later), None);
    png(&path, [0, 0, 255, 255]);
    touch_later(&path, 10);
    let again = later + IMAGE_CHECK_INTERVAL;
    assert_eq!(shown(image.update(true, true, again)), [0, 0, 255, 255]);
    png(&path, [0, 255, 0, 255]);
    touch_later(&path, 15);
    let hidden = again + IMAGE_CHECK_INTERVAL;
    assert_eq!(image.update(false, false, hidden), None);
}

#[test]
fn images_unload_while_hidden_when_asked() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("logo.png");
    png(&path, [10, 20, 30, 128]);
    let start = Instant::now();
    let settings = ImageSettings {
        unload_when_hidden: true,
        linear_alpha: true,
        ..ImageSettings::file(&path.to_string_lossy())
    };
    let mut image = ImageContent::new(settings, start);
    assert_eq!(shown(image.update(true, true, start)), [10, 20, 30, 128]);
    assert_eq!(image.update(false, false, start), Some(ImageChange::Clear));
    assert_eq!(image.update(false, false, start), None);
    assert_eq!(shown(image.update(true, false, start)), [10, 20, 30, 128]);
    let mut encoded = ImageContent::new(ImageSettings::file(&path.to_string_lossy()), start);
    let soft = shown(encoded.update(true, true, start));
    assert_ne!(soft, [10, 20, 30, 128]);
    assert_eq!(soft[3], 128);
}

#[test]
fn animated_gifs_play_and_start_over_when_activated() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("anim.gif");
    let mut encoder = GifEncoder::new(File::create(&path).unwrap());
    for shade in [0_u8, 200] {
        let picture = RgbaImage::from_pixel(2, 2, Rgba([shade, 0, 0, 255]));
        let delay = Delay::from_numer_denom_ms(100, 1);
        encoder
            .encode_frame(GifFrame::from_parts(picture, 0, 0, delay))
            .unwrap();
    }
    drop(encoder);
    let start = Instant::now();
    let at = |ms| start + Duration::from_millis(ms);
    let settings = ImageSettings {
        linear_alpha: true,
        ..ImageSettings::file(&path.to_string_lossy())
    };
    let mut image = ImageContent::new(settings, start);
    assert_eq!(shown(image.update(true, true, at(0)))[0], 0);
    assert_eq!(image.update(true, true, at(50)), None);
    assert_eq!(shown(image.update(true, true, at(150)))[0], 200);
    assert_eq!(image.update(true, false, at(160)), None);
    assert_eq!(shown(image.update(true, true, at(170)))[0], 0);
    assert_eq!(image.settings().path, path.to_string_lossy());
}

fn wait_for_upload(cache: &mut ContentCache, setup: &Setup) -> rollive_media::Frame {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let changes = cache.changes(&setup.scenes, Instant::now());
        if let Some((_, frame)) = changes.uploads.into_iter().next() {
            return frame;
        }
        assert!(Instant::now() < deadline, "text never rendered");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn text_from_a_file_renders_again_when_the_file_changes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat.txt");
    std::fs::write(&path, "uno").unwrap();
    let mut setup = Setup::new("A", SetupKind::Record, "Escena");
    let settings = TextSettings {
        input: TextInput::File {
            path: path.to_string_lossy().into_owned(),
        },
        log_mode: true,
        log_lines: 2,
        ..TextSettings::manual("")
    };
    let id = setup
        .scenes
        .add_source(
            setup.scenes.program,
            "Chat",
            SourceKind::Text(settings.clone()),
        )
        .unwrap();
    let mut cache = ContentCache::new();
    let one_line = wait_for_upload(&mut cache, &setup);
    std::fs::write(&path, "uno\ndos\ntres\ncuatro\n").unwrap();
    touch_later(&path, 5);
    let two_lines = wait_for_upload(&mut cache, &setup);
    assert!(two_lines.height > one_line.height * 3 / 2);
    std::fs::remove_file(&path).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !cache
        .changes(&setup.scenes, Instant::now())
        .clears
        .contains(&id)
    {
        assert!(Instant::now() < deadline, "missing file never cleared");
        thread::sleep(Duration::from_millis(20));
    }
    setup.scenes.remove_source(id).unwrap();
    assert_eq!(cache.changes(&setup.scenes, Instant::now()).alive.len(), 0);
}

#[test]
fn the_watcher_reads_on_its_own_thread_and_reports_unreadable_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.txt");
    let watcher = TextFileWatcher::spawn(path.clone(), None, Duration::from_millis(10));
    let deadline = Instant::now() + Duration::from_secs(5);
    while watcher.latest().0 == 0 {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(watcher.latest().1, None);
    std::fs::write(&path, "hola").unwrap();
    while watcher.latest().1.as_deref() != Some("hola") {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    }
}
