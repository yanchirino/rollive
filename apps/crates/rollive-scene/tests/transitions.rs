use rollive_scene::{
    FadeToColorSettings, LumaImage, LumaWipeSettings, MatteLayout, MoveSettings, SlideSettings,
    StingerSettings, SwipeSettings, TrackMatte, TransitionKind, TransitionPoint,
};

#[test]
fn every_kind_roundtrips_with_its_defaults() {
    let kinds = [
        TransitionKind::Cut,
        TransitionKind::Fade,
        TransitionKind::Swipe(SwipeSettings::default()),
        TransitionKind::Slide(SlideSettings::default()),
        TransitionKind::Stinger(StingerSettings::default()),
        TransitionKind::FadeToColor(FadeToColorSettings::default()),
        TransitionKind::LumaWipe(LumaWipeSettings::default()),
        TransitionKind::Move(MoveSettings::default()),
    ];
    for kind in kinds {
        let json = serde_json::to_value(&kind).unwrap();
        assert_eq!(
            serde_json::from_value::<TransitionKind>(json).unwrap(),
            kind
        );
    }
    let sparse: TransitionKind =
        serde_json::from_value(serde_json::json!({"type": "lumaWipe"})).unwrap();
    let TransitionKind::LumaWipe(luma) = sparse else {
        unreachable!();
    };
    assert_eq!(luma.image, LumaImage::LinearH);
    assert!((luma.softness - 0.03).abs() < f32::EPSILON);
    let color = FadeToColorSettings::default();
    assert_eq!((color.rgba, color.switch_point), (0x0000_00ff, 50));
    assert!((color.switch_fraction() - 0.5).abs() < f32::EPSILON);
    assert!(StingerSettings::default().hw_decode);
    assert!(TransitionKind::Fade.manual() && !TransitionKind::Cut.manual());
    assert!(TransitionKind::Stinger(StingerSettings::default()).fixed());
    assert!(!TransitionKind::Cut.is_built_in() && TransitionKind::Fade.is_built_in());
    assert!(TransitionKind::Move(MoveSettings::default()).is_built_in());
    assert!(!TransitionKind::Swipe(SwipeSettings::default()).is_built_in());
    let sparse: TransitionKind =
        serde_json::from_value(serde_json::json!({"type": "move"})).unwrap();
    assert_eq!(sparse, TransitionKind::Move(MoveSettings::default()));
    assert!(sparse.manual() && !sparse.fixed() && sparse.is_built_in());
}

#[test]
fn transition_points_become_a_bounded_fraction() {
    let second = 1_000_000_000;
    assert!((TransitionPoint::Ms(500).fraction(second, 30) - 0.5).abs() < 1e-6);
    assert!((TransitionPoint::Frame(30).fraction(second, 60) - 0.5).abs() < 1e-6);
    assert!((TransitionPoint::Ms(5000).fraction(second, 30) - 0.999).abs() < 1e-6);
    assert!((TransitionPoint::Ms(0).fraction(second, 30) - 0.001).abs() < 1e-6);
    assert!((TransitionPoint::Frame(0).fraction(0, 0) - 0.001).abs() < 1e-6);
}

#[test]
fn only_a_separate_file_matte_is_opened_on_its_own() {
    let mut stinger = StingerSettings {
        hw_decode: false,
        matte: Some(TrackMatte {
            layout: MatteLayout::SeparateFile,
            path: "matte.mov".into(),
            invert: false,
        }),
        ..StingerSettings::default()
    };
    assert_eq!(stinger.separate_matte(), Some("matte.mov"));
    assert!(!stinger.media("clip.mov").hw_decode);
    stinger.matte = stinger.matte.map(|m| TrackMatte {
        layout: MatteLayout::Horizontal,
        ..m
    });
    assert_eq!(stinger.separate_matte(), None);
    stinger.matte = None;
    assert_eq!(stinger.separate_matte(), None);
}
