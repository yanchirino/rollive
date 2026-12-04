mod support;

use rollive_render::{Canvas, Compositor, Draw, Gpu, Rect, TransitionEffect};
use rollive_scene::{LumaImage, SceneId, SourceId};
use support::pixel;

const SIZE: (u32, u32) = (64, 32);
const RED: u32 = 0xff00_00ff;
const BLUE: u32 = 0x0000_ffff;
const RED_PX: [u8; 4] = [255, 0, 0, 255];
const BLUE_PX: [u8; 4] = [0, 0, 255, 255];

/// A compositor whose leaving canvas is red and incoming canvas blue.
fn stage() -> Compositor {
    let mut c = Compositor::new(Gpu::headless().expect("gpu available"), SIZE);
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: 64.0,
        height: 32.0,
    };
    for (canvas, rgba) in [(Canvas::Outgoing, RED), (Canvas::Incoming, BLUE)] {
        let source = SourceId::new();
        c.set_color(source, rgba, SIZE);
        c.render(canvas, &[Draw::stretched(source, whole)]);
    }
    c
}

fn run(c: &mut Compositor, effect: &TransitionEffect) {
    c.transition(Canvas::Program, Canvas::Outgoing, Canvas::Incoming, effect);
}

fn at(c: &mut Compositor, x: u32) -> [u8; 4] {
    pixel(c, Canvas::Program, x, 16)
}

/// Within the blur of sampling a tiny matte between its texels.
fn near(a: [u8; 4], b: [u8; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 16)
}

#[test]
fn fade_mixes_the_stored_values() {
    let mut c = stage();
    run(&mut c, &TransitionEffect::Fade { t: 0.0 });
    assert_eq!(at(&mut c, 10), RED_PX);
    run(&mut c, &TransitionEffect::Fade { t: 1.0 });
    assert_eq!(at(&mut c, 10), BLUE_PX);
    run(&mut c, &TransitionEffect::Fade { t: 0.5 });
    let [r, g, b, _] = at(&mut c, 10);
    assert!(r.abs_diff(128) <= 1 && g == 0 && b.abs_diff(128) <= 1);
}

#[test]
fn swipe_moves_one_picture_over_the_other() {
    let mut c = stage();
    let half_left = TransitionEffect::Swipe {
        offset: (0.5, 0.0),
        incoming_on_top: false,
    };
    run(&mut c, &half_left);
    assert_eq!(at(&mut c, 10), RED_PX);
    assert_eq!(at(&mut c, 50), BLUE_PX);
    let swipe_in = TransitionEffect::Swipe {
        offset: (-0.5, 0.0),
        incoming_on_top: true,
    };
    run(&mut c, &swipe_in);
    assert_eq!(at(&mut c, 10), RED_PX);
    assert_eq!(at(&mut c, 50), BLUE_PX);
}

#[test]
fn slide_pushes_the_leaving_picture_out() {
    let mut c = stage();
    let slide = TransitionEffect::Slide {
        outgoing: (0.25, 0.0),
        incoming: (0.75, 0.0),
    };
    run(&mut c, &slide);
    assert_eq!(at(&mut c, 4), RED_PX);
    assert_eq!(at(&mut c, 60), BLUE_PX);
}

#[test]
fn fade_to_color_covers_the_scene_on_its_side() {
    let mut c = stage();
    let black = |amount, incoming| TransitionEffect::FadeToColor {
        rgba: 0x0000_00ff,
        amount,
        incoming,
    };
    run(&mut c, &black(1.0, false));
    assert_eq!(at(&mut c, 10), [0, 0, 0, 255]);
    run(&mut c, &black(0.0, true));
    assert_eq!(at(&mut c, 10), BLUE_PX);
    run(&mut c, &black(0.0, false));
    assert_eq!(at(&mut c, 10), RED_PX);
    let green = TransitionEffect::FadeToColor {
        rgba: 0x00ff_0000,
        amount: 1.0,
        incoming: false,
    };
    run(&mut c, &green);
    assert_eq!(at(&mut c, 10), [0, 255, 0, 255]);
}

#[test]
fn luma_wipe_reveals_through_the_picture() {
    let mut c = stage();
    let wipe = |progress, invert| TransitionEffect::LumaWipe {
        image: LumaImage::LinearH,
        progress,
        softness: 0.0,
        invert,
    };
    run(&mut c, &wipe(0.5, false));
    assert_eq!(at(&mut c, 4), BLUE_PX);
    assert_eq!(at(&mut c, 60), RED_PX);
    run(&mut c, &wipe(0.5, true));
    assert_eq!(at(&mut c, 4), RED_PX);
    assert_eq!(at(&mut c, 60), BLUE_PX);
    run(&mut c, &wipe(1.0, false));
    assert_eq!(at(&mut c, 60), BLUE_PX);
    let soft = TransitionEffect::LumaWipe {
        image: LumaImage::Clock,
        progress: 0.0,
        softness: 0.5,
        invert: false,
    };
    run(&mut c, &soft);
    assert_eq!(at(&mut c, 32), RED_PX);
}

#[test]
fn a_matte_picks_each_scene_by_its_brightness() {
    let mut c = stage();
    let matte = SourceId::new();
    let (black, white) = ([0, 0, 0, 255], [255; 4]);
    let rgba: Vec<u8> = [black, white, black, black].concat();
    c.set_pixels(matte, (4, 1), &rgba);
    let whole = TransitionEffect::Matte {
        matte,
        region: [0.0, 0.0, 1.0, 1.0],
        invert: false,
    };
    run(&mut c, &whole);
    assert_eq!(at(&mut c, 4), RED_PX);
    assert!(near(at(&mut c, 24), BLUE_PX));
    let inverted = TransitionEffect::Matte {
        matte,
        region: [0.0, 0.0, 1.0, 1.0],
        invert: true,
    };
    run(&mut c, &inverted);
    assert_eq!(at(&mut c, 4), BLUE_PX);
    let right_half = TransitionEffect::Matte {
        matte,
        region: [0.5, 0.0, 0.5, 1.0],
        invert: false,
    };
    run(&mut c, &right_half);
    assert!(near(at(&mut c, 24), RED_PX));
    let missing = TransitionEffect::Matte {
        matte: SourceId::new(),
        region: [0.0, 0.0, 1.0, 1.0],
        invert: false,
    };
    run(&mut c, &missing);
    assert_eq!(at(&mut c, 4), RED_PX);
}

#[test]
fn scene_canvases_come_and_go_at_their_own_size() {
    let mut c = stage();
    let scene = Canvas::Scene(SceneId::new());
    assert!(c.canvas_texture(scene).is_none());
    c.size_canvas(scene, (16, 8));
    c.size_canvas(scene, (16, 8));
    c.size_canvas(Canvas::Program, (1, 1));
    let texture = c.canvas_texture(scene).unwrap();
    assert_eq!((texture.width(), texture.height()), (16, 8));
    assert_eq!(c.canvas_texture(Canvas::Program).unwrap().width(), 64);
    let source = SourceId::new();
    c.set_color(source, BLUE, SIZE);
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: 64.0,
        height: 32.0,
    };
    c.render(scene, &[Draw::stretched(source, whole)]);
    assert_eq!(pixel(&mut c, scene, 15, 7), BLUE_PX);
    c.retain_canvases(&[]);
    assert!(c.canvas_texture(scene).is_none());
    run(&mut c, &TransitionEffect::Fade { t: 1.0 });
    let other = Canvas::Source(SourceId::new());
    c.transition(
        Canvas::Program,
        other,
        Canvas::Incoming,
        &TransitionEffect::Fade { t: 0.0 },
    );
    assert_eq!(at(&mut c, 1), BLUE_PX);
    assert!(Canvas::Incoming.fixed() && !other.fixed());
}
