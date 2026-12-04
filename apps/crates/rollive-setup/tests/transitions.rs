use rollive_scene::{
    LumaWipeSettings, SceneTransition, SwipeSettings, TransitionId, TransitionKind,
};
use rollive_setup::{
    MonitorId, Projector, ProjectorKind, ProjectorPlacement, Setup, SetupError, SetupKind,
    Transitions, WindowGeometry,
};

#[test]
fn new_setups_have_cut_fade_and_the_default_quick_transitions() {
    let t = Transitions::default();
    assert_eq!(t.list.len(), 2);
    assert_eq!(t.current().kind, TransitionKind::Fade);
    assert_eq!(t.duration_ms, 300);
    let quick: Vec<_> = t
        .quick
        .iter()
        .map(|q| {
            (
                t.get(q.transition).unwrap().kind.clone(),
                q.duration_ms,
                q.to_black,
            )
        })
        .collect();
    assert_eq!(
        quick,
        [
            (TransitionKind::Cut, 300, false),
            (TransitionKind::Fade, 300, false),
            (TransitionKind::Fade, 300, true),
        ]
    );
}

#[test]
fn transitions_are_added_renamed_configured_and_removed() {
    let mut t = Transitions::default();
    let cut = t.built_in(&TransitionKind::Cut).unwrap().id;
    assert!(matches!(
        t.add("", TransitionKind::Cut),
        Err(SetupError::BuiltInTransition)
    ));
    let swipe = t
        .add("Barrido", TransitionKind::Swipe(SwipeSettings::default()))
        .unwrap();
    t.rename(swipe, "Lado").unwrap();
    assert_eq!(t.get(swipe).unwrap().name, "Lado");
    let luma = TransitionKind::LumaWipe(LumaWipeSettings::default());
    t.configure(swipe, luma.clone()).unwrap();
    assert_eq!(t.get(swipe).unwrap().kind, luma);
    assert!(t.configure(cut, luma.clone()).is_err());
    assert!(t.configure(swipe, TransitionKind::Fade).is_err());
    assert!(t.rename(TransitionId::new(), "x").is_err());
    t.set_current(swipe).unwrap();
    assert!(t.set_current(TransitionId::new()).is_err());
    let quick = t.add_quick(swipe, 1000).unwrap();
    assert!(t.add_quick(swipe, 10).is_err());
    assert!(t.add_quick(TransitionId::new(), 300).is_err());
    let mut longer = quick;
    longer.duration_ms = 2000;
    t.update_quick(longer).unwrap();
    assert_eq!(t.quick(quick.id).unwrap().duration_ms, 2000);
    longer.duration_ms = 30_000;
    assert!(matches!(
        t.update_quick(longer),
        Err(SetupError::DurationOutOfRange(30_000))
    ));
    assert!(t.remove(cut).is_err());
    t.remove(swipe).unwrap();
    assert!(t.remove(swipe).is_err());
    assert_eq!(t.current().kind, TransitionKind::Fade);
    assert!(t.quick(quick.id).is_none());
    assert!(t.remove_quick(quick.id).is_err());
    let first = t.quick[0].id;
    t.remove_quick(first).unwrap();
    assert_eq!(t.quick.len(), 2);
}

#[test]
fn durations_stay_within_range() {
    let mut t = Transitions::default();
    t.set_duration(50).unwrap();
    t.set_duration(20_000).unwrap();
    assert!(matches!(
        t.set_duration(49),
        Err(SetupError::DurationOutOfRange(49))
    ));
    assert!(t.set_duration(20_001).is_err());
    assert_eq!(t.duration_ms, 20_000);
}

#[test]
fn hand_edited_lists_are_put_right() {
    let mut t = Transitions {
        list: Vec::new(),
        current: TransitionId::new(),
        duration_ms: 5,
        quick: Transitions::default().quick,
    };
    t = t.normalized();
    assert!(t.built_in(&TransitionKind::Cut).is_some());
    assert_eq!(t.current().kind, TransitionKind::Fade);
    assert_eq!(t.duration_ms, 50);
    assert_eq!(t.quick.len(), 0);
}

#[test]
fn scene_overrides_and_projectors_of_removed_things_are_dropped() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let scene = setup.scenes.program;
    let other = setup.scenes.add_scene("Dos");
    let gone = setup
        .transitions
        .add("", TransitionKind::Swipe(SwipeSettings::default()))
        .unwrap();
    setup.scenes.scenes[0].transition = Some(SceneTransition::new(gone));
    let monitor = MonitorId {
        name: "Externo".into(),
        x: 1920,
        y: 0,
    };
    setup.projectors = vec![
        Projector {
            kind: ProjectorKind::Scene { scene: other },
            placement: ProjectorPlacement::Monitor(monitor),
        },
        Projector {
            kind: ProjectorKind::Multiview,
            placement: ProjectorPlacement::Window(WindowGeometry {
                x: 0,
                y: 0,
                width: 640,
                height: 360,
            }),
        },
        Projector {
            kind: ProjectorKind::Source {
                source: rollive_scene::SourceId::new(),
            },
            placement: ProjectorPlacement::Window(WindowGeometry {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            }),
        },
    ];
    let json = serde_json::to_value(&setup.projectors).unwrap();
    assert_eq!(
        serde_json::from_value::<Vec<Projector>>(json).unwrap(),
        setup.projectors
    );
    setup.prune();
    assert_eq!(setup.projectors.len(), 2);
    assert_eq!(setup.scenes.scenes[0].transition.unwrap().duration_ms, 300);
    setup.transitions.remove(gone).unwrap();
    setup.scenes.remove_scene(other).unwrap();
    setup.prune();
    assert_eq!(setup.scenes.scene(scene).unwrap().transition, None);
    assert_eq!(setup.projectors.len(), 1);
}
