use std::sync::Arc;

use rollive_desktop::ext::{ExtHub, events_between};
use rollive_ext::ExtEvent;
use rollive_remote::Handler;
use rollive_remote::{RemoteScene, RemoteState};
use rollive_scene::SceneId;

#[test]
fn state_changes_become_script_events() {
    let scene = SceneId::new();
    let old = RemoteState::default();
    let new = RemoteState {
        scenes: vec![RemoteScene {
            id: scene,
            name: "Intro".into(),
        }],
        program: Some(scene),
        recording: true,
        streaming: true,
        ..RemoteState::default()
    };
    assert_eq!(
        events_between(&old, &new),
        [
            ExtEvent::SceneChanged {
                scene,
                name: "Intro".into()
            },
            ExtEvent::RecordingStarted,
            ExtEvent::StreamingStarted,
        ]
    );
    let gone = RemoteState {
        program: Some(SceneId::new()),
        ..RemoteState::default()
    };
    assert_eq!(
        events_between(&new, &gone),
        [
            ExtEvent::SceneChanged {
                scene: gone.program.unwrap(),
                name: String::new()
            },
            ExtEvent::RecordingStopped,
            ExtEvent::StreamingStopped,
        ]
    );
    assert_eq!(events_between(&new, &new).len(), 0);
}

#[test]
fn hub_creates_its_folder_and_reloads_scripts() {
    let dir = tempfile::tempdir().unwrap();
    let plugins = dir.path().join("plugins");
    let hub = ExtHub::new(&plugins).unwrap();
    assert!(plugins.exists());
    assert_eq!(hub.dir(), plugins);
    std::fs::write(
        plugins.join("noop.wasm"),
        r#"(module (memory (export "memory") 1)
             (func (export "alloc") (param i32) (result i32) i32.const 0)
             (func (export "on_event") (param i32 i32)))"#,
    )
    .unwrap();
    let requester: Handler = Arc::new(|_| Ok(()));
    assert_eq!(hub.reload(&requester).unwrap(), ["noop"]);
    assert_eq!(hub.names(), ["noop"]);
    hub.dispatch(&[ExtEvent::RecordingStarted]);
}

#[test]
fn the_catalog_lists_installs_and_filters_disabled_extensions() {
    use rollive_desktop::ext::ExtCatalog;

    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extensions");
    let dir = tempfile::tempdir().unwrap();
    let catalog = ExtCatalog::open(dir.path()).unwrap();
    assert_eq!(catalog.manifests().len(), 0);
    let gradient = catalog
        .install(&examples.join("gradient/gradient.wat"))
        .unwrap();
    catalog
        .install(&examples.join("invert/invert.wat"))
        .unwrap();
    assert_eq!(catalog.manifests().len(), 2);
    let enabled = catalog.clone().enabled(std::slice::from_ref(&gradient.id));
    assert_eq!(enabled.keys().collect::<Vec<_>>(), ["rollive.invert"]);
    catalog.remove("rollive.invert").unwrap();
    assert!(catalog.remove("rollive.invert").is_err());
    assert!(catalog.enabled(&[]).contains_key(&gradient.id));
}
