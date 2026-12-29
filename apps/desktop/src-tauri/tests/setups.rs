use rollive_desktop::setups::{ServiceError, SetupService};
use rollive_scene::{MoveSettings, SceneCommand, SourceKind};
use rollive_setup::{OutputCanvas, SetupKind, SetupSummary};
use std::path::Path;
use tempfile::TempDir;
use uuid::Uuid;

const SCENE: &str = "Escena";

fn service() -> (TempDir, SetupService) {
    let dir = TempDir::new().unwrap();
    let service = SetupService::open(dir.path()).unwrap();
    (dir, service)
}

fn add_color(service: &mut SetupService) {
    let scene = service.active().unwrap().scenes.program;
    let kind = SourceKind::color();
    let command = SceneCommand::AddSource {
        scene,
        name: "Fondo".into(),
        kind,
    };
    service.apply(command).unwrap();
}

#[test]
fn starts_without_active_setup() {
    let (_dir, mut service) = service();
    assert!(service.active().is_none());
    assert!(matches!(service.undo(), Err(ServiceError::NoActiveSetup)));
    let command = SceneCommand::AddScene {
        name: "B".into(),
        items: Vec::new(),
    };
    assert!(matches!(
        service.apply(command),
        Err(ServiceError::NoActiveSetup)
    ));
}

#[test]
fn create_activates_and_survives_restart() {
    let (dir, mut service) = service();
    service.create("Podcast", SetupKind::Stream, SCENE).unwrap();
    add_color(&mut service);
    service.flush();
    let reopened = SetupService::open(dir.path()).unwrap();
    assert_eq!(reopened.active().unwrap().name, "Podcast");
    assert_eq!(reopened.active().unwrap().scenes.sources.len(), 1);
    assert_eq!(reopened.prefs().active_setup.as_deref(), Some("Podcast"));
}

#[test]
fn bundled_setup_templates_load_with_move_and_fade_only() {
    let (_dir, mut service) = service();
    let templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/templates");
    service.seed_templates(&templates).unwrap();
    let summaries = service.list().unwrap();
    assert_eq!(summaries.len(), 4);
    for summary in summaries {
        let setup = service.activate(&summary.name).unwrap();
        assert_eq!(setup.transitions.list.len(), 2);
        assert_eq!(
            setup.transitions.list[0].kind,
            rollive_setup::TransitionKind::Move(MoveSettings::default())
        );
        assert_eq!(
            setup.transitions.list[1].kind,
            rollive_setup::TransitionKind::Fade
        );
        assert_eq!(
            setup.transitions.current().kind,
            rollive_setup::TransitionKind::Fade
        );
    }
}

#[test]
fn undo_and_redo_are_persisted() {
    let (_dir, mut service) = service();
    service
        .create("Tutorial", SetupKind::Stream, SCENE)
        .unwrap();
    add_color(&mut service);
    assert_eq!(service.undo().unwrap().scenes.sources.len(), 0);
    assert_eq!(service.undo().unwrap().scenes.sources.len(), 0);
    assert_eq!(service.redo().unwrap().scenes.sources.len(), 1);
}

#[test]
fn invalid_command_reports_scene_error() {
    let (_dir, mut service) = service();
    service.create("A", SetupKind::Stream, SCENE).unwrap();
    let command = SceneCommand::MoveScene { from: 0, to: 3 };
    let error = service.apply(command).unwrap_err();
    assert!(matches!(error, ServiceError::Scene(_)));
    assert_eq!(
        serde_json::to_string(&error).unwrap(),
        "\"index out of range\""
    );
}

#[test]
fn rename_and_delete_track_active_setup() {
    let (dir, mut service) = service();
    service.create("Juego", SetupKind::Stream, SCENE).unwrap();
    service.duplicate("Juego", "Juego copia").unwrap();
    service.rename("Juego copia", "Otro").unwrap();
    assert_eq!(service.active().unwrap().name, "Juego");
    service.rename("Juego", "Directo").unwrap();
    assert_eq!(service.active().unwrap().name, "Directo");
    service.delete("Otro").unwrap();
    assert!(service.active().is_some());
    service.delete("Directo").unwrap();
    assert!(service.active().is_none());
    assert_eq!(service.list().unwrap().len(), 0);
    let reopened = SetupService::open(dir.path()).unwrap();
    assert_eq!(reopened.prefs().active_setup, None);
}

#[test]
fn the_setup_order_survives_a_restart() {
    let (dir, mut service) = service();
    for name in ["A", "B"] {
        service.create(name, SetupKind::Stream, SCENE).unwrap();
    }
    let names = |list: Vec<SetupSummary>| list.into_iter().map(|s| s.name).collect::<Vec<_>>();
    let order = ["B", "A"].map(String::from);
    assert_eq!(names(service.reorder(&order).unwrap()), order);
    let reopened = SetupService::open(dir.path()).unwrap();
    assert_eq!(names(reopened.list().unwrap()), order);
}

#[test]
fn export_import_and_activate() {
    let (dir, mut service) = service();
    service
        .create("Videollamada", SetupKind::Stream, SCENE)
        .unwrap();
    let file = dir.path().join("x.rollive");
    service.export("Videollamada", &file).unwrap();
    let imported = service.import(&file).unwrap();
    service.activate(&imported.name).unwrap();
    assert_eq!(service.active().unwrap().name, "Videollamada (2)");
    assert!(matches!(
        service.activate("missing"),
        Err(ServiceError::Setup(_))
    ));
}

#[test]
fn missing_active_file_starts_empty() {
    let (dir, mut service) = service();
    service.create("Borrado", SetupKind::Stream, SCENE).unwrap();
    std::fs::remove_file(dir.path().join("Borrado.rollive")).unwrap();
    let reopened = SetupService::open(dir.path()).unwrap();
    assert!(reopened.active().is_none());
}

#[test]
fn seeds_bundled_templates_once() {
    let templates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/templates");
    let (_dir, mut seeded) = service();
    seeded.seed_templates(&templates).unwrap();
    let names: Vec<String> = seeded.list().unwrap().into_iter().map(|s| s.name).collect();
    assert_eq!(
        names,
        [
            "Directo de juego",
            "Podcast",
            "Tutorial de pantalla",
            "Videollamada"
        ]
    );
    seeded.delete("Podcast").unwrap();
    seeded.seed_templates(&templates).unwrap();
    assert_eq!(seeded.list().unwrap().len(), 3);
    let missing = templates.join("missing");
    let (_other, empty) = service();
    assert!(empty.seed_templates(&missing).is_err());
}

#[test]
fn kind_is_saved_with_the_setup() {
    let (dir, mut service) = service();
    assert!(matches!(
        service.set_kind(SetupKind::Record),
        Err(ServiceError::NoActiveSetup)
    ));
    service
        .create("Tutorial", SetupKind::Stream, SCENE)
        .unwrap();
    assert_eq!(service.active().unwrap().kind, SetupKind::Stream);
    service.set_kind(SetupKind::Record).unwrap();
    service.flush();
    let reopened = SetupService::open(dir.path()).unwrap();
    assert_eq!(reopened.active().unwrap().kind, SetupKind::Record);
    assert_eq!(reopened.list().unwrap()[0].kind, SetupKind::Record);
}

#[test]
fn source_audio_is_saved() {
    use rollive_scene::SourceId;
    use rollive_setup::SourceAudio;

    let (_dir, mut service) = service();
    let id = SourceId::new();
    let muted = SourceAudio {
        muted: true,
        ..SourceAudio::default()
    };
    assert!(matches!(
        service.set_source_audio(id, muted),
        Err(ServiceError::NoActiveSetup)
    ));
    service.create("A", SetupKind::Stream, SCENE).unwrap();
    assert!(
        service
            .set_source_audio(id, muted)
            .unwrap()
            .audio
            .source(id)
            .muted
    );
    let mut names: [String; 6] = Default::default();
    names[1] = "Voz".into();
    let saved = service.set_track_names(names.clone()).unwrap();
    assert_eq!(saved.audio.track_names, names);
}

#[test]
fn setups_pick_which_shared_destinations_they_stream_to() {
    let (_dir, mut service) = service();
    let kick = rollive_setup::Destination::new(rollive_setup::Platform::Kick, "Kick", "");
    let twitch = rollive_setup::Destination::new(rollive_setup::Platform::Twitch, "Twitch", "");
    let prefs = service
        .set_app_destinations(vec![kick.clone(), twitch])
        .unwrap();
    assert_eq!(prefs.destinations.len(), 2);
    assert!(matches!(
        service.set_destinations(vec![kick.id]),
        Err(ServiceError::NoActiveSetup)
    ));
    assert_eq!(service.streamed(), []);
    service.create("Directo", SetupKind::Stream, SCENE).unwrap();
    let setup = service.set_destinations(vec![kick.id]).unwrap();
    assert_eq!(setup.destinations, [kick.id]);
    assert_eq!(service.streamed(), [kick]);
    let broadcast = rollive_setup::BroadcastInfo {
        title: "Hoy".into(),
        ..Default::default()
    };
    assert_eq!(
        service.set_broadcast(broadcast).unwrap().broadcast.title,
        "Hoy"
    );
}

fn add_scene(service: &mut SetupService, name: &str) -> rollive_scene::SceneId {
    let command = SceneCommand::AddScene {
        name: name.into(),
        items: Vec::new(),
    };
    let setup = service.apply(command).unwrap();
    setup.scenes.scenes.last().unwrap().id
}

#[test]
fn scene_switches_never_enter_the_history() {
    let (_dir, mut service) = service();
    service.create("Vivo", SetupKind::Stream, SCENE).unwrap();
    let first = service.active().unwrap().scenes.program;
    let second = add_scene(&mut service, "B");
    service
        .apply(SceneCommand::SetProgram { scene: second })
        .unwrap();
    service
        .apply(SceneCommand::SetPreview { scene: Some(first) })
        .unwrap();
    let undone = service.undo().unwrap();
    assert_eq!(undone.scenes.scenes.len(), 1);
    assert_eq!(undone.scenes.program, first);
}

#[test]
fn undo_keeps_the_scene_on_air() {
    let (_dir, mut service) = service();
    service.create("Vivo", SetupKind::Stream, SCENE).unwrap();
    let second = add_scene(&mut service, "B");
    service
        .apply(SceneCommand::SetProgram { scene: second })
        .unwrap();
    service
        .apply(SceneCommand::SetPreview {
            scene: Some(second),
        })
        .unwrap();
    add_color(&mut service);
    let undone = service.undo().unwrap();
    assert_eq!(undone.scenes.sources.len(), 0);
    assert_eq!(undone.scenes.program, second);
    assert_eq!(undone.scenes.preview, Some(second));
    let redone = service.redo().unwrap();
    assert_eq!(redone.scenes.program, second);
}

#[test]
fn undoing_the_scene_on_air_falls_back_to_the_restored_program() {
    let (_dir, mut service) = service();
    service.create("Vivo", SetupKind::Stream, SCENE).unwrap();
    let first = service.active().unwrap().scenes.program;
    let second = add_scene(&mut service, "B");
    service
        .apply(SceneCommand::SetProgram { scene: second })
        .unwrap();
    let undone = service.undo().unwrap();
    assert_eq!(undone.scenes.scenes.len(), 1);
    assert_eq!(undone.scenes.program, first);
}

#[test]
fn a_take_during_a_transition_is_ignored() {
    let (_dir, mut service) = service();
    service.create("Vivo", SetupKind::Stream, SCENE).unwrap();
    let first = service.active().unwrap().scenes.program;
    let second = add_scene(&mut service, "B");
    let ignored = service
        .apply_during(SceneCommand::Take { scene: second }, true)
        .unwrap();
    assert_eq!(ignored.scenes.program, first);
    let taken = service
        .apply_during(SceneCommand::Take { scene: second }, false)
        .unwrap();
    assert_eq!(taken.scenes.program, second);
    let direct = service
        .apply_during(SceneCommand::SetProgram { scene: first }, true)
        .unwrap();
    assert_eq!(direct.scenes.program, first);
    assert_eq!(service.undo().unwrap().scenes.scenes.len(), 1);
}

fn studio_service(transition: &rollive_setup::TransitionKind) -> (TempDir, SetupService) {
    let (dir, mut service) = service();
    service.create("Vivo", SetupKind::Stream, SCENE).unwrap();
    service
        .configure(|setup| {
            let id = if matches!(transition, rollive_setup::TransitionKind::Cut) {
                setup.transitions.add("Corte", transition.clone()).unwrap()
            } else {
                setup.transitions.built_in(transition).unwrap().id
            };
            setup.transitions.current = id;
        })
        .unwrap();
    (dir, service)
}

fn take(service: &mut SetupService, scene: rollive_scene::SceneId) -> rollive_setup::Setup {
    service
        .apply_during(SceneCommand::Take { scene }, false)
        .unwrap()
}

#[test]
fn a_take_cues_the_old_program_once_the_transition_ends() {
    let (_dir, mut service) = studio_service(&rollive_setup::TransitionKind::Fade);
    let first = service.active().unwrap().scenes.program;
    let second = add_scene(&mut service, "B");
    let taken = take(&mut service, second);
    assert_eq!(taken.scenes.program, second);
    assert_eq!(taken.scenes.preview, None);
    let swapped = service.finish_transition().unwrap().unwrap();
    assert_eq!(swapped.scenes.preview, Some(first));
    assert!(service.finish_transition().unwrap().is_none());
}

#[test]
fn a_cut_swaps_at_once_even_if_legacy_preferences_disable_swapping() {
    let (_dir, mut service) = studio_service(&rollive_setup::TransitionKind::Cut);
    let first = service.active().unwrap().scenes.program;
    let second = add_scene(&mut service, "B");
    assert_eq!(take(&mut service, second).scenes.preview, Some(first));
    let mut prefs = service.prefs().clone();
    prefs.studio.swap_scenes = false;
    service.set_prefs(prefs).unwrap();
    let back = take(&mut service, first);
    assert_eq!(back.scenes.preview, Some(second));
}

#[test]
fn the_program_keeps_its_own_copy_while_the_scene_is_edited() {
    let (_dir, mut service) = studio_service(&rollive_setup::TransitionKind::Cut);
    let first = service.active().unwrap().scenes.program;
    let taken = take(&mut service, first);
    assert!(taken.scenes.program_snapshot.is_some());
    add_color(&mut service);
    let edited = service.active().unwrap().scenes.clone();
    assert_eq!(edited.scene(first).unwrap().items.len(), 1);
    assert_eq!(edited.composed_scene(first).unwrap().items.len(), 0);
    let retaken = take(&mut service, first);
    assert_eq!(retaken.scenes.composed_scene(first).unwrap().items.len(), 1);
    let cut = service
        .apply(SceneCommand::SetProgram { scene: first })
        .unwrap();
    assert!(cut.scenes.program_snapshot.is_none());
}

#[test]
fn legacy_take_preferences_do_not_change_the_fixed_scene_duplication() {
    let (_dir, mut service) = studio_service(&rollive_setup::TransitionKind::Cut);
    let first = service.active().unwrap().scenes.program;
    let mut prefs = service.prefs().clone();
    prefs.studio.scene_duplication = false;
    service.set_prefs(prefs).unwrap();
    let same = take(&mut service, first);
    assert!(same.scenes.program_snapshot.is_some());
    assert_eq!(same.scenes.preview, None);
}

#[test]
fn legacy_source_duplication_preference_is_ignored() {
    let (_dir, mut service) = studio_service(&rollive_setup::TransitionKind::Cut);
    let first = service.active().unwrap().scenes.program;
    for (name, kind) in [
        (
            "Rótulo",
            SourceKind::Text(rollive_scene::TextSettings::manual("Hola")),
        ),
        (
            "Pantalla",
            SourceKind::Display {
                display_id: String::new(),
                show_cursor: true,
                hide_rollive: true,
            },
        ),
    ] {
        let command = SceneCommand::AddSource {
            scene: first,
            name: name.into(),
            kind,
        };
        service.apply(command).unwrap();
    }
    let mut prefs = service.prefs().clone();
    prefs.studio.edit_properties = true;
    service.set_prefs(prefs).unwrap();
    let taken = take(&mut service, first);
    let scenes = &taken.scenes;
    assert_eq!(scenes.snapshot_sources.len(), 0);
    let snapshot = scenes.composed_scene(first).unwrap();
    let originals: Vec<_> = scenes.sources.iter().map(|s| s.id).collect();
    assert!(originals.contains(&snapshot.items[0].source));
    assert!(originals.contains(&snapshot.items[1].source));
    assert!(scenes.source(snapshot.items[0].source).is_ok());
    let mut prefs = service.prefs().clone();
    prefs.studio.scene_duplication = false;
    service.set_prefs(prefs).unwrap();
    assert!(service.active().unwrap().scenes.program_snapshot.is_some());
}

#[test]
fn an_older_app_wide_push_to_talk_moves_onto_each_microphone() {
    let (dir, mut service) = service();
    service.create("Voz", SetupKind::Stream, SCENE).unwrap();
    let scene = service.active().unwrap().scenes.program;
    let mic = SourceKind::AudioInput {
        device_id: String::new(),
        downmix: true,
        channel_map: Vec::new(),
    };
    for (name, kind) in [("Mic", mic), ("Fondo", SourceKind::color())] {
        let command = SceneCommand::AddSource {
            scene,
            name: name.into(),
            kind,
        };
        service.apply(command).unwrap();
    }
    drop(service);
    let prefs = dir.path().join("prefs.json");
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&prefs).unwrap()).unwrap();
    json["pushToTalk"] = serde_json::json!({"enabled": true, "releaseMs": 350});
    std::fs::write(&prefs, json.to_string()).unwrap();
    let reopened = SetupService::open(dir.path()).unwrap();
    let setup = reopened.active().unwrap();
    let push = |name: &str| {
        let id = setup
            .scenes
            .sources
            .iter()
            .find(|s| s.name == name)
            .unwrap()
            .id;
        setup.audio.source(id).push_to_talk
    };
    assert_eq!(
        push("Mic"),
        rollive_setup::PushKey {
            enabled: true,
            delay_ms: 350,
        }
    );
    assert!(!push("Fondo").enabled);
    let saved = std::fs::read_to_string(&prefs).unwrap();
    assert!(!saved.contains("pushToTalk"));
}

fn mic(service: &mut SetupService) -> rollive_scene::SourceId {
    let scene = service.active().unwrap().scenes.program;
    let kind = SourceKind::AudioInput {
        device_id: String::new(),
        downmix: false,
        channel_map: Vec::new(),
    };
    let command = SceneCommand::AddSource {
        scene,
        name: "Micro".into(),
        kind,
    };
    let setup = service.apply(command).unwrap();
    setup.scenes.sources.last().unwrap().id
}

#[test]
fn each_audio_setting_undoes_and_redoes() {
    let (_dir, mut service) = service();
    service.create("Audio", SetupKind::Stream, SCENE).unwrap();
    let id = mic(&mut service);
    let edits: [fn(&mut rollive_setup::SourceAudio); 9] = [
        |a| a.volume_db = -12.0,
        |a| a.muted = true,
        |a| a.mono = true,
        |a| a.balance = -0.5,
        |a| a.sync_offset_ms = 120,
        |a| a.monitoring = rollive_setup::Monitoring::MonitorAndOutput,
        |a| a.tracks = 0b10,
        |a| a.push_to_talk.enabled = true,
        |a| a.push_to_mute.enabled = true,
    ];
    for edit in edits {
        let before = service.active().unwrap().audio.source(id);
        let mut after = before;
        edit(&mut after);
        service.set_source_audio(id, after).unwrap();
        assert_eq!(service.undo().unwrap().audio.source(id), before);
        assert!(service.can_redo());
        assert_eq!(service.redo().unwrap().audio.source(id), after);
        service
            .set_source_audio(id, rollive_setup::SourceAudio::default())
            .unwrap();
    }
}

#[test]
fn a_volume_drag_undoes_in_one_step() {
    let (_dir, mut service) = service();
    service.create("Audio", SetupKind::Stream, SCENE).unwrap();
    let id = mic(&mut service);
    let start = service.active().unwrap().audio.source(id);
    for db in [-1.0, -2.0, -3.0, -4.0] {
        let audio = rollive_setup::SourceAudio {
            volume_db: db,
            ..start
        };
        service.set_source_audio(id, audio).unwrap();
    }
    let mute = rollive_setup::SourceAudio {
        volume_db: -4.0,
        muted: true,
        ..start
    };
    service.set_source_audio(id, mute).unwrap();
    let unmuted = service.undo().unwrap().audio.source(id);
    assert!(!unmuted.muted);
    assert!((unmuted.volume_db + 4.0).abs() < f32::EPSILON);
    assert_eq!(service.undo().unwrap().audio.source(id), start);
    assert_eq!(service.undo().unwrap().scenes.sources.len(), 0);
    assert!(!service.can_undo());
    let same = service.active().unwrap().clone();
    service
        .edit(rollive_setup::HistoryAction::Edit, |_| {})
        .unwrap();
    assert_eq!(service.active().unwrap(), &same);
    assert!(!service.can_undo());
}

#[test]
fn configuration_stays_out_of_the_history() {
    let (_dir, mut service) = service();
    service.create("Ajustes", SetupKind::Stream, SCENE).unwrap();
    service.set_kind(SetupKind::Record).unwrap();
    service.set_track_names(Default::default()).unwrap();
    let refused = service.try_configure(|setup| setup.transitions.set_duration(1));
    assert!(matches!(refused, Err(ServiceError::Setup(_))));
    assert_eq!(service.active().unwrap().transitions.duration_ms, 300);
    assert!(!service.can_undo());
    service.set_studio_mode(true).unwrap();
    assert!(service.prefs().studio_mode);
}

fn studio(transition: &rollive_setup::TransitionKind) -> (TempDir, SetupService) {
    let (dir, mut service) = studio_service(transition);
    service.set_studio_mode(true).unwrap();
    (dir, service)
}

#[test]
fn quick_transitions_take_the_preview_with_their_own_transition() {
    use rollive_desktop::preview::PreviewHandle;
    use rollive_desktop::transition::TransitionRequest;

    let (_dir, mut service) = studio(&rollive_setup::TransitionKind::Fade);
    let first = service.active().unwrap().scenes.program;
    let second = add_scene(&mut service, "B");
    let quick = service.active().unwrap().transitions.quick.clone();
    let preview = PreviewHandle::default();
    let same = service
        .quick_transition(quick[0].id, preview.transition())
        .unwrap();
    assert_eq!(same.scenes.program, first);
    assert!(preview.transition().take_request().is_none());
    service
        .apply(SceneCommand::SetPreview {
            scene: Some(second),
        })
        .unwrap();
    let cut = service
        .quick_transition(quick[0].id, preview.transition())
        .unwrap();
    assert_eq!(cut.scenes.program, second);
    assert!(matches!(
        preview.transition().take_request(),
        Some(TransitionRequest::Use(c)) if c.kind == rollive_setup::TransitionKind::Cut
    ));
    assert_eq!(cut.scenes.preview, Some(first), "a cut swaps at once");
    let missing = service.quick_transition(
        rollive_setup::QuickTransitionId::new(),
        preview.transition(),
    );
    assert!(missing.is_err());
}

#[test]
fn fade_to_black_goes_to_black_and_back() {
    use rollive_desktop::preview::PreviewHandle;

    let (_dir, mut service) = studio(&rollive_setup::TransitionKind::Fade);
    let first = service.active().unwrap().scenes.program;
    let black = service.active().unwrap().transitions.quick[2];
    assert!(black.to_black);
    let preview = PreviewHandle::default();
    let dark = service
        .quick_transition(black.id, preview.transition())
        .unwrap();
    assert!(dark.scenes.black && dark.scenes.on_air().is_none());
    assert!(preview.transition().take_request().is_some());
    let restored = service
        .quick_transition(black.id, preview.transition())
        .unwrap();
    assert_eq!(restored.scenes.on_air(), Some(first));
    service
        .quick_transition(black.id, preview.transition())
        .unwrap();
    let cut = service
        .apply(SceneCommand::SetProgram { scene: first })
        .unwrap();
    assert!(!cut.scenes.black);
}

#[test]
fn the_tbar_completes_holds_or_cancels() {
    use rollive_desktop::preview::PreviewHandle;
    use rollive_desktop::transition::TransitionRequest;

    let (_dir, mut service) = studio(&rollive_setup::TransitionKind::Fade);
    let first = service.active().unwrap().scenes.program;
    let second = add_scene(&mut service, "B");
    let preview = PreviewHandle::default();
    assert_eq!(
        service
            .move_tbar(400, preview.transition())
            .unwrap()
            .scenes
            .program,
        first
    );
    assert_eq!(
        service
            .release_tbar(1024, preview.transition())
            .unwrap()
            .scenes
            .program,
        first
    );
    service
        .apply(SceneCommand::SetPreview {
            scene: Some(second),
        })
        .unwrap();
    let held = service.move_tbar(400, preview.transition()).unwrap();
    assert_eq!(held.scenes.program, second);
    assert!(matches!(
        preview.transition().take_request(),
        Some(TransitionRequest::Manual(_))
    ));
    service.move_tbar(512, preview.transition()).unwrap();
    assert_eq!(preview.transition().manual(), Some(0.5));
    service.release_tbar(600, preview.transition()).unwrap();
    assert_eq!(preview.transition().manual(), Some(tbar(600)));
    let cancelled = service.release_tbar(50, preview.transition()).unwrap();
    assert_eq!(cancelled.scenes.program, first);
    assert_eq!(cancelled.scenes.preview, Some(second));
    assert!(matches!(
        preview.transition().take_request(),
        Some(TransitionRequest::Cancel)
    ));
    assert_eq!(preview.transition().manual(), None);
    service.move_tbar(300, preview.transition()).unwrap();
    let done = service.release_tbar(1000, preview.transition()).unwrap();
    assert_eq!(done.scenes.program, second);
    assert_eq!(preview.transition().manual(), None);
    assert_eq!(
        service.finish_transition().unwrap().unwrap().scenes.preview,
        Some(first)
    );
}

fn tbar(position: u32) -> f32 {
    rollive_desktop::transition::tbar_t(position)
}

fn saved(dir: &TempDir, name: &str) -> rollive_setup::Setup {
    rollive_setup::SetupStore::open(dir.path())
        .unwrap()
        .load(name)
        .unwrap()
}

#[test]
fn changes_reach_the_disk_after_a_short_delay() {
    let (dir, mut service) = service();
    service
        .create("Diferido", SetupKind::Stream, SCENE)
        .unwrap();
    add_color(&mut service);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while saved(&dir, "Diferido").scenes.sources.is_empty() {
        assert!(
            std::time::Instant::now() < deadline,
            "the change was never written"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[test]
fn a_burst_of_changes_keeps_the_latest() {
    let (dir, mut service) = service();
    service.create("Rafaga", SetupKind::Stream, SCENE).unwrap();
    for _ in 0..5 {
        add_color(&mut service);
    }
    drop(service);
    assert_eq!(saved(&dir, "Rafaga").scenes.sources.len(), 5);
}

#[test]
fn dragging_the_tbar_writes_only_on_release() {
    use rollive_desktop::preview::PreviewHandle;

    let (dir, mut service) = studio(&rollive_setup::TransitionKind::Fade);
    let first = service.active().unwrap().scenes.program;
    let second = add_scene(&mut service, "B");
    service
        .apply(SceneCommand::SetPreview {
            scene: Some(second),
        })
        .unwrap();
    service.flush();
    let preview = PreviewHandle::default();
    for position in [100, 400, 700, 900] {
        service.move_tbar(position, preview.transition()).unwrap();
    }
    std::thread::sleep(std::time::Duration::from_millis(400));
    assert_eq!(saved(&dir, "Vivo").scenes.program, first);
    service.release_tbar(1024, preview.transition()).unwrap();
    service.flush();
    assert_eq!(saved(&dir, "Vivo").scenes.program, second);
}

#[test]
fn the_feed_follows_every_change_and_wakes_listeners() {
    let (_dir, mut service) = service();
    let feed = service.feed();
    let (notify, changes) = std::sync::mpsc::channel();
    feed.subscribe(notify);
    assert!(feed.setup().is_none());
    service.create("Feed", SetupKind::Stream, SCENE).unwrap();
    assert_eq!(feed.setup().unwrap().name, "Feed");
    assert_eq!(feed.prefs().active_setup.as_deref(), Some("Feed"));
    changes.try_iter().for_each(drop);
    add_color(&mut service);
    assert!(changes.try_recv().is_ok());
    let (setup, _) = feed.snapshot();
    assert_eq!(setup.unwrap().scenes.sources.len(), 1);
    service.set_studio_mode(true).unwrap();
    assert!(feed.prefs().studio_mode);
    service.delete("Feed").unwrap();
    assert!(feed.setup().is_none());
}

#[test]
fn the_feed_shows_the_tbar_take_before_it_is_saved() {
    use rollive_desktop::preview::PreviewHandle;

    let (_dir, mut service) = studio(&rollive_setup::TransitionKind::Fade);
    let second = add_scene(&mut service, "B");
    service
        .apply(SceneCommand::SetPreview {
            scene: Some(second),
        })
        .unwrap();
    let preview = PreviewHandle::default();
    service.move_tbar(400, preview.transition()).unwrap();
    assert_eq!(service.feed().setup().unwrap().scenes.program, second);
}

#[test]
fn a_take_and_the_tbar_move_both_canvases() {
    use rollive_desktop::preview::PreviewHandle;
    let dir = tempfile::tempdir().unwrap();
    let mut service = SetupService::open(dir.path()).unwrap();
    let first = service.create("a", SetupKind::Stream, "s").unwrap();
    let main = first.scenes.program;
    let added = service.apply(SceneCommand::AddScene {
        name: "t".into(),
        items: Vec::new(),
    });
    let second = added.unwrap().scenes.scenes[1].id;
    let create = SceneCommand::CreateVertical {
        width: 1920,
        height: 1080,
        sizes: Vec::new(),
    };
    let scenes = service.apply(create).unwrap().scenes;
    let before = scenes.programs();
    let after = scenes.programs_with(second).unwrap();
    assert_ne!(before.vertical, after.vertical);

    let taken = take(&mut service, second);
    assert_eq!(taken.scenes.programs(), after);
    assert_eq!(
        taken.scenes.vertical_snapshot.is_some(),
        taken.scenes.program_snapshot.is_some()
    );
    let swapped = service.finish_transition().unwrap().unwrap().scenes;
    assert_eq!(swapped.preview, Some(main));
    assert_eq!(swapped.vertical.unwrap().preview, before.vertical);

    let handle = PreviewHandle::default();
    let moved = service.move_tbar(400, handle.transition()).unwrap();
    assert_eq!(moved.scenes.programs(), before);
    let cancelled = service.release_tbar(20, handle.transition()).unwrap();
    assert_eq!(cancelled.scenes.programs(), after);
}

#[test]
fn destinations_choose_the_vertical_canvas_only_while_there_is_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut service = SetupService::open(dir.path()).unwrap();
    let created = service.create("a", SetupKind::Stream, "s").unwrap();
    assert_eq!(created.vertical_destinations, Vec::<Uuid>::new());
    let id = Uuid::new_v4();
    assert!(service.set_vertical_destinations(vec![id]).is_err());
    let create = SceneCommand::CreateVertical {
        width: 1920,
        height: 1080,
        sizes: Vec::new(),
    };
    service.apply(create).unwrap();
    let chosen = service.set_vertical_destinations(vec![id]).unwrap();
    assert_eq!(chosen.canvas_of(id), OutputCanvas::Vertical);
    let removed = service.apply(SceneCommand::RemoveVertical).unwrap();
    assert_eq!(removed.canvas_of(id), OutputCanvas::Main);
}
