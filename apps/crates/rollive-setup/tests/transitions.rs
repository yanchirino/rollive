use rollive_scene::{
    LumaWipeSettings, MoveSettings, SceneTransition, SwipeSettings, TransitionId, TransitionKind,
};
use rollive_setup::{
    MonitorId, Projector, ProjectorKind, ProjectorPlacement, Setup, SetupError, SetupKind,
    Transition, Transitions, WindowGeometry,
};

#[test]
fn new_setups_have_move_and_fade_and_keep_instant_cut_quick() {
    let t = Transitions::default();
    assert_eq!(t.list.len(), 2);
    assert_eq!(
        t.list[0].kind,
        TransitionKind::Move(MoveSettings::default())
    );
    assert_eq!(t.list[1].kind, TransitionKind::Fade);
    assert_eq!(t.current().kind, TransitionKind::Fade);
    assert_eq!(t.duration_ms, 300);
    let quick: Vec<_> = t
        .quick
        .iter()
        .map(|q| {
            (
                if q.transition == TransitionId::INSTANT_CUT {
                    TransitionKind::Cut
                } else {
                    t.get(q.transition).unwrap().kind.clone()
                },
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
    let move_id = t
        .built_in(&TransitionKind::Move(MoveSettings::default()))
        .unwrap()
        .id;
    let fade = t.built_in(&TransitionKind::Fade).unwrap().id;
    let cut = t.add("", TransitionKind::Cut).unwrap();
    assert!(t.remove(move_id).is_err());
    assert!(t.remove(fade).is_err());
    let quick_cut = t.add_quick(cut, 300).unwrap();
    t.configure(
        move_id,
        TransitionKind::Move(rollive_scene::MoveSettings {
            switch_point: 60,
            ..Default::default()
        }),
    )
    .unwrap();
    assert!(
        t.configure(move_id, TransitionKind::Swipe(SwipeSettings::default()))
            .is_err()
    );
    let swipe = t
        .add("Barrido", TransitionKind::Swipe(SwipeSettings::default()))
        .unwrap();
    t.rename(swipe, "Lado").unwrap();
    assert_eq!(t.get(swipe).unwrap().name, "Lado");
    let luma = TransitionKind::LumaWipe(LumaWipeSettings::default());
    t.configure(swipe, luma.clone()).unwrap();
    assert_eq!(t.get(swipe).unwrap().kind, luma);
    t.configure(cut, luma.clone()).unwrap();
    assert_eq!(t.get(cut).unwrap().kind, luma);
    t.configure(cut, TransitionKind::Cut).unwrap();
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
    t.set_current(cut).unwrap();
    t.remove(cut).unwrap();
    assert_eq!(t.current().kind, TransitionKind::Fade);
    assert!(!t.list.iter().any(|transition| transition.id == cut));
    assert_eq!(
        t.quick(quick_cut.id).unwrap().transition,
        TransitionId::INSTANT_CUT
    );
    t.remove(swipe).unwrap();
    assert!(t.remove(swipe).is_err());
    assert_eq!(t.current().kind, TransitionKind::Fade);
    assert_eq!(t.quick(quick.id).unwrap().transition, fade);
    t.remove_quick(quick.id).unwrap();
    let first = t.quick[0].id;
    t.remove_quick(first).unwrap();
    assert_eq!(t.quick.len(), 3);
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
    assert!(
        t.built_in(&TransitionKind::Move(MoveSettings::default()))
            .is_some()
    );
    assert!(t.built_in(&TransitionKind::Fade).is_some());
    assert_eq!(t.current().kind, TransitionKind::Fade);
    assert_eq!(t.duration_ms, 50);
    assert_eq!(t.quick.len(), 3);
    assert_eq!(t.quick[0].transition, TransitionId::INSTANT_CUT);
}

#[test]
fn normalization_keeps_existing_move_transitions_and_only_protects_the_default() {
    let mut transitions = Transitions::default();
    let default_move = transitions
        .built_in(&TransitionKind::Move(MoveSettings::default()))
        .unwrap()
        .id;
    let extra = Transition::new(
        "Movimiento guardado",
        TransitionKind::Move(MoveSettings::default()),
    );
    let extra_id = extra.id;
    transitions.list.push(extra);

    let mut normalized = transitions.normalized();
    assert_eq!(normalized.list.len(), 3);
    assert!(normalized.is_default(default_move));
    assert!(!normalized.is_default(extra_id));
    assert!(normalized.remove(default_move).is_err());
    assert_eq!(
        normalized.get(extra_id).unwrap().name,
        "Movimiento guardado"
    );
    normalized.remove(extra_id).unwrap();
}

#[test]
fn removing_a_transition_keeps_quick_actions_and_scene_overrides_on_fade() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let removed = setup
        .transitions
        .add("Lado", TransitionKind::Swipe(SwipeSettings::default()))
        .unwrap();
    setup.transitions.set_current(removed).unwrap();
    let quick = setup.transitions.add_quick(removed, 500).unwrap();
    let scene = setup.scenes.program;
    setup.scenes.scenes[0].transition = Some(SceneTransition::new(removed));

    setup.remove_transition(removed).unwrap();
    let fade = setup
        .transitions
        .built_in(&TransitionKind::Fade)
        .unwrap()
        .id;
    assert_eq!(setup.transitions.current, fade);
    assert_eq!(setup.transitions.quick(quick.id).unwrap().transition, fade);
    assert_eq!(
        setup.scenes.scene(scene).unwrap().transition.unwrap().id,
        fade
    );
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
