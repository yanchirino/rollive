use rollive_render::{Rect, clipped};
use rollive_scene::Bounds;

const TEXTURE: (u32, u32) = (1920, 1080);

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn a_view_larger_than_its_clip_crops_whole_texture_pixels() {
    let shown = clipped(
        rect(-100.0, -50.0, 3840.0, 2160.0),
        rect(0.0, 0.0, 1000.0, 500.0),
        TEXTURE,
    )
    .unwrap();
    assert_eq!(shown.bounds, Bounds::Stretch);
    assert_eq!(shown.crop.left, 50.0);
    assert_eq!(shown.crop.top, 25.0);
    assert_eq!(shown.crop.right, 1370.0);
    assert_eq!(shown.crop.bottom, 805.0);
    assert_eq!((shown.x, shown.y), (0.0, 0.0));
    assert_eq!((shown.width, shown.height), (1000.0, 500.0));
}

#[test]
fn partial_pixels_stay_drawn_so_the_picture_never_shifts() {
    let shown = clipped(
        rect(-3.0, 0.0, 3840.0, 2160.0),
        rect(0.0, 0.0, 3840.0, 2160.0),
        TEXTURE,
    )
    .unwrap();
    assert_eq!(shown.crop.left, 1.0);
    assert_eq!(shown.x, -1.0);
}

#[test]
fn nothing_is_drawn_outside_the_clip() {
    let outside = clipped(
        rect(0.0, 0.0, 100.0, 100.0),
        rect(200.0, 0.0, 10.0, 10.0),
        TEXTURE,
    );
    assert!(outside.is_none());
}
