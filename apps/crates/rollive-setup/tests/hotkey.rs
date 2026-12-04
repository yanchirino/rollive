use rollive_scene::SceneId;
use rollive_setup::{
    FrontendAction, Hotkey, HotkeyTarget, ItemHotkey, KeyCombo, QuickTransitionId, Setup,
    SetupKind, SourceHotkey, default_hotkeys,
};

#[test]
fn setups_saved_before_hotkeys_get_the_defaults() {
    let setup = Setup::new("A", SetupKind::Record, "Escena");
    let mut json = serde_json::to_value(&setup).unwrap();
    json.as_object_mut().unwrap().remove("hotkeys");
    let loaded: Setup = serde_json::from_value(json).unwrap();
    assert_eq!(loaded.hotkeys, default_hotkeys());
}

#[test]
fn default_pairs_share_one_combination() {
    let hotkeys = default_hotkeys();
    let keys = |action| {
        hotkeys
            .iter()
            .find(|h| h.target == HotkeyTarget::Frontend { action })
            .map(|h| h.bindings.clone())
    };
    assert_eq!(
        keys(FrontendAction::StartRecording),
        keys(FrontendAction::StopRecording)
    );
    assert_eq!(
        keys(FrontendAction::EnableStudioMode),
        keys(FrontendAction::DisableStudioMode)
    );
    assert_eq!(
        keys(FrontendAction::Transition),
        Some(vec![KeyCombo::new("Space")])
    );
    assert_eq!(FrontendAction::SplitFile.pair(), None);
    assert_eq!(
        FrontendAction::StopVirtualCamera.pair(),
        Some(FrontendAction::StartVirtualCamera)
    );
}

#[test]
fn hotkeys_of_removed_targets_are_pruned() {
    let mut setup = Setup::new("A", SetupKind::Stream, "Uno");
    let scene = setup.scenes.program;
    let other = setup.scenes.add_scene("Dos");
    let source = setup
        .scenes
        .add_source(
            scene,
            "Mic",
            rollive_scene::SourceKind::AudioInput {
                device_id: String::new(),
                downmix: false,
                channel_map: Vec::new(),
            },
        )
        .unwrap();
    let item = setup.scenes.scene(scene).unwrap().items[0].id;
    let quick = setup.transitions.quick[0].id;
    let targets = [
        HotkeyTarget::Scene { scene: other },
        HotkeyTarget::Source {
            source,
            action: SourceHotkey::Mute,
        },
        HotkeyTarget::Item {
            scene,
            item,
            action: ItemHotkey::Show,
        },
        HotkeyTarget::QuickTransition { quick },
        HotkeyTarget::Scene {
            scene: SceneId::new(),
        },
        HotkeyTarget::QuickTransition {
            quick: QuickTransitionId::new(),
        },
    ];
    setup.hotkeys = targets.iter().map(|t| Hotkey::new(*t, "F1")).collect();
    setup.prune();
    assert_eq!(setup.hotkeys.len(), 4);
    setup.scenes.remove_source(source).unwrap();
    setup.scenes.remove_scene(other).unwrap();
    setup.transitions.remove_quick(quick).unwrap();
    setup.prune();
    assert_eq!(setup.hotkeys, Vec::new());
}
