use rollive_scene::{Affine, Transform, item_matrix};
use serde::Deserialize;

const CASES: &str = include_str!("fixtures/item_matrix_cases.json");
const TOLERANCE: f32 = 0.01;
const UNIT: [(f32, f32); 4] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];

#[derive(Deserialize)]
struct Expected {
    corners: Vec<(f32, f32)>,
    frame: Vec<(f32, f32)>,
    content: (f32, f32),
    uv: [f32; 4],
}

#[derive(Deserialize)]
struct Case {
    name: String,
    transform: Transform,
    source: (u32, u32),
    expected: Expected,
}

fn close(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < TOLERANCE && (a.1 - b.1).abs() < TOLERANCE
}

#[test]
fn every_shared_case_lays_out_as_expected() {
    let cases: Vec<Case> = serde_json::from_str(CASES).unwrap();
    assert!(!cases.is_empty());
    for case in cases {
        let m = item_matrix(&case.transform, case.source);
        let (w, h) = m.content;
        let content = [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)];
        for (point, want) in content.iter().zip(&case.expected.corners) {
            let got = m.draw.apply(*point);
            assert!(
                close(got, *want),
                "{}: corner {got:?} != {want:?}",
                case.name
            );
        }
        for (point, want) in UNIT.iter().zip(&case.expected.frame) {
            let got = m.frame.apply(*point);
            assert!(
                close(got, *want),
                "{}: frame {got:?} != {want:?}",
                case.name
            );
        }
        assert!(close(m.content, case.expected.content), "{}", case.name);
        for (got, want) in m.uv.iter().zip(case.expected.uv) {
            assert!((got - want).abs() < 1e-5, "{}: uv", case.name);
        }
    }
}

#[test]
fn a_centred_item_turns_around_its_position() {
    let t = Transform {
        x: 960.0,
        y: 540.0,
        rotation: 30.0,
        pos_align: rollive_scene::Alignment::CENTER,
        ..Transform::native()
    };
    let m = item_matrix(&t, (200, 100));
    assert!(close(m.draw.apply((100.0, 50.0)), (960.0, 540.0)));
}

#[test]
fn an_excessive_crop_never_flips() {
    let t = Transform {
        crop: rollive_scene::Crop {
            left: 1500.0,
            right: 600.0,
            ..rollive_scene::Crop::default()
        },
        ..Transform::native()
    };
    let m = item_matrix(&t, (1920, 1080));
    assert_eq!(m.content.0, 2.0);
    assert!(m.uv[2] > m.uv[0]);
}

#[test]
fn affine_maps_compose() {
    let map = Affine::scale(2.0, 3.0)
        .then(Affine::rotate(90.0))
        .then(Affine::translate(10.0, 0.0));
    let point = map.apply((1.0, 1.0));
    assert!(close(point, (7.0, 2.0)));
    let (sx, sy) = map.axis_lengths();
    assert!(close((sx, sy), (2.0, 3.0)));
}
