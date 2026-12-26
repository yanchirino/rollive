use std::thread;
use std::time::{Duration, Instant};

use rollive_desktop::media::{MediaFrame, MediaHub};
use rollive_desktop::slideshow::{
    SlideLoader, SlideView, SlideshowPlayer, SlideshowState, compose, fit_slide, slide_files,
};
use rollive_media::Frame;
use rollive_scene::{
    MediaCommand, MediaState, SlideMode, SlidePlayback, SlideTransition, SlideshowBehavior,
    SlideshowSettings, SourceKind,
};
use rollive_setup::{Setup, SetupKind, SourceHotkey};

const TICK_MS: u64 = 50;

struct Run {
    state: SlideshowState,
    start: Instant,
    ms: u64,
}

impl Run {
    fn new(settings: &SlideshowSettings, count: usize) -> Self {
        let start = Instant::now();
        Self {
            state: SlideshowState::new(settings, count, start),
            start,
            ms: 0,
        }
    }

    fn now(&self) -> Instant {
        self.start + Duration::from_millis(self.ms)
    }

    /// Ticks every 50 ms up to `ms`.
    fn until(&mut self, ms: u64) -> &mut Self {
        while self.ms < ms {
            self.ms = (self.ms + TICK_MS).min(ms);
            self.state.tick(self.now());
        }
        self
    }

    fn view(&self) -> SlideView {
        self.state.view(self.now())
    }

    fn command(&mut self, command: MediaCommand) {
        self.state.command(command, self.now());
    }
}

fn three(settings: &SlideshowSettings) -> Run {
    Run::new(settings, 3)
}

#[test]
fn new_slideshows_fade_every_two_point_seven_seconds_and_loop() {
    let defaults = SlideshowSettings::default();
    assert_eq!(defaults.cycle_ms(), 2_700);
    let mut run = three(&defaults);
    assert_eq!(run.state.state(), MediaState::Playing);
    assert_eq!(run.view().to, Some(0));
    run.until(2_650);
    assert_eq!(run.view().to, Some(0));
    run.until(2_750);
    let view = run.view();
    assert_eq!((view.from, view.to), (Some(0), Some(1)));
    assert!(view.progress < 1.0);
    run.until(3_500);
    assert!((run.view().progress - 1.0).abs() < f32::EPSILON);
    run.until(8_150);
    assert_eq!(run.view().to, Some(0));
}

#[test]
fn cuts_change_after_the_slide_time_alone() {
    let cut = SlideshowSettings {
        transition: SlideTransition::Cut,
        slide_time_ms: 10,
        ..SlideshowSettings::default()
    };
    assert_eq!(cut.cycle_ms(), 50);
    let fading = SlideshowSettings {
        slide_time_ms: 10,
        transition_ms: 0,
        ..SlideshowSettings::default()
    };
    assert_eq!(fading.cycle_ms(), 100);
    let mut run = three(&SlideshowSettings {
        slide_time_ms: 500,
        ..cut
    });
    run.until(550);
    let view = run.view();
    assert_eq!((view.to, view.progress), (Some(1), 1.0));
}

#[test]
fn once_stays_on_the_last_slide_or_fades_out_and_ends() {
    let once = SlideshowSettings {
        playback: SlidePlayback::Once,
        transition: SlideTransition::Cut,
        slide_time_ms: 1_000,
        ..SlideshowSettings::default()
    };
    let mut run = three(&once);
    run.until(5_000);
    assert_eq!(run.view().to, Some(2));
    assert_eq!(run.state.state(), MediaState::Playing);
    let mut hidden = three(&SlideshowSettings {
        hide_when_done: true,
        ..once
    });
    hidden.until(3_100);
    assert_eq!(hidden.view().to, None);
    assert_eq!(hidden.state.state(), MediaState::Ended);
}

#[test]
fn manual_slideshows_only_move_on_command_and_never_mid_transition() {
    let mut run = three(&SlideshowSettings {
        mode: SlideMode::Manual,
        ..SlideshowSettings::default()
    });
    assert_eq!(run.state.state(), MediaState::Paused);
    assert!(run.state.is_manual());
    run.until(10_000);
    assert_eq!(run.view().to, Some(0));
    run.command(MediaCommand::Next);
    assert_eq!(run.view().to, Some(1));
    run.until(10_100);
    run.command(MediaCommand::Next);
    assert_eq!(run.view().to, Some(1));
    run.until(11_000);
    run.command(MediaCommand::Previous);
    run.until(12_000);
    run.command(MediaCommand::Previous);
    assert_eq!(run.view().to, Some(2));
    run.command(MediaCommand::Seek { ms: 5 });
    assert_eq!(run.view().to, Some(2));
}

#[test]
fn random_never_repeats_the_current_slide() {
    let mut run = three(&SlideshowSettings {
        playback: SlidePlayback::Random,
        transition: SlideTransition::Cut,
        slide_time_ms: 100,
        ..SlideshowSettings::default()
    });
    let mut last = run.view().to;
    let mut changes = 0;
    for step in 1..100 {
        run.until(step * TICK_MS);
        let now = run.view().to;
        if now != last {
            changes += 1;
            last = now;
        }
    }
    assert!(changes > 20, "{changes}");
    run.until(10_000);
    let before = run.view().to;
    run.command(MediaCommand::Previous);
    assert_ne!(run.view().to, before);
}

#[test]
fn playback_commands_stop_restart_and_toggle() {
    let mut run = three(&SlideshowSettings::default());
    run.until(3_000);
    run.command(MediaCommand::Stop);
    assert_eq!(run.state.state(), MediaState::Stopped);
    assert_eq!(run.view().to, None);
    run.until(9_000);
    assert_eq!(run.view().to, None);
    run.command(MediaCommand::Play);
    assert_eq!(run.view().to, Some(0));
    assert_eq!(run.state.state(), MediaState::Playing);
    run.command(MediaCommand::PlayPause);
    assert_eq!(run.state.state(), MediaState::Paused);
    run.until(20_000);
    assert_eq!(run.view().to, Some(0));
    run.command(MediaCommand::Pause);
    run.command(MediaCommand::Restart);
    assert_eq!(run.state.state(), MediaState::Playing);
    run.until(22_800);
    assert_eq!(run.view().to, Some(0));
    run.command(MediaCommand::Play);
    run.until(25_600);
    assert_eq!(run.view().to, Some(1));
}

#[test]
fn hiding_behaviours_restart_with_a_cut_or_pause() {
    let mut restart = three(&SlideshowSettings {
        behavior: SlideshowBehavior::StopRestart,
        ..SlideshowSettings::default()
    });
    restart.until(3_500);
    assert_eq!(restart.view().to, Some(1));
    restart.state.deactivate();
    restart.state.activate();
    restart.until(3_550);
    let view = restart.view();
    assert_eq!((view.to, view.progress), (Some(0), 1.0));
    let mut pause = three(&SlideshowSettings {
        behavior: SlideshowBehavior::PauseUnpause,
        ..SlideshowSettings::default()
    });
    pause.state.deactivate();
    assert_eq!(pause.state.state(), MediaState::Paused);
    pause.until(10_000);
    assert_eq!(pause.view().to, Some(0));
    pause.state.activate();
    pause.until(12_800);
    assert_eq!(pause.view().to, Some(1));
    let mut always = three(&SlideshowSettings::default());
    always.state.deactivate();
    always.state.activate();
    always.until(2_800);
    assert_eq!(always.view().to, Some(1));
}

#[test]
fn an_empty_list_shows_nothing() {
    let mut run = Run::new(&SlideshowSettings::default(), 0);
    assert_eq!(run.state.state(), MediaState::Stopped);
    run.until(5_000);
    assert_eq!(run.view().to, None);
    run.command(MediaCommand::Next);
    assert_eq!(run.view().to, None);
}

fn solid(width: u32, height: u32, rgba: [u8; 4]) -> Frame {
    Frame {
        width,
        height,
        rgba: rgba.repeat((width * height) as usize),
    }
}

fn pixel(frame: &Frame, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * frame.width + x) * 4) as usize;
    frame.rgba[at..at + 4].try_into().unwrap()
}

#[test]
fn slides_fit_inside_the_slideshow_keeping_their_aspect() {
    let wide = fit_slide(&solid(4, 1, [255, 0, 0, 255]), (8, 8));
    assert_eq!((wide.width, wide.height), (8, 8));
    assert_eq!(pixel(&wide, 0, 0), [0, 0, 0, 0]);
    assert_eq!(pixel(&wide, 0, 3), [255, 0, 0, 255]);
    assert_eq!(pixel(&wide, 7, 4), [255, 0, 0, 255]);
    let tall = fit_slide(&solid(1, 2, [0, 255, 0, 255]), (8, 8));
    assert_eq!(pixel(&tall, 0, 4), [0, 0, 0, 0]);
    assert_eq!(pixel(&tall, 3, 4), [0, 255, 0, 255]);
}

#[test]
fn transitions_mix_fade_swipe_and_slide() {
    let red = solid(4, 1, [255, 0, 0, 255]);
    let blue = solid(4, 1, [0, 0, 255, 255]);
    let slides = |i: usize| Some(if i == 0 { red.clone() } else { blue.clone() });
    let view = |from, to, progress| SlideView { from, to, progress };
    let half = view(Some(0), Some(1), 0.5);
    let faded = compose(half, SlideTransition::Fade, (4, 1), &slides);
    assert_eq!(pixel(&faded, 0, 0), [128, 0, 128, 255]);
    let swiped = compose(half, SlideTransition::Swipe, (4, 1), &slides);
    assert_eq!(pixel(&swiped, 0, 0), [255, 0, 0, 255]);
    assert_eq!(pixel(&swiped, 3, 0), [0, 0, 255, 255]);
    let slid = compose(half, SlideTransition::Slide, (4, 1), &slides);
    assert_eq!(pixel(&slid, 1, 0), [255, 0, 0, 255]);
    assert_eq!(pixel(&slid, 2, 0), [0, 0, 255, 255]);
    let cut = compose(half, SlideTransition::Cut, (4, 1), &slides);
    assert_eq!(pixel(&cut, 0, 0), [0, 0, 255, 255]);
    let out = compose(
        view(Some(0), None, 0.5),
        SlideTransition::Fade,
        (4, 1),
        &slides,
    );
    assert_eq!(pixel(&out, 0, 0), [255, 0, 0, 128]);
    let missing = compose(
        view(None, Some(9), 1.0),
        SlideTransition::Fade,
        (4, 1),
        &|_| None,
    );
    assert_eq!(pixel(&missing, 0, 0), [0, 0, 0, 0]);
}

fn png(path: &std::path::Path, rgba: [u8; 4]) {
    image::RgbaImage::from_pixel(4, 2, image::Rgba(rgba))
        .save(path)
        .unwrap();
}

#[test]
fn folders_bring_their_images_in_name_order() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("fotos");
    std::fs::create_dir(&folder).unwrap();
    png(&folder.join("b.PNG"), [0; 4]);
    std::fs::write(folder.join("a.jpg"), "x").unwrap();
    std::fs::write(folder.join("notas.txt"), "x").unwrap();
    std::fs::create_dir(folder.join("sub.png")).unwrap();
    let single = dir.path().join("z.webp");
    let files = slide_files(&[
        single.to_string_lossy().into_owned(),
        String::new(),
        folder.to_string_lossy().into_owned(),
    ]);
    assert_eq!(files, [single, folder.join("a.jpg"), folder.join("b.PNG")]);
}

#[test]
fn the_loader_keeps_only_slides_near_the_current_one() {
    let dir = tempfile::tempdir().unwrap();
    let paths: Vec<_> = (0..14)
        .map(|n| {
            let path = dir.path().join(format!("{n:02}.png"));
            png(&path, [n * 10, 0, 0, 255]);
            path
        })
        .collect();
    let mut loader = SlideLoader::new(paths, (8, 4));
    loader.keep_near(0, &[]);
    let deadline = Instant::now() + Duration::from_secs(5);
    // Slides load in no fixed order, so wait for both ends the assertions read.
    while (loader.slide(0).is_none() || loader.slide(5).is_none()) && Instant::now() < deadline {
        loader.receive();
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(loader.slide(5).unwrap().width, 8);
    assert!(loader.slide(7).is_none());
    loader.keep_near(7, &[0]);
    assert!(loader.slide(0).is_some() && loader.slide(1).is_none());
    let mut empty = SlideLoader::new(Vec::new(), (8, 4));
    empty.keep_near(0, &[]);
    assert!(!empty.receive());
}

#[test]
fn slideshow_sources_show_their_slides_through_the_hub() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("1.png");
    png(&first, [255, 0, 0, 255]);
    let settings = SlideshowSettings {
        files: vec![first.to_string_lossy().into_owned()],
        transition: SlideTransition::Cut,
        mode: SlideMode::Manual,
        width: 8,
        height: 4,
        ..SlideshowSettings::default()
    };
    let mut setup = Setup::new("A", SetupKind::Record, "Escena");
    let id = setup
        .scenes
        .add_source(
            setup.scenes.program,
            "Fotos",
            SourceKind::Slideshow(settings.clone()),
        )
        .unwrap();
    let hub = MediaHub::default();
    let start = Instant::now();
    let mut shown = None;
    for step in 0..400 {
        let now = start + Duration::from_millis(step);
        hub.sync(&setup.scenes, now);
        for (source, change) in hub.frames(&setup.scenes, now) {
            if let MediaFrame::Show(frame) = change
                && source == id
                && frame.rgba[(2 * 8 + 4) * 4] == 255
            {
                shown = Some(frame);
            }
        }
        if shown.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let frame = shown.expect("slide shown");
    assert_eq!((frame.width, frame.height), (8, 4));
    let status = hub
        .statuses(start)
        .into_iter()
        .find(|s| s.source == id)
        .unwrap();
    assert_eq!(status.slide.map(|s| (s.index, s.count)), Some((0, 1)));
    assert_eq!(status.state, MediaState::Paused);
    hub.hotkey(id, SourceHotkey::SlideNext, start);
    assert!(hub.command(id, MediaCommand::Stop, start));
    let stopped = hub
        .statuses(start)
        .into_iter()
        .find(|s| s.source == id)
        .unwrap();
    assert_eq!(stopped.state, MediaState::Stopped);
    let mut player = SlideshowPlayer::new(settings, false, start);
    player.set_active(true);
    player.set_active(false);
    player.tick(start);
    player.command(MediaCommand::Next, start);
    assert!(player.video(start).is_some());
    assert!(player.video(start).is_none());
    assert_eq!(player.settings().width, 8);
    setup.scenes.remove_source(id).unwrap();
    hub.sync(&setup.scenes, start);
    assert_eq!(hub.statuses(start).len(), 0);
}
