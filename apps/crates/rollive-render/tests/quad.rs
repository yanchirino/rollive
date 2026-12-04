use rollive_render::{Draw, Kernel, QuadSource, Rect, quad};
use rollive_scene::{Affine, Alignment, ScaleFilter, SourceId, Transform};

const TARGET: (f32, f32) = (100.0, 50.0);

fn source(size: (u32, u32)) -> QuadSource {
    QuadSource {
        size,
        texture: size,
        premultiplied: false,
    }
}

fn close(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4
}

#[test]
fn a_stretched_draw_covers_the_whole_target() {
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 50.0,
    };
    let v = quad(
        &Draw::stretched(SourceId::default(), whole),
        source((7, 3)),
        TARGET,
    );
    assert!(close(v[0].position, [-1.0, 1.0]));
    assert!(close(v[5].position, [1.0, -1.0]));
    assert!(close(v[0].uv, [0.0, 0.0]));
    assert!(close(v[5].uv, [1.0, 1.0]));
    assert_eq!(v[0].texels, [7.0, 3.0, 1.0 / 7.0, 1.0 / 3.0]);
    assert!(
        v.iter()
            .all(|x| (x.alpha - 1.0).abs() < 1e-6 && x.premultiplied.abs() < 1e-6)
    );
}

#[test]
fn image_and_frame_turn_around_the_anchor_together() {
    let draw = Draw::new(
        SourceId::default(),
        Transform {
            x: 50.0,
            y: 25.0,
            rotation: 90.0,
            pos_align: Alignment::CENTER,
            ..Transform::native()
        },
    );
    let v = quad(&draw, source((40, 20)), TARGET);
    let to_canvas = |p: [f32; 2]| [(p[0] + 1.0) * 50.0, (1.0 - p[1]) * 25.0];
    assert!(close(to_canvas(v[0].position), [60.0, 5.0]));
    assert!(close(to_canvas(v[5].position), [40.0, 45.0]));
}

#[test]
fn a_parent_matrix_moves_the_draw() {
    let draw = Draw {
        parent: Affine::translate(10.0, 0.0),
        ..Draw::new(SourceId::default(), Transform::native())
    };
    let v = quad(&draw, source((10, 10)), TARGET);
    assert!(close(v[0].position, [-0.8, 1.0]));
}

#[test]
fn kernels_follow_the_filter_and_the_scale() {
    let at = |filter, scale| Kernel::for_item(filter, scale);
    assert_eq!(at(ScaleFilter::Disable, (3.0, 3.0)), Kernel::Bilinear);
    assert_eq!(at(ScaleFilter::Point, (0.1, 0.1)), Kernel::Point);
    assert_eq!(at(ScaleFilter::Bilinear, (2.0, 2.0)), Kernel::Bilinear);
    assert_eq!(at(ScaleFilter::Bicubic, (1.0, 1.0)), Kernel::Bilinear);
    assert_eq!(at(ScaleFilter::Bicubic, (2.0, 2.0)), Kernel::Bicubic);
    assert_eq!(at(ScaleFilter::Lanczos, (0.75, 0.75)), Kernel::Lanczos);
    assert_eq!(at(ScaleFilter::Area, (1.5, 0.8)), Kernel::Area);
    assert_eq!(at(ScaleFilter::Lanczos, (1.0, 0.4)), Kernel::LowRes);
    let codes = [
        Kernel::Point,
        Kernel::Bilinear,
        Kernel::Bicubic,
        Kernel::Lanczos,
        Kernel::Area,
        Kernel::LowRes,
    ]
    .map(Kernel::code);
    assert_eq!(codes, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
    let draw = Draw {
        scale_filter: ScaleFilter::Bicubic,
        transform: Transform {
            scale_x: 2.0,
            scale_y: 2.0,
            ..Transform::native()
        },
        ..Draw::new(SourceId::default(), Transform::native())
    };
    assert_eq!(quad(&draw, source((4, 4)), TARGET)[0].kernel, 2.0);
}
