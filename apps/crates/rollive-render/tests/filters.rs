mod support;

use std::time::Duration;

use rollive_media::{Lut, LutDim, f16, srgb_to_linear};
use rollive_render::{Canvas, Compositor, Gpu, ItemFades, compose};
use rollive_scene::{
    Bounds, FilterKind, FilterType, KeyAdjust, KeyColor, MaskMode, ScaleResolution, ScaleSampling,
    SceneCollection, SourceId, SourceKind, Transform,
};
use support::pixel;

const SIZE: (u32, u32) = (16, 16);
const ORANGE: [u8; 4] = [230, 120, 40, 255];
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
const CLEARED: [u8; 4] = [0, 0, 0, 255];

struct Stage {
    scenes: SceneCollection,
    id: SourceId,
    compositor: Compositor,
}

impl Stage {
    fn new() -> Self {
        let mut scenes = SceneCollection::new("A");
        let s = scenes.program;
        let id = scenes.add_source(s, "img", SourceKind::color()).unwrap();
        let item = scenes.scene(s).unwrap().items[0].id;
        let whole = Transform {
            bounds: Bounds::Stretch,
            ..Transform::fill(16.0, 16.0)
        };
        scenes.set_transform(s, item, whole).unwrap();
        let mut compositor = Compositor::new(Gpu::headless().expect("gpu available"), SIZE);
        compositor.set_lut("identity", &identity_cube());
        compositor.set_lut("invert", &inverting_curve());
        compositor.set_mask("clear", (1, 1), &[255, 255, 255, 0]);
        compositor.set_mask("red", (1, 1), &RED);
        compositor.set_mask("half", (1, 2), &[255, 255, 255, 255, 255, 255, 255, 0]);
        Self {
            scenes,
            id,
            compositor,
        }
    }

    fn upload(&mut self, size: (u32, u32), rgba: &[u8]) {
        self.compositor.set_pixels(self.id, size, rgba);
    }

    fn run(&mut self, filters: &[FilterKind], ms: u64) {
        let kinds: Vec<&FilterKind> = filters.iter().collect();
        self.compositor
            .apply_filters(self.id, &kinds, Duration::from_millis(ms));
    }

    fn at(&mut self, x: u32, y: u32) -> [u8; 4] {
        let fades = ItemFades::default();
        let draws = compose(&self.scenes, self.scenes.program, SIZE, &fades).draws;
        self.compositor.render(Canvas::Program, &draws);
        pixel(&mut self.compositor, Canvas::Program, x, y)
    }

    fn size(&self) -> (u32, u32) {
        self.compositor
            .source_sizes()
            .into_iter()
            .find(|(id, _)| *id == self.id)
            .map(|(_, size)| size)
            .unwrap()
    }
}

fn shown(rgba: [u8; 4], filters: &[FilterKind]) -> [u8; 4] {
    let mut stage = Stage::new();
    stage.upload((4, 4), &rgba.repeat(16));
    stage.run(filters, 0);
    stage.at(8, 8)
}

fn half(values: [f32; 4]) -> [f16; 4] {
    values.map(f16::from_f32)
}

fn identity_cube() -> Lut {
    const NODES: u8 = 33;
    let node = |i: u8| srgb_to_linear(f32::from(i) / f32::from(NODES - 1));
    let mut texels = Vec::new();
    for b in 0..NODES {
        for g in 0..NODES {
            for r in 0..NODES {
                texels.extend(half([node(r), node(g), node(b), 1.0]));
            }
        }
    }
    Lut {
        dim: LutDim::D3,
        size: u32::from(NODES),
        domain_min: [0.0; 3],
        domain_max: [1.0; 3],
        texels,
    }
}

fn inverting_curve() -> Lut {
    let mut texels = half([1.0; 4]).to_vec();
    texels.extend(half([0.0, 0.0, 0.0, 1.0]));
    Lut {
        dim: LutDim::D1,
        size: 2,
        domain_min: [0.0; 3],
        domain_max: [1.0; 3],
        texels,
    }
}

fn linear(encoded: u8) -> f32 {
    srgb_to_linear(f32::from(encoded) / 255.0)
}

fn encoded(linear: f32) -> u8 {
    let v = linear.clamp(0.0, 1.0);
    let e = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = (e * 255.0).round() as u8;
    byte
}

fn near(actual: [u8; 4], expected: [u8; 4], tolerance: u8) -> bool {
    actual
        .iter()
        .zip(expected)
        .all(|(a, e)| a.abs_diff(e) <= tolerance)
}

#[derive(Clone, Copy)]
struct Correction {
    gamma: f32,
    contrast: f32,
    brightness: f32,
    saturation: f32,
    hue_shift: f32,
    opacity: f32,
    multiply: u32,
    add: u32,
}

impl Default for Correction {
    fn default() -> Self {
        Self {
            gamma: 0.0,
            contrast: 0.0,
            brightness: 0.0,
            saturation: 0.0,
            hue_shift: 0.0,
            opacity: 1.0,
            multiply: 0xffff_ffff,
            add: 0x0000_00ff,
        }
    }
}

impl Correction {
    fn kind(self) -> FilterKind {
        FilterKind::ColorCorrection {
            gamma: self.gamma,
            contrast: self.contrast,
            brightness: self.brightness,
            saturation: self.saturation,
            hue_shift: self.hue_shift,
            opacity: self.opacity,
            multiply: self.multiply,
            add: self.add,
        }
    }
}

fn opaque([r, g, b]: [u8; 3]) -> [u8; 4] {
    [r, g, b, 255]
}

#[test]
fn neutral_video_filters_keep_the_picture() {
    let mut kinds: Vec<FilterKind> = FilterType::ALL
        .into_iter()
        .map(FilterKind::neutral)
        .collect();
    kinds.push(FilterKind::Lut {
        path: "identity".into(),
        amount: 1.0,
        passthrough_alpha: false,
    });
    for kind in kinds {
        if matches!(
            kind,
            FilterKind::ChromaKey { .. } | FilterKind::ColorKey { .. }
        ) {
            continue;
        }
        let shown = shown(ORANGE, std::slice::from_ref(&kind));
        assert!(near(shown, ORANGE, 2), "{kind:?}: {shown:?}");
    }
}

#[test]
fn mid_grey_survives_the_exact_srgb_round_trip() {
    let grey = [128, 128, 128, 255];
    for kind in [FilterType::ColorCorrection, FilterType::LumaKey] {
        assert_eq!(shown(grey, &[FilterKind::neutral(kind)]), grey);
    }
}

#[test]
fn color_correction_follows_the_reference_matrix() {
    let input = [200, 100, 50, 255];
    let rgb = |f: fn(f32) -> f32| opaque([0, 1, 2].map(|i| encoded(f(linear(input[i])))));
    let with = |c: Correction| shown(input, &[c.kind()]);
    let doubled = Correction {
        contrast: 1.0,
        ..Correction::default()
    };
    assert!(near(with(doubled), rgb(|v| v * 2.0), 1));
    assert_eq!(shown(CLEARED, &[doubled.kind()]), CLEARED);
    let softer = Correction {
        contrast: -1.0,
        ..Correction::default()
    };
    assert!(near(with(softer), rgb(|v| v * 0.5), 1));
    let gamma = Correction {
        gamma: 1.0,
        ..Correction::default()
    };
    assert!(near(with(gamma), rgb(f32::sqrt), 1));
    let lifted = Correction {
        brightness: 0.1,
        ..Correction::default()
    };
    assert!(near(with(lifted), rgb(|v| v + 0.1), 1));
    let grey = Correction {
        saturation: -1.0,
        ..Correction::default()
    };
    assert!(near(
        shown(RED, &[grey.kind()]),
        opaque([encoded(0.299); 3]),
        1
    ));
    let tint = Correction {
        multiply: 0xff00_00ff,
        add: 0x0000_80ff,
        ..Correction::default()
    };
    assert!(near(shown(WHITE, &[tint.kind()]), [255, 0, 128, 255], 1));
    let hidden = Correction {
        opacity: 0.0,
        ..Correction::default()
    };
    assert_eq!(shown(RED, &[hidden.kind()]), CLEARED);
}

#[test]
fn hue_rotates_colours_around_the_grey_axis() {
    let half_turn = Correction {
        hue_shift: 180.0,
        ..Correction::default()
    }
    .kind();
    let grey = [90, 90, 90, 255];
    assert!(near(shown(grey, std::slice::from_ref(&half_turn)), grey, 1));
    let [r, g, b, _] = shown(RED, &[half_turn]);
    assert!(r < 10 && g > 150 && b > 150, "{r} {g} {b}");
}

fn chroma(color: KeyColor, adjust: KeyAdjust) -> FilterKind {
    FilterKind::ChromaKey {
        color,
        similarity: 400.0,
        smoothness: 80.0,
        spill: 100.0,
        adjust,
    }
}

#[test]
fn chroma_key_removes_its_backdrop_and_keeps_skin() {
    let none = KeyAdjust::default();
    assert_eq!(shown(GREEN, &[chroma(KeyColor::Green, none)]), CLEARED);
    assert_eq!(
        shown([0, 153, 255, 255], &[chroma(KeyColor::Blue, none)]),
        CLEARED
    );
    let magenta = [255, 0, 255, 255];
    assert_eq!(shown(magenta, &[chroma(KeyColor::Magenta, none)]), CLEARED);
    assert_eq!(
        shown(RED, &[chroma(KeyColor::Custom(0xff00_00ff), none)]),
        CLEARED
    );
    assert_eq!(shown(RED, &[chroma(KeyColor::Red, none)]), CLEARED);
    let skin = [220, 160, 130, 255];
    assert!(near(shown(skin, &[chroma(KeyColor::Green, none)]), skin, 2));
}

#[test]
fn chroma_key_adjusts_what_it_keeps() {
    let faded = KeyAdjust {
        opacity: 0.5,
        ..KeyAdjust::default()
    };
    let skin = [220, 160, 130, 255];
    let kept = shown(skin, &[chroma(KeyColor::Green, faded)]);
    let expected = opaque([0, 1, 2].map(|i| encoded(linear(skin[i]) * 0.5)));
    assert!(near(kept, expected, 1));
    let brighter = KeyAdjust {
        contrast: 1.0,
        brightness: 0.0,
        gamma: 0.0,
        opacity: 1.0,
    };
    let lifted = shown(skin, &[chroma(KeyColor::Green, brighter)]);
    let expected = opaque([0, 1, 2].map(|i| encoded(linear(skin[i]) * 2.0)));
    assert!(near(lifted, expected, 1));
}

#[test]
fn color_key_removes_its_colour_and_adjusts_the_rest() {
    let key = |color| FilterKind::ColorKey {
        color,
        similarity: 80.0,
        smoothness: 50.0,
        adjust: KeyAdjust {
            gamma: -1.0,
            ..KeyAdjust::default()
        },
    };
    assert_eq!(shown(RED, &[key(KeyColor::Red)]), CLEARED);
    assert_eq!(shown(BLUE, &[key(KeyColor::Blue)]), CLEARED);
    assert_eq!(
        shown([255, 0, 255, 255], &[key(KeyColor::Magenta)]),
        CLEARED
    );
    assert_eq!(shown(GREEN, &[key(KeyColor::Green)]), CLEARED);
    assert_eq!(shown(WHITE, &[key(KeyColor::Custom(0xffff_ffff))]), CLEARED);
    let grey = [128, 128, 128, 255];
    let darker = opaque([encoded(linear(128).powi(2)); 3]);
    assert!(near(shown(grey, &[key(KeyColor::Green)]), darker, 1));
}

#[test]
fn luma_key_ramps_inside_its_range() {
    let luma = |min, min_smooth, max, max_smooth| FilterKind::LumaKey {
        max,
        max_smooth,
        min,
        min_smooth,
    };
    let low = [luma(0.2, 0.1, 1.0, 0.0)];
    let at_min = encoded(0.199);
    assert_eq!(shown([at_min, at_min, at_min, 255], &low), CLEARED);
    let past = encoded(0.31);
    assert_eq!(shown([past, past, past, 255], &low)[0], past);
    let between = encoded(0.25);
    let ramped = shown([between, between, between, 255], &low)[0];
    assert!(ramped > 0 && ramped < between);
    let high = [luma(0.0, 0.0, 0.5, 0.0)];
    assert_eq!(shown(WHITE, &high), CLEARED);
    let soft_high = [luma(0.0, 0.0, 0.8, 0.3)];
    let bright = encoded(0.7);
    let faded = shown([bright, bright, bright, 255], &soft_high)[0];
    assert!(faded > 0 && faded < bright);
}

#[test]
fn luts_grade_in_linear_light_and_wait_for_their_table() {
    let lut = |path: &str, amount, passthrough_alpha| FilterKind::Lut {
        path: path.into(),
        amount,
        passthrough_alpha,
    };
    let inverted = shown(RED, &[lut("invert", 1.0, false)]);
    assert!(near(inverted, [0, 255, 255, 255], 1));
    let blended = shown(RED, &[lut("invert", 0.5, false)]);
    assert!(near(blended, opaque([encoded(0.5); 3]), 1));
    assert!(near(shown(RED, &[lut("missing", 1.0, false)]), RED, 0));
    assert!(near(
        shown(ORANGE, &[lut("identity", 1.0, true)]),
        ORANGE,
        2
    ));
}

fn crop(relative: bool, edges: [i32; 4], size: (u32, u32)) -> FilterKind {
    FilterKind::CropPad {
        relative,
        left: edges[0],
        top: edges[1],
        right: edges[2],
        bottom: edges[3],
        width: size.0,
        height: size.1,
    }
}

#[test]
fn crop_pad_changes_the_source_size_without_stretching() {
    let mut stage = Stage::new();
    let columns = [RED, GREEN, BLUE, WHITE].concat();
    stage.upload((4, 1), &columns);
    stage.run(&[crop(true, [1, 0, 0, 0], (0, 0))], 0);
    assert_eq!(stage.size(), (3, 1));
    assert_eq!(stage.at(0, 8), GREEN);
    assert_eq!(stage.at(15, 8), WHITE);
    stage.run(&[crop(true, [0, -1, 0, 0], (0, 0))], 0);
    assert_eq!(stage.size(), (4, 2));
    assert_eq!(stage.at(0, 0), CLEARED);
    assert_eq!(stage.at(0, 15), RED);
    stage.run(&[crop(false, [2, 0, 0, 0], (2, 1))], 0);
    assert_eq!(stage.size(), (2, 1));
    assert_eq!(stage.at(0, 8), BLUE);
    stage.run(&[crop(true, [3, 0, 3, 0], (0, 0))], 0);
    assert_eq!(stage.size(), (1, 1));
}

fn scale(sampling: ScaleSampling, resolution: ScaleResolution, undistort: bool) -> FilterKind {
    FilterKind::Scale {
        sampling,
        resolution,
        undistort,
    }
}

#[test]
fn scale_resamples_to_its_resolution() {
    let mut stage = Stage::new();
    stage.upload((4, 4), &ORANGE.repeat(16));
    let size = ScaleResolution::Size {
        width: 8,
        height: 2,
    };
    for sampling in [
        ScaleSampling::Point,
        ScaleSampling::Bilinear,
        ScaleSampling::Bicubic,
        ScaleSampling::Lanczos,
        ScaleSampling::Area,
    ] {
        stage.run(&[scale(sampling, size, true)], 0);
        assert_eq!(stage.size(), (8, 2), "{sampling:?}");
        assert!(near(stage.at(8, 8), ORANGE, 2), "{sampling:?}");
    }
    stage.run(
        &[scale(ScaleSampling::Bicubic, ScaleResolution::Base, false)],
        0,
    );
    assert_eq!(stage.size(), SIZE);
    let wide = ScaleResolution::Aspect {
        width: 16,
        height: 9,
    };
    stage.run(&[scale(ScaleSampling::Lanczos, wide, true)], 0);
    assert_eq!(stage.size(), (7, 4));
    let tall = ScaleResolution::Aspect {
        width: 1,
        height: 2,
    };
    stage.run(&[scale(ScaleSampling::Bicubic, tall, false)], 0);
    assert_eq!(stage.size(), (4, 8));
    let square = ScaleResolution::Aspect {
        width: 1,
        height: 1,
    };
    stage.run(&[scale(ScaleSampling::Bicubic, square, false)], 0);
    assert_eq!(stage.size(), (4, 4));
    let tiny = ScaleResolution::Size {
        width: 1,
        height: 1,
    };
    stage.run(&[scale(ScaleSampling::Area, tiny, false)], 0);
    assert_eq!(stage.size(), (1, 1));
    assert!(near(stage.at(8, 8), ORANGE, 2));
}

#[test]
fn sharpen_boosts_edges_and_keeps_flat_areas() {
    assert!(near(
        shown([200, 0, 0, 255], &[FilterKind::Sharpen { amount: 1.0 }]),
        [200, 0, 0, 255],
        1
    ));
    let mut stage = Stage::new();
    let grey = [100, 100, 100, 255];
    let rows = [grey, [180, 180, 180, 255], grey].concat();
    stage.upload((3, 1), &rows);
    stage.run(&[FilterKind::Sharpen { amount: 0.5 }], 0);
    assert!(stage.at(8, 8)[0] > 180);
}

fn mask(path: &str, mode: MaskMode, color: u32, opacity: f32, stretch: bool) -> FilterKind {
    FilterKind::ImageMask {
        path: path.into(),
        mode,
        color,
        opacity,
        stretch,
    }
}

#[test]
fn image_masks_cut_blend_and_tint() {
    let plain = |path, mode| mask(path, mode, 0xffff_ffff, 1.0, true);
    assert_eq!(
        shown(WHITE, &[plain("clear", MaskMode::AlphaFromAlpha)]),
        CLEARED
    );
    assert!(near(
        shown(WHITE, &[plain("red", MaskMode::AlphaFromColor)]),
        opaque([encoded(1.0 / 3.0); 3]),
        1
    ));
    let [r, g, _, _] = shown(WHITE, &[plain("red", MaskMode::Multiply)]);
    assert!(r > 250 && g < 5);
    assert_eq!(shown(CLEARED, &[plain("red", MaskMode::Add)])[0], 255);
    let [r, g, _, _] = shown(WHITE, &[plain("red", MaskMode::Subtract)]);
    assert!(r < 5 && g > 250);
    assert!(shown(WHITE, &[plain("missing", MaskMode::Multiply)])[1] > 250);
    let tinted = shown(
        WHITE,
        &[mask(
            "red",
            MaskMode::AlphaFromAlpha,
            0x00ff_00ff,
            0.5,
            true,
        )],
    );
    assert!(near(tinted, [0, encoded(0.5), 0, 255], 1));
    let mut stage = Stage::new();
    stage.upload((4, 4), &WHITE.repeat(16));
    stage.run(
        &[mask(
            "half",
            MaskMode::AlphaFromAlpha,
            0xffff_ffff,
            1.0,
            false,
        )],
        0,
    );
    assert_eq!(stage.at(8, 0), WHITE);
    assert_eq!(stage.at(8, 15), CLEARED);
}

fn scroll(horizontal: f32, looping: bool, limit: Option<u32>) -> FilterKind {
    FilterKind::Scroll {
        horizontal,
        vertical: 0.0,
        looping,
        limit_width: limit.is_some(),
        width: limit.unwrap_or(100),
        limit_height: false,
        height: 100,
    }
}

#[test]
fn scroll_accumulates_its_offset_so_speed_changes_do_not_jump() {
    let mut stage = Stage::new();
    stage.upload((2, 1), &[RED, BLUE].concat());
    stage.run(&[scroll(1.0, true, None)], 0);
    assert_eq!(stage.at(0, 8), RED);
    stage.run(&[scroll(1.0, true, None)], 1000);
    assert_eq!(stage.at(0, 8), BLUE);
    stage.run(&[scroll(2.0, true, None)], 1000);
    assert_eq!(stage.at(0, 8), BLUE);
    stage.run(&[scroll(-1.0, true, None)], 2000);
    assert_eq!(stage.at(0, 8), RED);
    stage.run(&[scroll(0.0, true, None)], 2500);
    assert_eq!(stage.at(0, 8), RED);
    stage.run(&[scroll(4.0, false, None)], 3000);
    stage.run(&[scroll(4.0, false, None)], 4000);
    assert_eq!(stage.at(0, 8), CLEARED);
    stage.run(&[scroll(1.0, true, Some(1))], 5000);
    assert_eq!(stage.size(), (1, 1));
}

#[test]
fn render_delay_holds_the_picture_at_its_place_in_the_chain() {
    let mut stage = Stage::new();
    let delay = FilterKind::RenderDelay { ms: 100 };
    let grey = Correction {
        saturation: -1.0,
        ..Correction::default()
    }
    .kind();
    stage.upload((4, 4), &RED.repeat(16));
    stage.run(std::slice::from_ref(&delay), 0);
    assert_eq!(stage.at(8, 8), RED);
    stage.upload((4, 4), &BLUE.repeat(16));
    stage.run(&[delay.clone(), grey], 50);
    assert!(near(stage.at(8, 8), opaque([encoded(0.299); 3]), 1));
    stage.run(std::slice::from_ref(&delay), 150);
    assert_eq!(stage.at(8, 8), BLUE);
    stage.upload((8, 8), &RED.repeat(64));
    stage.run(std::slice::from_ref(&delay), 200);
    assert_eq!(stage.at(8, 8), RED);
    stage.run(&[FilterKind::RenderDelay { ms: 0 }], 210);
    stage.upload((8, 8), &GREEN.repeat(64));
    stage.run(&[FilterKind::RenderDelay { ms: 0 }], 220);
    assert_eq!(stage.at(8, 8), GREEN);
    stage.run(&[], 250);
    assert_eq!(stage.at(8, 8), GREEN);
}

#[test]
fn chains_skip_unknown_sources_and_report_filtered_sizes() {
    let mut stage = Stage::new();
    stage.upload((4, 4), &RED.repeat(16));
    let pad = crop(true, [-2, 0, 0, 0], (0, 0));
    stage
        .compositor
        .apply_filters(SourceId::new(), &[&pad], Duration::ZERO);
    stage.run(std::slice::from_ref(&pad), 0);
    assert_eq!(stage.size(), (6, 4));
    stage.compositor.retain_sources(&[]);
    assert_eq!(stage.compositor.source_sizes().len(), 0);
    assert!(!stage.compositor.has_lut("x") && !stage.compositor.has_mask("x"));
}

#[test]
fn chains_reuse_their_output_until_the_picture_or_filters_change() {
    let mut stage = Stage::new();
    let neutral = [Correction::default().kind()];
    let hidden = [Correction {
        opacity: 0.0,
        ..Correction::default()
    }
    .kind()];
    stage.upload((4, 4), &RED.repeat(16));
    stage.run(&neutral, 0);
    assert!(near(stage.at(8, 8), RED, 2));
    let drawn = stage.compositor.revision();
    stage.run(&neutral, 16);
    assert!(near(stage.at(8, 8), RED, 2));
    assert_eq!(stage.compositor.revision(), drawn);
    stage.run(&hidden, 33);
    assert_eq!(stage.at(8, 8), CLEARED);
    stage.upload((4, 4), &GREEN.repeat(16));
    stage.run(&neutral, 50);
    assert!(near(stage.at(8, 8), GREEN, 2));
}

#[test]
fn time_based_chains_run_every_tick() {
    let mut stage = Stage::new();
    stage.upload((4, 4), &RED.repeat(16));
    let moving = [scroll(100.0, true, None)];
    stage.run(&moving, 0);
    stage.at(8, 8);
    let drawn = stage.compositor.revision();
    stage.run(&moving, 100);
    stage.at(8, 8);
    assert_ne!(stage.compositor.revision(), drawn);
}

#[test]
fn replacing_a_table_reruns_the_chains_reading_it() {
    let mut stage = Stage::new();
    stage.upload((4, 4), &WHITE.repeat(16));
    let graded = [FilterKind::Lut {
        path: "swap".into(),
        amount: 1.0,
        passthrough_alpha: false,
    }];
    stage.compositor.set_lut("swap", &identity_cube());
    stage.run(&graded, 0);
    assert!(near(stage.at(8, 8), WHITE, 2));
    stage.compositor.set_lut("swap", &inverting_curve());
    stage.run(&graded, 16);
    assert!(near(stage.at(8, 8), opaque([0, 0, 0]), 2));
}
