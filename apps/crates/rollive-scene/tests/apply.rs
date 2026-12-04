use rollive_scene::{
    BlendMethod, BlendMode, Deinterlace, DeinterlaceMode, FieldOrder, ItemTransform,
    ItemTransition, ScaleFilter, SceneCollection, SceneCommand, SceneError, SourceKind, SourceSize,
    Transform, TransitionKind,
};

fn run(c: &mut SceneCollection, command: SceneCommand) {
    c.apply(command).unwrap();
}

#[test]
fn applies_scene_and_source_commands() {
    let mut c = SceneCollection::new("A");
    let a = c.program;
    run(
        &mut c,
        SceneCommand::AddScene {
            name: "B".into(),
            items: Vec::new(),
        },
    );
    let b = c.scenes[1].id;
    run(
        &mut c,
        SceneCommand::RenameScene {
            scene: b,
            name: "Bee".into(),
        },
    );
    run(&mut c, SceneCommand::MoveScene { from: 1, to: 0 });
    run(&mut c, SceneCommand::SetProgram { scene: b });
    run(&mut c, SceneCommand::Take { scene: a });
    assert_eq!(c.program, a);
    run(&mut c, SceneCommand::SetPreview { scene: Some(a) });
    run(
        &mut c,
        SceneCommand::AddSource {
            scene: a,
            name: "C".into(),
            kind: SourceKind::color(),
        },
    );
    let source = c.sources[0].id;
    run(&mut c, SceneCommand::AddReference { scene: b, source });
    let item = c.scene(a).unwrap().items[0].id;
    run(
        &mut c,
        SceneCommand::Duplicate {
            scene: a,
            item,
            into: a,
        },
    );
    assert_eq!(c.sources.len(), 2);
    run(
        &mut c,
        SceneCommand::RenameSource {
            source,
            name: "Color".into(),
        },
    );
    run(
        &mut c,
        SceneCommand::UpdateSource {
            source,
            kind: SourceKind::color(),
        },
    );
    let deinterlace = Deinterlace {
        mode: DeinterlaceMode::Yadif2x,
        field_order: FieldOrder::Bottom,
    };
    run(
        &mut c,
        SceneCommand::SetDeinterlace {
            source,
            deinterlace,
        },
    );
    assert_eq!(c.source(source).unwrap().deinterlace, deinterlace);
    run(&mut c, SceneCommand::RemoveSource { source });
    assert_eq!(c.scene(b).unwrap().items.len(), 0);
    run(&mut c, SceneCommand::RemoveScene { scene: b });
    assert_eq!(c.scenes.len(), 1);
}

#[test]
#[allow(clippy::too_many_lines, reason = "walks every item command in turn")]
fn applies_item_commands_by_id() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    for name in ["one", "two"] {
        c.add_source(s, name, SourceKind::color()).unwrap();
    }
    let [one, two] = [0, 1].map(|i| c.scene(s).unwrap().items[i].id);
    run(
        &mut c,
        SceneCommand::MoveItem {
            scene: s,
            item: one,
            to: 1,
        },
    );
    assert_eq!(c.scene(s).unwrap().items[1].id, one);
    run(
        &mut c,
        SceneCommand::SetVisible {
            scene: s,
            item: one,
            visible: false,
        },
    );
    run(
        &mut c,
        SceneCommand::SetLocked {
            scene: s,
            item: one,
            locked: true,
        },
    );
    let transform = Transform::fill(10.0, 10.0);
    run(
        &mut c,
        SceneCommand::SetTransform {
            scene: s,
            item: one,
            transform,
        },
    );
    let moved = Transform {
        x: 5.0,
        ..transform
    };
    run(
        &mut c,
        SceneCommand::SetTransforms {
            scene: s,
            items: vec![
                ItemTransform {
                    item: one,
                    transform: moved,
                },
                ItemTransform {
                    item: two,
                    transform: moved,
                },
            ],
        },
    );
    run(
        &mut c,
        SceneCommand::SetScaleFilter {
            scene: s,
            item: one,
            filter: ScaleFilter::Lanczos,
        },
    );
    run(
        &mut c,
        SceneCommand::SetBlendMode {
            scene: s,
            item: one,
            mode: BlendMode::Multiply,
        },
    );
    run(
        &mut c,
        SceneCommand::SetBlendMethod {
            scene: s,
            item: one,
            method: BlendMethod::SrgbOff,
        },
    );
    let fade = Some(ItemTransition {
        kind: TransitionKind::Fade,
        duration_ms: 500,
    });
    run(
        &mut c,
        SceneCommand::SetShowTransition {
            scene: s,
            item: one,
            transition: fade.clone(),
        },
    );
    run(
        &mut c,
        SceneCommand::SetHideTransition {
            scene: s,
            item: one,
            transition: fade.clone(),
        },
    );
    let item = c.item(s, one).unwrap();
    assert!(!item.visible && item.locked);
    assert_eq!(item.transform, moved);
    assert_eq!(c.item(s, two).unwrap().transform, moved);
    assert_eq!(item.scale_filter, ScaleFilter::Lanczos);
    assert_eq!(
        (item.blend_mode, item.blend_method),
        (BlendMode::Multiply, BlendMethod::SrgbOff)
    );
    assert_eq!(
        (item.show_transition.clone(), item.hide_transition.clone()),
        (fade.clone(), fade)
    );
    run(
        &mut c,
        SceneCommand::RemoveItem {
            scene: s,
            item: two,
        },
    );
    assert_eq!(c.scene(s).unwrap().items.len(), 1);
}

#[test]
fn transforms_of_a_selection_apply_all_or_nothing() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    c.add_source(s, "one", SourceKind::color()).unwrap();
    let one = c.scene(s).unwrap().items[0].id;
    let missing = rollive_scene::SceneItemId::new();
    let moved = Transform {
        x: 9.0,
        ..Transform::native()
    };
    let command = SceneCommand::SetTransforms {
        scene: s,
        items: [one, missing]
            .map(|item| ItemTransform {
                item,
                transform: moved,
            })
            .to_vec(),
    };
    assert_eq!(c.apply(command), Err(SceneError::ItemNotFound));
    assert_eq!(c.item(s, one).unwrap().transform, Transform::native());
}

#[test]
fn groups_and_legacy_layouts_apply_through_commands() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    let cam = c.add_source(s, "cam", SourceKind::color()).unwrap();
    let item = c.scene(s).unwrap().items[0].id;
    let sizes = vec![SourceSize {
        source: cam,
        width: 100,
        height: 50,
    }];
    run(
        &mut c,
        SceneCommand::GroupItems {
            scene: s,
            items: vec![item],
            name: "G".into(),
            sizes: sizes.clone(),
        },
    );
    let group = c.scenes[1].id;
    run(
        &mut c,
        SceneCommand::ResizeGroup {
            scene: group,
            sizes: sizes.clone(),
        },
    );
    let group_item = c.scene(s).unwrap().items[0].id;
    run(
        &mut c,
        SceneCommand::Ungroup {
            scene: s,
            item: group_item,
        },
    );
    run(&mut c, SceneCommand::ResolveLegacy { sizes });
    assert_eq!(c.scenes.len(), 1);
    assert_eq!(c.scene(s).unwrap().items[0].source, cam);
}

#[test]
fn command_json_is_tagged() {
    let cmd = SceneCommand::MoveScene { from: 0, to: 1 };
    let json = serde_json::to_string(&cmd).unwrap();
    assert_eq!(json, r#"{"op":"moveScene","from":0,"to":1}"#);
}

#[test]
fn scenes_can_start_with_placed_items() {
    let mut c = SceneCollection::new("A");
    let cam = c.add_source(c.program, "cam", SourceKind::color()).unwrap();
    let pip = Transform {
        x: 1400.0,
        ..Transform::fill(480.0, 270.0)
    };
    let items = vec![rollive_scene::PlacedItem {
        source: cam,
        transform: pip,
    }];
    run(
        &mut c,
        SceneCommand::AddScene {
            name: "PiP".into(),
            items,
        },
    );
    let scene = c.scenes.last().unwrap();
    assert_eq!(scene.items[0].transform, pip);
    assert_ne!(scene.items[0].source, cam);
    let ghost = vec![rollive_scene::PlacedItem {
        source: rollive_scene::SourceId::new(),
        transform: pip,
    }];
    let bad = SceneCommand::AddScene {
        name: "X".into(),
        items: ghost,
    };
    assert!(c.apply(bad).is_err());
    assert_eq!(c.scenes.len(), 2);
}

#[test]
fn only_edits_enter_the_history() {
    let scene = rollive_scene::SceneId::new();
    assert!(!SceneCommand::SetProgram { scene }.records_history());
    assert!(!SceneCommand::SetPreview { scene: None }.records_history());
    assert!(!SceneCommand::Take { scene }.records_history());
    assert!(!SceneCommand::ResolveLegacy { sizes: Vec::new() }.records_history());
    assert!(SceneCommand::RemoveScene { scene }.records_history());
}
