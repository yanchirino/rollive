mod support;

use std::time::Duration;

use rollive_render::{Canvas, Compositor, Draw, Gpu, ItemFades, Rect, compose};
use rollive_scene::{
    BlendMode, Bounds, Deinterlace, DeinterlaceMode, FieldOrder, FilterKind, FilterType,
    ScaleFilter, SceneCollection, SourceId, SourceKind, Transform,
};
use support::pixel;

const SIZE: (u32, u32) = (16, 16);

fn compositor() -> Compositor {
    Compositor::new(Gpu::headless().expect("gpu available"), SIZE)
}

fn whole(source: SourceId) -> Draw {
    Draw::new(
        source,
        Transform {
            bounds: Bounds::Stretch,
            ..Transform::fill(16.0, 16.0)
        },
    )
}

fn blended(mode: BlendMode, below: u32, above: u32) -> [u8; 4] {
    let (bg, top) = (SourceId::new(), SourceId::new());
    let mut c = compositor();
    c.set_color(bg, below, SIZE);
    c.set_color(top, above, SIZE);
    let over = Draw {
        blend_mode: mode,
        ..whole(top)
    };
    c.render(Canvas::Program, &[whole(bg), over]);
    pixel(&mut c, Canvas::Program, 4, 4)
}

#[test]
fn blend_modes_combine_with_what_is_below() {
    let grey = 0x8080_80ff;
    assert_eq!(
        blended(BlendMode::Multiply, grey, 0xffff_ffff),
        [128, 128, 128, 255]
    );
    assert_eq!(
        blended(BlendMode::Multiply, grey, 0x0000_00ff)[..3],
        [0, 0, 0]
    );
    assert_eq!(
        blended(BlendMode::Additive, 0xff00_00ff, 0x0000_ffff),
        [255, 0, 255, 255]
    );
    assert_eq!(
        blended(BlendMode::Subtract, 0xffff_ffff, 0xff00_00ff)[..3],
        [0, 255, 255]
    );
    assert_eq!(
        blended(BlendMode::Lighten, 0xff00_00ff, 0x00ff_00ff)[..3],
        [255, 255, 0]
    );
    assert_eq!(
        blended(BlendMode::Darken, 0xffff_00ff, 0x00ff_ffff)[..3],
        [0, 255, 0]
    );
    assert_eq!(
        blended(BlendMode::Screen, 0x0000_00ff, 0xff00_00ff)[..3],
        [255, 0, 0]
    );
}

#[test]
fn point_scaling_keeps_pixel_art_sharp() {
    let mut scenes = SceneCollection::new("A");
    let s = scenes.program;
    let art = scenes
        .add_source(
            s,
            "art",
            SourceKind::Image(rollive_scene::ImageSettings::default()),
        )
        .unwrap();
    let item = scenes.scene(s).unwrap().items[0].id;
    let big = Transform {
        scale_x: 8.0,
        scale_y: 8.0,
        ..Transform::native()
    };
    scenes.set_transform(s, item, big).unwrap();
    let mut c = compositor();
    let checker = [
        [255, 0, 0, 255],
        [0, 0, 255, 255],
        [0, 0, 255, 255],
        [255, 0, 0, 255],
    ];
    c.set_pixels(art, (2, 2), checker.as_flattened());
    let render = |c: &mut Compositor, scenes: &SceneCollection| {
        let draws = compose(scenes, s, SIZE, &ItemFades::default()).draws;
        c.render(Canvas::Program, &draws);
        pixel(c, Canvas::Program, 7, 3)
    };
    let smooth = render(&mut c, &scenes);
    for filter in [
        ScaleFilter::Point,
        ScaleFilter::Bicubic,
        ScaleFilter::Lanczos,
        ScaleFilter::Area,
    ] {
        scenes
            .edit_item(s, item, |i| i.scale_filter = filter)
            .unwrap();
        let sharp = render(&mut c, &scenes);
        if filter == ScaleFilter::Point {
            assert_eq!(sharp, [255, 0, 0, 255]);
            assert_ne!(smooth, sharp);
        } else {
            assert!(sharp[0] > sharp[2], "{filter:?}: {sharp:?}");
        }
    }
    let tiny = Transform {
        scale_x: 0.25,
        scale_y: 0.25,
        ..Transform::native()
    };
    c.set_pixels(art, (16, 16), &[0, 255, 0, 255].repeat(256));
    scenes.set_transform(s, item, tiny).unwrap();
    let draws = compose(&scenes, s, SIZE, &ItemFades::default()).draws;
    c.render(Canvas::Program, &draws);
    assert_eq!(pixel(&mut c, Canvas::Program, 1, 1), [0, 255, 0, 255]);
}

/// Even rows red and odd rows blue, or the other way round when `swapped`: a frame whose two
/// fields differ.
fn combed(swapped: bool) -> Vec<u8> {
    (0..4)
        .flat_map(|row| {
            let red = (row % 2 == 0) != swapped;
            let colour = if red {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            };
            colour.repeat(4)
        })
        .collect()
}

fn deinterlaced(mode: DeinterlaceMode, frames: usize, at_ms: u64) -> [[u8; 4]; 2] {
    let cam = SourceId::new();
    let mut c = compositor();
    let settings = Deinterlace {
        mode,
        field_order: FieldOrder::Top,
    };
    for frame in 0..frames {
        c.set_pixels(cam, (4, 4), &combed(frame % 2 == 1));
        let at = Duration::from_millis(40 * frame as u64);
        c.deinterlace(cam, settings, at);
    }
    c.deinterlace(cam, settings, Duration::from_millis(at_ms));
    let sharp = Draw {
        scale_filter: ScaleFilter::Point,
        ..whole(cam)
    };
    c.render(Canvas::Program, &[sharp]);
    [9, 13].map(|y| pixel(&mut c, Canvas::Program, 1, y))
}

#[test]
fn deinterlacing_removes_the_comb() {
    assert_eq!(
        deinterlaced(DeinterlaceMode::Disable, 1, 0)[0][..3],
        [255, 0, 0]
    );
    for mode in [
        DeinterlaceMode::Discard,
        DeinterlaceMode::Linear,
        DeinterlaceMode::Yadif,
    ] {
        let [r, _, b, _] = deinterlaced(mode, 2, 40)[0];
        assert!(r == 0 || b == 0, "{mode:?} keeps one field");
    }
    let [r, _, b, _] = deinterlaced(DeinterlaceMode::Blend, 1, 0)[0];
    assert!(r > 100 && b > 100);
}

#[test]
fn rate_doubling_modes_switch_field_halfway_through_a_frame() {
    for mode in [
        DeinterlaceMode::Retro,
        DeinterlaceMode::Linear2x,
        DeinterlaceMode::Yadif2x,
        DeinterlaceMode::Blend2x,
    ] {
        let first = deinterlaced(mode, 2, 41);
        let second = deinterlaced(mode, 2, 61);
        assert_ne!(first, second, "{mode:?}");
    }
    assert!(DeinterlaceMode::Yadif2x.doubles_rate());
    assert!(!DeinterlaceMode::Yadif.doubles_rate());
}

#[test]
fn a_frame_outgrowing_its_shared_buffers_still_draws_every_pass() {
    let (red, blue) = (SourceId::new(), SourceId::new());
    let mut c = compositor();
    c.set_color(red, 0xff00_00ff, SIZE);
    c.set_color(blue, 0x0000_ffff, SIZE);
    let corner = Rect {
        x: 0.0,
        y: 0.0,
        width: 8.0,
        height: 8.0,
    };
    let mut draws = vec![whole(red); 400];
    draws.push(Draw::stretched(blue, corner));
    c.render(Canvas::Program, &draws);
    assert_eq!(pixel(&mut c, Canvas::Program, 2, 2), [0, 0, 255, 255]);
    assert_eq!(pixel(&mut c, Canvas::Program, 12, 12), [255, 0, 0, 255]);

    let neutral = FilterKind::neutral(FilterType::ColorCorrection);
    let mut brighter = neutral.clone();
    if let FilterKind::ColorCorrection { brightness, .. } = &mut brighter {
        *brightness = 0.25;
    }
    let filtered = |chain: &[&FilterKind]| {
        let gray = SourceId::new();
        let mut c = compositor();
        c.set_pixels(gray, SIZE, &[96, 96, 96, 255].repeat(256));
        c.apply_filters(gray, chain, Duration::ZERO);
        c.render(Canvas::Program, &[whole(gray)]);
        pixel(&mut c, Canvas::Program, 4, 4)
    };
    let single = filtered(&[&brighter]);
    let mut long = vec![&neutral; 400];
    long.push(&brighter);
    assert_ne!(single, [96, 96, 96, 255]);
    assert_eq!(filtered(&long), single);
}
