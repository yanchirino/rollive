mod support;

use std::fs;

use rollive_scene::SourceKind;
use rollive_scene::{MoveSettings, SceneTransition, SwipeSettings, TransitionKind};
use rollive_setup::{
    AppPrefs, FrameRate, Locale, PrefsStore, Setup, SetupError, SetupKind, SetupStore,
    SetupSummary, VideoSettings,
};
use support::import_old;
use tempfile::TempDir;

const SCENE: &str = "Escena";

fn store() -> (TempDir, SetupStore) {
    let dir = TempDir::new().unwrap();
    let store = SetupStore::open(dir.path().join("setups")).unwrap();
    (dir, store)
}

#[test]
fn create_save_and_reload() {
    let (_dir, store) = store();
    let mut setup = store.create("Podcast", SetupKind::Stream, SCENE).unwrap();
    assert_eq!(setup.video.base(), (1920, 1080));
    let scene = setup.scenes.program;
    setup
        .scenes
        .add_source(
            scene,
            "Mic",
            SourceKind::AudioInput {
                device_id: "m".into(),
                downmix: true,
                channel_map: Vec::new(),
            },
        )
        .unwrap();
    store.save(&setup).unwrap();
    assert_eq!(store.load("Podcast").unwrap(), setup);
    assert_eq!(store.list().unwrap(), vec!["Podcast"]);
}

#[test]
fn removing_a_transition_survives_reload_and_keeps_its_references_valid() {
    let (_dir, store) = store();
    let mut setup = store.create("Podcast", SetupKind::Stream, SCENE).unwrap();
    let scene = setup.scenes.program;
    let removed = setup
        .transitions
        .add("Lado", TransitionKind::Swipe(SwipeSettings::default()))
        .unwrap();
    setup.transitions.current = removed;
    let quick = setup.transitions.add_quick(removed, 700).unwrap();
    setup.scenes.scenes[0].transition = Some(SceneTransition::new(removed));
    setup.remove_transition(removed).unwrap();
    store.save(&setup).unwrap();

    let reopened = store.load("Podcast").unwrap();
    let fade = reopened
        .transitions
        .built_in(&TransitionKind::Fade)
        .unwrap()
        .id;
    assert_eq!(reopened.transitions.current, fade);
    assert_eq!(
        reopened.transitions.quick(quick.id).unwrap().transition,
        fade
    );
    assert_eq!(
        reopened.scenes.scene(scene).unwrap().transition.unwrap().id,
        fade
    );
    assert!(reopened.transitions.get(removed).is_none());
}

#[test]
fn importing_an_existing_setup_keeps_cut_and_adds_missing_defaults() {
    let (dir, store) = store();
    let mut setup = Setup::new("Imported", SetupKind::Stream, SCENE);
    let cut = setup.transitions.add("", TransitionKind::Cut).unwrap();
    let move_id = setup.transitions.list[0].id;
    setup
        .transitions
        .list
        .retain(|transition| transition.id != move_id);
    setup.transitions.current = cut;
    let file = dir.path().join("old.rollive");
    std::fs::write(&file, serde_json::to_vec_pretty(&setup).unwrap()).unwrap();

    let imported = store.import(&file).unwrap();
    assert_eq!(imported.transitions.list.len(), 3);
    assert_eq!(imported.transitions.current, cut);
    assert!(imported.transitions.get(cut).is_some());
    assert!(
        imported
            .transitions
            .built_in(&TransitionKind::Move(MoveSettings::default()))
            .is_some()
    );
    assert!(
        imported
            .transitions
            .built_in(&TransitionKind::Fade)
            .is_some()
    );
}

#[test]
fn create_rejects_duplicates_and_bad_names() {
    let (_dir, store) = store();
    store.create("Tutorial", SetupKind::Stream, SCENE).unwrap();
    assert!(matches!(
        store.create("Tutorial", SetupKind::Stream, SCENE),
        Err(SetupError::Exists(_))
    ));
    for bad in ["", "  ", "a/b", ".hidden", "c:d"] {
        assert!(
            matches!(
                store.create(bad, SetupKind::Stream, SCENE),
                Err(SetupError::InvalidName)
            ),
            "{bad}"
        );
    }
}

#[test]
fn duplicate_rename_delete() {
    let (_dir, store) = store();
    store.create("Juego", SetupKind::Stream, SCENE).unwrap();
    assert_eq!(
        store.duplicate("Juego", "Juego copia").unwrap().name,
        "Juego copia"
    );
    assert_eq!(
        store.duplicate("Juego", "Juego copia").unwrap().name,
        "Juego copia (2)"
    );
    store.rename("Juego", "Directo").unwrap();
    assert_eq!(
        store.list().unwrap(),
        vec!["Directo", "Juego copia", "Juego copia (2)"]
    );
    store.delete("Directo").unwrap();
    assert!(matches!(
        store.delete("Directo"),
        Err(SetupError::NotFound(_))
    ));
    assert!(matches!(
        store.load("Directo"),
        Err(SetupError::NotFound(_))
    ));
}

#[test]
fn export_and_import_roundtrip() {
    let (dir, store) = store();
    let mut setup = store
        .create("Videollamada", SetupKind::Stream, SCENE)
        .unwrap();
    setup.video = VideoSettings {
        frame_rate: FrameRate::new(30_000, 1001),
        ..VideoSettings::default()
    };
    store.save(&setup).unwrap();
    let file = dir.path().join("out.rollive");
    store.export("Videollamada", &file).unwrap();
    let imported = store.import(&file).unwrap();
    assert_eq!(imported.name, "Videollamada (2)");
    assert_eq!(imported.video.frame_rate(), FrameRate::new(30_000, 1001));
    assert_eq!(imported.scenes, setup.scenes);
}

#[test]
fn rejects_files_from_newer_versions_or_without_version() {
    let (dir, store) = store();
    let mut json = serde_json::to_value(Setup::new("Futuro", SetupKind::Stream, SCENE)).unwrap();
    json["version"] = 99.into();
    let file = dir.path().join("future.rollive");
    fs::write(&file, json.to_string()).unwrap();
    assert!(matches!(
        store.import(&file),
        Err(SetupError::NewerVersion(99))
    ));
    json.as_object_mut().unwrap().remove("version");
    fs::write(&file, json.to_string()).unwrap();
    assert!(matches!(
        store.import(&file),
        Err(SetupError::MissingVersion)
    ));
    fs::write(&file, "not json").unwrap();
    assert!(matches!(store.import(&file), Err(SetupError::Json(_))));
}

#[test]
fn missing_video_section_uses_defaults() {
    let (dir, store) = store();
    let mut json = serde_json::to_value(Setup::new("Viejo", SetupKind::Stream, SCENE)).unwrap();
    json.as_object_mut().unwrap().remove("video");
    let file = dir.path().join("old.rollive");
    fs::write(&file, json.to_string()).unwrap();
    assert_eq!(store.import(&file).unwrap().video, VideoSettings::default());
}

#[test]
fn prefs_are_separate_from_setups() {
    let (dir, store) = store();
    let prefs_store = PrefsStore::new(&dir.path().join("setups"));
    assert_eq!(prefs_store.load().unwrap(), AppPrefs::default());
    let prefs = AppPrefs {
        locale: Locale::En,
        active_setup: Some("Podcast".into()),
        ..AppPrefs::default()
    };
    prefs_store.save(&prefs).unwrap();
    assert_eq!(prefs_store.load().unwrap(), prefs);
    assert_eq!(store.list().unwrap().len(), 0);
}

#[test]
fn io_errors_surface() {
    let (dir, store) = store();
    assert!(matches!(
        store.import(&dir.path().join("nope.rollive")),
        Err(SetupError::Io(_))
    ));
    let blocker = dir.path().join("file");
    fs::write(&blocker, "").unwrap();
    assert!(matches!(
        SetupStore::open(blocker.join("sub")),
        Err(SetupError::Io(_))
    ));
}

#[test]
fn setups_keep_the_order_the_user_gives_them() {
    let (dir, store) = store();
    for name in ["A", "B", "C"] {
        store.create(name, SetupKind::Stream, SCENE).unwrap();
    }
    assert_eq!(store.list().unwrap(), ["A", "B", "C"]);
    store.reorder(&["C", "A", "B"].map(String::from)).unwrap();
    store.rename("A", "Z").unwrap();
    store.create("D", SetupKind::Stream, SCENE).unwrap();
    let reopened = SetupStore::open(dir.path().join("setups")).unwrap();
    assert_eq!(reopened.list().unwrap(), ["C", "Z", "B", "D"]);
    store.delete("C").unwrap();
    store.create("C", SetupKind::Stream, SCENE).unwrap();
    assert_eq!(store.list().unwrap(), ["Z", "B", "C", "D"]);
    fs::write(dir.path().join("setups").join("order.json"), "{").unwrap();
    assert_eq!(store.list().unwrap(), ["B", "C", "D", "Z"]);
}

#[test]
fn summaries_skip_broken_files() {
    let (dir, store) = store();
    store.create("Podcast", SetupKind::Stream, SCENE).unwrap();
    fs::write(dir.path().join("setups").join("Roto.rollive"), "{").unwrap();
    let summaries = store.summaries().unwrap();
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].name, "Podcast");
    assert_eq!((summaries[0].scenes, summaries[0].sources), (1, 0));
}

#[test]
fn audio_defaults_and_persists() {
    use rollive_scene::SourceId;
    use rollive_setup::SourceAudio;

    let (_dir, store) = store();
    let mut setup = store.create("Audio", SetupKind::Stream, SCENE).unwrap();
    let id = SourceId::new();
    assert_eq!(setup.audio.source(id), SourceAudio::default());
    let loud = SourceAudio {
        volume_db: 3.0,
        muted: true,
        ..SourceAudio::default()
    };
    setup.audio.sources.insert(id, loud);
    store.save(&setup).unwrap();
    assert_eq!(store.load("Audio").unwrap().audio.source(id), loud);
}

#[test]
fn version_one_setups_migrate_and_fill_new_capture_options() {
    let setup = import_old(1, |json| {
        json["scenes"]["sources"] = serde_json::json!([
            {"id": "00000000-0000-0000-0000-000000000001", "name": "Juego",
             "kind": {"type": "game", "windowId": "9"}},
            {"id": "00000000-0000-0000-0000-000000000002", "name": "Pantalla",
             "kind": {"type": "display", "displayId": "1"}},
            {"id": "00000000-0000-0000-0000-000000000003", "name": "Mic",
             "kind": {"type": "audioInput", "deviceId": ""}},
            {"id": "00000000-0000-0000-0000-000000000004", "name": "Cam",
             "kind": {"type": "camera", "deviceId": "0"}}
        ]);
    });
    let kinds: Vec<&SourceKind> = setup.scenes.sources.iter().map(|s| &s.kind).collect();
    if cfg!(target_os = "macos") {
        assert_eq!(
            kinds[0],
            &SourceKind::Window {
                window_id: "9".into(),
                show_cursor: true,
                show_hidden: false,
                show_empty_names: false,
            }
        );
    }
    assert_eq!(
        kinds[1],
        &SourceKind::Display {
            display_id: "1".into(),
            show_cursor: true,
            hide_rollive: true,
        }
    );
    assert_eq!(
        kinds[2],
        &SourceKind::AudioInput {
            device_id: String::new(),
            downmix: true,
            channel_map: Vec::new(),
        }
    );
    assert!(matches!(
        kinds[3],
        SourceKind::Camera {
            buffering: true,
            ..
        }
    ));
}

#[test]
fn version_two_audio_filters_gain_their_new_settings() {
    use rollive_scene::{Detector, ExpanderPreset, FilterKind, SuppressionMethod};

    let setup = import_old(2, |json| {
        json["audio"]["sources"] = serde_json::json!({
            "00000000-0000-0000-0000-000000000001": {"tracks": 4},
            "00000000-0000-0000-0000-000000000002": {"tracks": 1}
        });
        let filter = |kind: serde_json::Value| {
            serde_json::json!({"id": "00000000-0000-0000-0000-00000000000a", "enabled": true,
                               "kind": kind})
        };
        json["scenes"]["sources"] = serde_json::json!([{
            "id": "00000000-0000-0000-0000-000000000001", "name": "Mic",
            "kind": {"type": "audioInput", "deviceId": ""},
            "filters": [
                filter(serde_json::json!({"type": "noiseGate", "thresholdDb": -40.0,
                                          "attackMs": 25.0, "releaseMs": 150.0})),
                filter(serde_json::json!({"type": "compressor", "ratio": 4.0, "thresholdDb": -18.0,
                                          "attackMs": 6.0, "releaseMs": 60.0, "makeupDb": 3.0})),
                filter(serde_json::json!({"type": "expander", "ratio": 2.0, "thresholdDb": -40.0,
                                          "attackMs": 10.0, "releaseMs": 50.0})),
                filter(serde_json::json!({"type": "noiseSuppression"})),
                filter(serde_json::json!({"type": "bassBoost", "frequency": 120.0, "amount": 0.3})),
                filter(serde_json::json!({"type": "gain", "db": 2.0}))
            ]
        }]);
    });
    let kinds: Vec<&FilterKind> = setup.scenes.sources[0]
        .filters
        .iter()
        .map(|f| &f.kind)
        .collect();
    assert_eq!(
        kinds[..5],
        [
            &FilterKind::NoiseGate {
                open_threshold_db: -34.0,
                close_threshold_db: -40.0,
                attack_ms: 25.0,
                hold_ms: 200.0,
                release_ms: 150.0,
            },
            &FilterKind::Compressor {
                ratio: 4.0,
                threshold_db: -18.0,
                attack_ms: 6.0,
                release_ms: 60.0,
                output_gain_db: 3.0,
                sidechain: None,
            },
            &FilterKind::Expander {
                preset: ExpanderPreset::Expander,
                ratio: 2.0,
                threshold_db: -40.0,
                attack_ms: 10.0,
                release_ms: 50.0,
                output_gain_db: 0.0,
                detector: Detector::Rms,
            },
            &FilterKind::NoiseSuppression {
                method: SuppressionMethod::RnNoise,
                suppress_level_db: -30.0,
                intensity: 1.0,
            },
            &FilterKind::BassBoost {
                frequency: 120.0,
                amount: 0.3,
                threshold_db: -30.0,
                ratio: 8.0,
                attack_ms: 5.0,
                release_ms: 120.0,
                makeup_db: 18.0,
            },
        ]
    );
    assert_eq!(kinds[5], &FilterKind::Gain { db: 2.0 });
    assert_eq!(setup.recording.tracks, 0b111);
}

fn migrated_v3_filters(kinds: &[serde_json::Value]) -> Vec<rollive_scene::FilterKind> {
    let setup = import_old(3, |json| {
        let filters: Vec<serde_json::Value> = kinds
            .iter()
            .map(|kind| {
                serde_json::json!({"id": "00000000-0000-0000-0000-00000000000b", "enabled": true,
                                   "kind": kind})
            })
            .collect();
        json["scenes"]["sources"] = serde_json::json!([{
            "id": "00000000-0000-0000-0000-000000000001", "name": "Cam",
            "kind": {"type": "camera", "deviceId": "0"}, "filters": filters
        }]);
    });
    setup.scenes.sources[0]
        .filters
        .iter()
        .map(|f| f.kind.clone())
        .collect()
}

#[test]
fn version_three_colour_filters_move_to_the_new_settings() {
    use rollive_scene::{FilterKind, KeyAdjust, KeyColor};
    use serde_json::json;

    let kinds = migrated_v3_filters(&[
        json!({"type": "colorCorrection", "brightness": 0.1, "contrast": 0.2, "gamma": 0.3,
               "saturation": 1.5, "opacity": 0.9}),
        json!({"type": "chromaKey", "key": 0x0000_ffff_u32, "similarity": 400.0,
               "smoothness": 80.0, "spill": 100.0}),
        json!({"type": "chromaKey", "key": 0xff00_00ff_u32, "similarity": 400.0,
               "smoothness": 80.0, "spill": 100.0}),
        json!({"type": "colorKey", "key": 0xff00_00ff_u32, "similarity": 80.0,
               "smoothness": 50.0}),
        json!({"type": "colorKey", "key": 0x1234_56ff_u32, "similarity": 80.0,
               "smoothness": 50.0}),
        json!({"type": "lumaKey", "min": 0.1, "max": 0.9, "smoothness": 0.05}),
    ]);
    let adjust = KeyAdjust::default();
    let chroma = |color| FilterKind::ChromaKey {
        color,
        similarity: 400.0,
        smoothness: 80.0,
        spill: 100.0,
        adjust,
    };
    let key = |color| FilterKind::ColorKey {
        color,
        similarity: 80.0,
        smoothness: 50.0,
        adjust,
    };
    assert_eq!(
        kinds,
        [
            FilterKind::ColorCorrection {
                gamma: 0.3,
                contrast: 0.2,
                brightness: 0.1,
                saturation: 0.5,
                hue_shift: 0.0,
                opacity: 0.9,
                multiply: 0xffff_ffff,
                add: 0x0000_00ff,
            },
            chroma(KeyColor::Blue),
            chroma(KeyColor::Custom(0xff00_00ff)),
            key(KeyColor::Red),
            key(KeyColor::Custom(0x1234_56ff)),
            FilterKind::LumaKey {
                max: 0.9,
                max_smooth: 0.05,
                min: 0.1,
                min_smooth: 0.05,
            },
        ]
    );
}

#[test]
fn version_three_picture_filters_move_to_the_new_settings() {
    use rollive_scene::{FilterKind, MaskMode};
    use serde_json::json;

    let kinds = migrated_v3_filters(&[
        json!({"type": "lut", "path": "a.cube", "amount": 0.5}),
        json!({"type": "cropPad", "left": 10.4, "top": -5.0, "right": 0.0, "bottom": 2.6}),
        json!({"type": "imageMask", "path": "m.png", "mode": "multiply"}),
        json!({"type": "scroll", "horizontal": 50.0, "vertical": 0.0}),
        json!({"type": "renderDelay", "ms": 812.4}),
        json!({"type": "sharpen", "amount": 0.3}),
    ]);
    assert_eq!(
        kinds,
        [
            FilterKind::Lut {
                path: "a.cube".into(),
                amount: 0.5,
                passthrough_alpha: false,
            },
            FilterKind::CropPad {
                relative: true,
                left: 10,
                top: -5,
                right: 0,
                bottom: 3,
                width: 0,
                height: 0,
            },
            FilterKind::ImageMask {
                path: "m.png".into(),
                mode: MaskMode::Multiply,
                color: 0xffff_ffff,
                opacity: 1.0,
                stretch: true,
            },
            FilterKind::Scroll {
                horizontal: 50.0,
                vertical: 0.0,
                looping: true,
                limit_width: false,
                width: 100,
                limit_height: false,
                height: 100,
            },
            FilterKind::RenderDelay { ms: 500 },
            FilterKind::Sharpen { amount: 0.3 },
        ]
    );
}

const V4_IMAGE: &str = "00000000-0000-0000-0000-000000000001";
const V4_COLOR: &str = "00000000-0000-0000-0000-000000000002";
const V4_NESTED: &str = "00000000-0000-0000-0000-000000000003";

/// A version-4 setup whose first scene holds `transforms` over the image, then one colour and
/// one nested scene item.
fn migrated_v4(transforms: &[serde_json::Value]) -> rollive_setup::Setup {
    use serde_json::json;

    import_old(4, |json| {
        let other = "00000000-0000-0000-0000-0000000000ff";
        json["scenes"]["sources"] = json!([
            {"id": V4_IMAGE, "name": "Foto", "kind": {"type": "image", "path": "a.png"}},
            {"id": V4_COLOR, "name": "Fondo", "kind": {"type": "color", "rgba": 255}},
            {"id": V4_NESTED, "name": "Otra", "kind": {"type": "scene", "scene": other}},
        ]);
        let mut items: Vec<serde_json::Value> = transforms
            .iter()
            .map(|t| json!({"source": V4_IMAGE, "transform": t, "visible": true, "locked": false}))
            .collect();
        let boxed = json!({"x": 0, "y": 0, "width": 1920, "height": 1080, "rotation": 20,
            "crop": {"left": 5, "top": 0, "right": 0, "bottom": 0}, "bounds": "none"});
        for source in [V4_COLOR, V4_NESTED] {
            items.push(
                json!({"source": source, "transform": boxed, "visible": true,
                "locked": false}),
            );
        }
        json["scenes"]["scenes"][0]["items"] = json!(items);
        json["scenes"]["scenes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": other, "name": "Otra", "items": []}));
    })
}

fn shown(t: &rollive_scene::Transform, size: (u32, u32)) -> Vec<(f32, f32)> {
    let m = rollive_scene::item_matrix(t, size);
    let (w, h) = m.content;
    [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)]
        .iter()
        .map(|p| m.draw.apply(*p))
        .map(|(x, y)| ((x * 100.0).round() / 100.0, (y * 100.0).round() / 100.0))
        .collect()
}

#[test]
fn version_four_layouts_look_the_same_after_migrating_and_resolving() {
    use rollive_scene::{Bounds, SourceSize};
    use serde_json::json;

    let mut setup = migrated_v4(&[
        json!({"x": 0, "y": 0, "width": 1920, "height": 1080, "rotation": 0, "bounds": "fill",
            "crop": {"left": 0, "top": 0, "right": 0, "bottom": 0}, "cropInSourcePixels": true}),
        json!({"x": 100, "y": 50, "width": 400, "height": 200, "rotation": 0,
            "crop": {"left": 40, "top": 0, "right": 0, "bottom": 0}}),
        json!({"x": 100, "y": 100, "width": 200, "height": 100, "rotation": 90,
            "bounds": "stretch", "alignX": "start", "scaleX": 3,
            "crop": {"left": 0, "top": 0, "right": 0, "bottom": 0}, "cropInSourcePixels": true}),
        json!({"x": 10, "y": 20, "width": 0, "height": 0, "rotation": 90, "bounds": "none",
            "crop": {"left": 0, "top": 0, "right": 0, "bottom": 0}, "cropInSourcePixels": true}),
    ]);
    let source = setup.scenes.sources[0].id;
    let scene = setup.scenes.program;
    let items = setup.scenes.scene(scene).unwrap().items.clone();
    assert!(!items[0].transform.crop_to_bounds);
    assert!(items[1].transform.pending.is_some());
    assert!(items[3].transform.pending.is_some());
    let color = items[4].transform;
    assert_eq!((color.bounds, color.width), (Bounds::Stretch, 1920.0));
    assert_eq!(
        setup.scenes.sources[1].kind,
        SourceKind::Color {
            rgba: 255,
            width: 1920,
            height: 1080,
        }
    );
    let nested = items[5].transform;
    assert_eq!((nested.bounds, nested.rotation), (Bounds::Stretch, 0.0));
    assert_eq!(nested.crop, rollive_scene::Crop::default());
    let resolved = setup.scenes.resolve_legacy(&[SourceSize {
        source,
        width: 640,
        height: 480,
    }]);
    assert!(resolved);
    let items = &setup.scenes.scene(scene).unwrap().items;
    let at = |i: usize, size| shown(&items[i].transform, size);
    assert_eq!(
        at(0, (640, 480)),
        [
            (0.0, -180.0),
            (1920.0, -180.0),
            (0.0, 1260.0),
            (1920.0, 1260.0)
        ]
    );
    assert_eq!(
        at(1, (640, 480)),
        [(180.0, 50.0), (420.0, 50.0), (180.0, 250.0), (420.0, 250.0)]
    );
    assert_eq!(
        at(2, (640, 480)),
        [(250.0, 50.0), (250.0, 250.0), (150.0, 50.0), (150.0, 250.0)]
    );
    assert_eq!(
        at(3, (640, 480)),
        [(570.0, -60.0), (570.0, 580.0), (90.0, -60.0), (90.0, 580.0)]
    );
}

/// A version-5 setup with the saved video, stream and recording sections given.
fn migrated_v5(
    video: serde_json::Value,
    stream: serde_json::Value,
    recording: serde_json::Value,
) -> rollive_setup::Setup {
    import_old(5, |json| {
        json["video"] = video;
        json["stream"] = stream;
        json["recording"] = recording;
    })
}

#[test]
fn version_five_output_settings_keep_what_they_recorded() {
    use rollive_setup::{RecordingQuality, VideoEncoderSettings};
    use serde_json::json;

    let setup = migrated_v5(
        json!({"baseWidth": 1280, "baseHeight": 720, "outputWidth": 1280, "outputHeight": 720,
               "fps": 60}),
        json!({"videoKbps": 4500, "audioKbps": 128, "dropThresholdMs": 700,
               "pframeDropThresholdMs": 900}),
        json!({"folder": "", "videoKbps": 12000, "audioKbps": 192, "splitMinutes": 0,
               "splitMegabytes": 0, "iso": false, "replay": true, "replaySeconds": 30,
               "tracks": 1}),
    );
    assert_eq!(setup.video.frame_rate(), FrameRate::new(60, 1));
    assert_eq!(setup.video.base(), (1280, 720));
    assert_eq!(
        setup.stream.encoder,
        VideoEncoderSettings::with_bitrate(4500)
    );
    assert_eq!(setup.stream.audio_kbps, 128);
    assert_eq!(setup.recording.quality, RecordingQuality::Own);
    assert_eq!(setup.recording.encoder.bitrate_kbps(), Some(12_000));
    assert_eq!(setup.recording.audio_kbps, 192);
    assert!(setup.recording.replay.enabled);
    assert_eq!(setup.recording.replay.seconds, 30);
    assert_eq!(setup.recording.replay.megabytes, 512);
    assert_eq!(
        setup.recording.container,
        rollive_setup::RecordingContainer::default()
    );
}

#[test]
fn version_five_sections_without_the_old_fields_take_the_defaults() {
    use rollive_setup::{RecordingQuality, RecordingSettings, StreamSettings};
    use serde_json::json;

    let setup = migrated_v5(json!({}), json!({}), json!({"quality": "sameAsStream"}));
    assert_eq!(setup.video, VideoSettings::default());
    assert_eq!(setup.stream, StreamSettings::default());
    assert_eq!(setup.recording.quality, RecordingQuality::SameAsStream);
    assert_eq!(setup.recording.replay, RecordingSettings::default().replay);
}

#[test]
fn new_setups_start_from_the_reference_output_defaults() {
    use rollive_setup::{
        ColorFormat, ColorRange, ColorSpace, DEFAULT_FILENAME_FORMAT, DownscaleFilter,
        RecordingQuality,
    };

    let setup = Setup::new("Nuevo", SetupKind::Record, SCENE);
    assert_eq!(setup.video.frame_rate(), FrameRate::new(30, 1));
    assert_eq!(setup.video.scale_filter, DownscaleFilter::Bicubic);
    let color = setup.video.color;
    assert_eq!(
        (color.format, color.space, color.range),
        (ColorFormat::Nv12, ColorSpace::Bt709, ColorRange::Partial)
    );
    assert_eq!((color.sdr_white_nits, color.hdr_peak_nits), (300, 1000));
    assert!(!color.wide_canvas());
    let recording = &setup.recording;
    assert_eq!(recording.quality, RecordingQuality::SameAsStream);
    assert_eq!(recording.audio_kbps, 160);
    assert_eq!(recording.filename_format, DEFAULT_FILENAME_FORMAT);
    assert!(recording.allow_spaces);
    assert_eq!(recording.replay.seconds, 20);
    assert_eq!(recording.replay.megabytes, 512);
    assert_eq!(recording.replay.prefix, "Repetición");
    let stream = &setup.stream;
    assert_eq!(stream.encoder.bitrate_kbps(), Some(6000));
    assert_eq!(stream.audio_kbps, 160);
    assert!(stream.reconnect.enabled);
    assert_eq!(
        (stream.reconnect.retry_delay_s, stream.reconnect.max_retries),
        (2, 25)
    );
    assert!(!stream.delay.enabled && stream.delay.preserve);
    assert_eq!(stream.delay.seconds, 20);
    assert!(!stream.vod.enabled);
    assert_eq!(stream.vod.track, 2);
}

/// A version-6 setup whose program scene holds a source of each saved `kinds`.
fn migrated_v6(kinds: &[serde_json::Value]) -> Vec<rollive_scene::SourceKind> {
    let setup = import_old(6, |json| {
        json["scenes"]["sources"] = kinds
            .iter()
            .map(|kind| {
                serde_json::json!({"id": rollive_scene::SourceId::new(), "name": "f", "kind": kind})
            })
            .collect();
    });
    setup.scenes.sources.into_iter().map(|s| s.kind).collect()
}

#[test]
fn version_six_content_sources_keep_what_they_showed() {
    use rollive_scene::{
        BrowserInput, BrowserSettings, ImageSettings, MediaInput, MediaSettings, SlideshowSettings,
        SourceKind, TextFont, TextInput, TextSettings,
    };
    use serde_json::json;

    let kinds = migrated_v6(&[
        json!({"type": "media", "path": "/v.mp4", "looped": true}),
        json!({"type": "slideshow", "paths": ["/a.png", "/b.png"], "intervalMs": 5000}),
        json!({"type": "browser", "url": "https://x.y", "width": 1920, "height": 1080}),
        json!({"type": "text", "text": "Hola", "size": 64.0, "rgba": 0xff00_00ff_u32}),
        json!({"type": "image", "path": "/i.png"}),
    ]);
    assert_eq!(
        kinds[0],
        SourceKind::Media(MediaSettings {
            looped: true,
            ..MediaSettings::local("/v.mp4")
        })
    );
    assert_eq!(
        kinds[1],
        SourceKind::Slideshow(SlideshowSettings {
            files: vec!["/a.png".into(), "/b.png".into()],
            slide_time_ms: 5000,
            ..SlideshowSettings::default()
        })
    );
    assert_eq!(
        kinds[2],
        SourceKind::Browser(BrowserSettings {
            input: BrowserInput::Url {
                url: "https://x.y".into()
            },
            width: 1920,
            height: 1080,
            ..BrowserSettings::default()
        })
    );
    assert_eq!(
        kinds[3],
        SourceKind::Text(TextSettings {
            input: TextInput::Manual {
                text: "Hola".into()
            },
            font: TextFont {
                size: 64.0,
                ..TextFont::default()
            },
            color1: 0xff00_00ff,
            color2: 0xff00_00ff,
            ..TextSettings::default()
        })
    );
    assert_eq!(kinds[4], SourceKind::Image(ImageSettings::file("/i.png")));
    let MediaInput::LocalFile { path } = &MediaSettings::local("/v.mp4").input else {
        unreachable!();
    };
    assert_eq!(path, "/v.mp4");
}

#[test]
fn version_six_content_sources_missing_old_fields_take_the_defaults() {
    use rollive_scene::{MediaSettings, SlideshowSettings, SourceKind, TextSettings};
    use serde_json::json;

    let kinds = migrated_v6(&[
        json!({"type": "media", "looped": false}),
        json!({"type": "slideshow"}),
        json!({"type": "text"}),
    ]);
    assert_eq!(kinds[0], SourceKind::Media(MediaSettings::default()));
    assert_eq!(
        kinds[1],
        SourceKind::Slideshow(SlideshowSettings::default())
    );
    assert_eq!(kinds[2], SourceKind::Text(TextSettings::default()));
}

/// A version-7 setup saved with `transition`, `hotkeys` and the given sources in its program
/// scene, which also holds a second and a third scene.
fn migrated_v7(
    transition: serde_json::Value,
    hotkeys: serde_json::Value,
    sources: &[(&str, serde_json::Value)],
) -> Setup {
    import_old(7, |json| {
        let object = json.as_object_mut().unwrap();
        object.remove("transitions");
        object.insert("transition".into(), transition);
        object.insert("hotkeys".into(), hotkeys);
        let ids: Vec<rollive_scene::SourceId> = sources
            .iter()
            .map(|_| rollive_scene::SourceId::new())
            .collect();
        json["scenes"]["sources"] = sources
            .iter()
            .zip(&ids)
            .map(|((name, kind), id)| serde_json::json!({"id": id, "name": name, "kind": kind}))
            .collect();
        json["scenes"]["scenes"][0]["items"] = ids
            .iter()
            .map(|id| {
                let mut item = serde_json::to_value(rollive_scene::SceneItem::new(
                    *id,
                    rollive_scene::Transform::native(),
                ))
                .unwrap();
                item["showTransition"] = serde_json::json!({"kind": "fade", "durationMs": 500});
                item
            })
            .collect();
        for name in ["Dos", "Tres"] {
            let scene = rollive_scene::Scene::new(name, rollive_scene::SceneKind::Scene);
            json["scenes"]["scenes"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::to_value(scene).unwrap());
        }
    })
}

#[test]
fn version_seven_transitions_keep_the_one_in_use() {
    use rollive_scene::{StingerSettings, TransitionKind, TransitionPoint};
    use serde_json::json;

    let stinger = migrated_v7(
        json!({"kind": "stinger", "durationMs": 700, "stinger": {"path": "/s.webm", "cutMs": 800}}),
        json!([]),
        &[],
    );
    let t = &stinger.transitions;
    assert_eq!(t.list.len(), 3);
    assert_eq!(t.duration_ms, 700);
    assert_eq!(
        t.current().kind,
        TransitionKind::Stinger(StingerSettings {
            path: "/s.webm".into(),
            point: TransitionPoint::Ms(800),
            ..StingerSettings::default()
        })
    );
    assert!(
        t.built_in(&TransitionKind::Move(MoveSettings::default()))
            .is_some()
    );
    assert!(t.built_in(&TransitionKind::Fade).is_some());
    assert!(
        !t.list
            .iter()
            .any(|transition| transition.kind == TransitionKind::Cut)
    );
    let cut = migrated_v7(json!({"kind": "cut", "durationMs": 5}), json!([]), &[]);
    assert_eq!(cut.transitions.current().kind, TransitionKind::Cut);
    assert_eq!(cut.transitions.duration_ms, 50);
    let fade = migrated_v7(json!(null), json!([]), &[]);
    assert_eq!(fade.transitions.current().kind, TransitionKind::Fade);
    assert_eq!(fade.transitions.quick.len(), 3);
    let empty_stinger = migrated_v7(json!({"kind": "stinger", "stinger": null}), json!([]), &[]);
    assert_eq!(
        empty_stinger.transitions.current().kind,
        TransitionKind::Fade
    );
}

#[test]
fn version_seven_item_transitions_and_hotkeys_map_to_the_new_model() {
    use rollive_scene::TransitionKind;
    use rollive_setup::{FrontendAction, HotkeyTarget, ItemHotkey, KeyCombo, SourceHotkey};
    use serde_json::json;

    let mic = json!({"type": "audioInput", "deviceId": "", "downmix": false, "channelMap": []});
    let camera = json!({"type": "camera", "deviceId": ""});
    let media = json!({"type": "media", "input": {"type": "localFile", "path": ""}});
    let hotkeys = json!([
        {"action": "toggleRecording", "keys": "CmdOrCtrl+Shift+R"},
        {"action": "scenePreview", "keys": "CmdOrCtrl"},
        {"action": "toggleMicMute", "keys": "Alt+M"},
        {"action": "pushToTalk", "keys": "F13"},
        {"action": "toggleCamera", "keys": "Alt+C"},
        {"action": "addMarker", "keys": "M"},
        {"action": "transition", "keys": "Space"},
        {"action": "transition", "keys": "Enter"},
        {"action": "mediaPlay", "keys": ""},
        {"action": "saveReplay", "keys": "F9"},
    ]);
    let setup = migrated_v7(
        json!({"kind": "fade", "durationMs": 300}),
        hotkeys,
        &[("Micro", mic), ("Cámara", camera), ("Vídeo", media)],
    );
    let program = &setup.scenes.scenes[0];
    assert_eq!(
        program.items[0].show_transition.as_ref().unwrap().kind,
        TransitionKind::Fade
    );
    let keys = |target: HotkeyTarget| {
        setup
            .hotkeys
            .iter()
            .find(|h| h.target == target)
            .map_or_else(Vec::new, |h| h.bindings.clone())
    };
    let combo = |k: &str| vec![KeyCombo::new(k)];
    let front = |action| HotkeyTarget::Frontend { action };
    assert_eq!(
        keys(front(FrontendAction::StartRecording)),
        combo("CmdOrCtrl+Shift+R")
    );
    assert_eq!(
        keys(front(FrontendAction::StopRecording)),
        combo("CmdOrCtrl+Shift+R")
    );
    assert_eq!(keys(front(FrontendAction::AddChapterMarker)), combo("M"));
    assert_eq!(keys(front(FrontendAction::SaveReplay)), combo("F9"));
    assert_eq!(
        keys(front(FrontendAction::Transition)),
        [KeyCombo::new("Space"), KeyCombo::new("Enter")]
    );
    let third = setup.scenes.scenes[2].id;
    assert_eq!(
        keys(HotkeyTarget::Scene { scene: third }),
        combo("CmdOrCtrl+3")
    );
    let mic = setup.scenes.sources[0].id;
    for action in [SourceHotkey::Mute, SourceHotkey::Unmute] {
        assert_eq!(
            keys(HotkeyTarget::Source {
                source: mic,
                action
            }),
            combo("Alt+M")
        );
    }
    let talk = HotkeyTarget::Source {
        source: mic,
        action: SourceHotkey::PushToTalk,
    };
    assert_eq!(keys(talk), combo("F13"));
    let item = program.items[1].id;
    for action in [ItemHotkey::Show, ItemHotkey::Hide] {
        let target = HotkeyTarget::Item {
            scene: program.id,
            item,
            action,
        };
        assert_eq!(keys(target), combo("Alt+C"));
    }
    assert_eq!(setup.hotkeys.len(), 13);
}

#[test]
fn custom_destinations_take_their_protocol_from_the_server_scheme() {
    use rollive_setup::StreamProtocol;
    use serde_json::json;

    let setup = import_old(8, |json| {
        json["destinations"] = json!([
            {"id": "00000000-0000-0000-0000-000000000001", "platform": "custom", "name": "S",
             "server": "srt://203.0.113.10:9000", "enabled": true},
            {"id": "00000000-0000-0000-0000-000000000002", "platform": "custom", "name": "W",
             "server": "https://whip.example.com", "enabled": true},
            {"id": "00000000-0000-0000-0000-000000000003", "platform": "twitch", "name": "T",
             "enabled": true}
        ]);
    });
    let protocols: Vec<_> = setup
        .imported_destinations
        .iter()
        .map(|d| d.protocol)
        .collect();
    assert_eq!(
        protocols,
        [
            StreamProtocol::Srt,
            StreamProtocol::Whip,
            StreamProtocol::Rtmp
        ]
    );
    assert_eq!(setup.imported_destinations[0].srt.latency_ms, 120);
}

#[test]
fn version_eleven_frame_rate_parts_become_one_fraction() {
    let setup = import_old(11, |json| {
        let video = json["video"].as_object_mut().unwrap();
        video.remove("frameRate");
        video.insert("fpsNum".into(), 30_000.into());
        video.insert("fpsDen".into(), 1001.into());
    });
    assert_eq!(setup.video.frame_rate, FrameRate::new(30_000, 1001));
    let without_den = import_old(11, |json| {
        let video = json["video"].as_object_mut().unwrap();
        video.remove("frameRate");
        video.insert("fpsNum".into(), 50.into());
    });
    assert_eq!(without_den.video.frame_rate, FrameRate::new(50, 1));
}

#[test]
fn version_twelve_setups_load_unchanged() {
    let setup = import_old(12, |_| {});
    assert_eq!(setup.transitions.list.len(), 2);
}

#[test]
fn version_thirteen_streams_keep_a_fixed_bitrate() {
    assert_eq!(Setup::new("Nuevo", SetupKind::Stream, SCENE).version, 15);
    let setup = import_old(13, |json| {
        json["stream"]
            .as_object_mut()
            .unwrap()
            .remove("dynamicBitrate");
    });
    assert!(!setup.stream.dynamic_bitrate);
}

#[test]
fn a_summary_counts_the_scenes_of_the_main_canvas() {
    let mut setup = Setup::new("Podcast", SetupKind::Stream, SCENE);
    assert!(!SetupSummary::from(&setup).vertical);
    setup.scenes.create_vertical((1920, 1080), &[]).unwrap();
    let summary = SetupSummary::from(&setup);
    assert_eq!((summary.scenes, summary.vertical), (1, true));
}

#[test]
fn canvas_sized_boxes_stop_cutting_their_source_and_smaller_ones_keep_their_cut() {
    use serde_json::json;

    let item = |width: u16, height: u16| {
        let mut transform = rollive_scene::Transform::fill(width.into(), height.into());
        transform.bounds = rollive_scene::Bounds::Fill;
        transform.crop_to_bounds = true;
        transform.crop.left = 7.0;
        json!({"source": V4_IMAGE, "visible": true, "locked": false, "transform": transform})
    };
    let setup = import_old(14, |json| {
        json["scenes"]["sources"] = json!([
            {"id": V4_IMAGE, "name": "Foto", "kind": {"type": "image", "path": "a.png"}},
        ]);
        json["scenes"]["scenes"][0]["items"] = json!([item(1920, 1080), item(640, 360)]);
        json["scenes"]["scenes"]
            .as_array_mut()
            .unwrap()
            .push(json!({
            "id": "00000000-0000-0000-0000-0000000000fe", "name": "9:16", "kind": "vertical",
            "items": [item(1080, 1920), item(1080, 960)]}));
        json["scenes"]["vertical"] = json!({"width": 1080, "height": 1920,
            "program": "00000000-0000-0000-0000-0000000000fe",
            "preview": "00000000-0000-0000-0000-0000000000fe", "linked": true});
    });
    for scene in &setup.scenes.scenes {
        let cuts: Vec<bool> = scene
            .items
            .iter()
            .map(|i| i.transform.crop_to_bounds)
            .collect();
        assert_eq!(cuts, [false, true], "{}", scene.name);
        assert!(
            scene
                .items
                .iter()
                .all(|i| (i.transform.crop.left - 7.0).abs() < f32::EPSILON),
            "a crop the user set stays"
        );
    }
}
