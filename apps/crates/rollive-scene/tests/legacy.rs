use rollive_scene::{
    Alignment, Crop, LegacyLayout, SceneCollection, SourceKind, SourceSize, Transform,
};

fn pending(crop_in_box: bool, rotated_around_center: bool, t: Transform) -> Transform {
    Transform {
        pending: Some(LegacyLayout {
            crop_in_box,
            rotated_around_center,
        }),
        ..t
    }
}

#[test]
fn pending_items_convert_once_their_source_has_a_size() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    let cam = c.add_source(s, "cam", SourceKind::color()).unwrap();
    let other = c.add_source(s, "other", SourceKind::color()).unwrap();
    let [first, second] = [0, 1].map(|i| c.scene(s).unwrap().items[i].id);
    let boxed = Transform {
        crop: Crop {
            left: 40.0,
            top: 20.0,
            right: 0.0,
            bottom: 20.0,
        },
        ..Transform::fill(400.0, 200.0)
    };
    c.set_transform(s, first, pending(true, false, boxed))
        .unwrap();
    let turned = Transform {
        x: 10.0,
        y: 20.0,
        rotation: 30.0,
        scale_x: 2.0,
        scale_y: 2.0,
        ..Transform::native()
    };
    c.set_transform(s, second, pending(true, true, turned))
        .unwrap();
    assert!(!c.resolve_legacy(&[]));
    let sizes = [
        SourceSize {
            source: cam,
            width: 800,
            height: 400,
        },
        SourceSize {
            source: other,
            width: 100,
            height: 50,
        },
    ];
    assert!(c.resolve_legacy(&sizes));
    let t = c.item(s, first).unwrap().transform;
    assert_eq!(t.pending, None);
    assert_eq!(
        t.crop,
        Crop {
            left: 80.0,
            top: 40.0,
            right: 0.0,
            bottom: 40.0,
        }
    );
    let t = c.item(s, second).unwrap().transform;
    assert_eq!(t.crop, Crop::default());
    assert_eq!(t.pos_align, Alignment::CENTER);
    assert_eq!((t.x, t.y), (110.0, 70.0));
    assert!(!c.resolve_legacy(&sizes));
}
