use std::io::Write;
use std::time::Duration;

use async_delay::async_delay;
use rollive_desktop::preview::SourceFilters;
use rollive_render::{Compositor, Gpu};
use rollive_scene::{
    FilterKind, FilterType, MaskMode, SceneCollection, SceneCommand, SourceId, SourceKind,
};

#[path = "support/async_delay.rs"]
mod async_delay;

#[test]
fn loads_each_lut_once_and_skips_unreadable_files() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("look.cube");
    let mut file = std::fs::File::create(&good).unwrap();
    writeln!(file, "LUT_3D_SIZE 1\n0.5 0.5 0.5").unwrap();
    let mut scenes = SceneCollection::new("A");
    let scene = scenes.program;
    let id = scenes
        .add_source(
            scene,
            "c",
            SourceKind::Color {
                rgba: 0xff00_00ff,
                width: 1920,
                height: 1080,
            },
        )
        .unwrap();
    for _ in 0..3 {
        scenes
            .apply(SceneCommand::AddFilter {
                source: id,
                filter: FilterType::Lut,
            })
            .unwrap();
    }
    let paths = [
        good.to_string_lossy().into_owned(),
        "/missing.cube".into(),
        String::new(),
    ];
    for (filter, path) in scenes.sources[0].filters.clone().into_iter().zip(paths) {
        let mut edited = filter;
        edited.kind = FilterKind::Lut {
            path,
            amount: 1.0,
            passthrough_alpha: false,
        };
        scenes
            .apply(SceneCommand::UpdateFilter {
                source: id,
                filter: edited,
            })
            .unwrap();
    }
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), (16, 16));
    compositor.set_color(id, 0xff00_00ff, (1920, 1080));
    let mut filters = SourceFilters::default();
    filters.apply(&mut compositor, &scenes, Duration::ZERO, |_| true);
    filters.apply(&mut compositor, &scenes, Duration::ZERO, |_| true);
    assert!(compositor.has_lut(&good.to_string_lossy()));
    assert!(!compositor.has_lut("/missing.cube"));
}

#[test]
fn loads_mask_images_and_skips_unreadable_ones() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("mask.png");
    let frame = rollive_content::Frame {
        width: 2,
        height: 2,
        rgba: [255, 255, 255, 128].repeat(4),
    };
    std::fs::write(&good, rollive_content::encode_png(&frame).unwrap()).unwrap();
    let mut scenes = SceneCollection::new("A");
    let id = scenes
        .add_source(
            scenes.program,
            "c",
            SourceKind::Color {
                rgba: 0xff00_00ff,
                width: 1920,
                height: 1080,
            },
        )
        .unwrap();
    for path in [good.to_string_lossy().into_owned(), "/missing.png".into()] {
        scenes.add_filter(id, FilterType::ImageMask).unwrap();
        let mut edited = scenes.sources[0].filters.last().unwrap().clone();
        edited.kind = FilterKind::ImageMask {
            path,
            mode: MaskMode::Multiply,
            color: 0xffff_ffff,
            opacity: 1.0,
            stretch: false,
        };
        scenes.update_filter(id, edited).unwrap();
    }
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), (16, 16));
    compositor.set_color(id, 0xff00_00ff, (1920, 1080));
    let mut filters = SourceFilters::default();
    filters.apply(&mut compositor, &scenes, Duration::ZERO, |_| true);
    filters.apply(&mut compositor, &scenes, Duration::ZERO, |_| true);
    assert!(compositor.has_mask(&good.to_string_lossy()));
    assert!(!compositor.has_mask("/missing.png"));
}

#[test]
fn live_frames_wait_for_their_source_async_delay() {
    let mut scenes = SceneCollection::new("A");
    let add = |scenes: &mut SceneCollection, name| {
        scenes
            .add_source(scenes.program, name, SourceKind::color())
            .unwrap()
    };
    let (cam, screen) = (add(&mut scenes, "cam"), add(&mut scenes, "screen"));
    async_delay(&mut scenes, cam, 100);
    let frame = std::sync::Arc::new(rollive_media::VideoFrame::from(
        rollive_content::Frame::solid(0xff00_00ff),
    ));
    let mut filters = SourceFilters::default();
    let at = Duration::from_millis;
    let both = vec![(cam, frame.clone()), (screen, frame.clone())];
    let due: Vec<_> = filters
        .delay(both.clone(), &scenes, at(0))
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(due, [screen]);
    assert_eq!(filters.delay(both, &scenes, at(100)).len(), 2);
    let ghost = SourceId::new();
    assert_eq!(
        filters.delay(vec![(ghost, frame)], &scenes, at(200)).len(),
        1
    );
}

#[test]
fn hidden_sources_are_neither_filtered_nor_load_their_tables() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("look.cube");
    let mut file = std::fs::File::create(&good).unwrap();
    writeln!(file, "LUT_3D_SIZE 1\n0.5 0.5 0.5").unwrap();
    let mut scenes = SceneCollection::new("A");
    let id = scenes
        .add_source(scenes.program, "c", SourceKind::color())
        .unwrap();
    let filter = scenes.add_filter(id, FilterType::Lut).unwrap();
    let mut edited = scenes.sources[0].filters[0].clone();
    assert_eq!(edited.id, filter);
    edited.kind = FilterKind::Lut {
        path: good.to_string_lossy().into_owned(),
        amount: 1.0,
        passthrough_alpha: false,
    };
    scenes.update_filter(id, edited).unwrap();
    let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), (16, 16));
    compositor.set_color(id, 0xff00_00ff, (1920, 1080));
    let mut filters = SourceFilters::default();
    filters.apply(&mut compositor, &scenes, Duration::ZERO, |_| false);
    assert!(!compositor.has_lut(&good.to_string_lossy()));
    filters.apply(&mut compositor, &scenes, Duration::ZERO, |shown| {
        shown == id
    });
    assert!(compositor.has_lut(&good.to_string_lossy()));
}
