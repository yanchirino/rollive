use std::sync::{Arc, Mutex};

use rollive_ext::{ExtEvent, Extensions};
use rollive_remote::Handler;
use rollive_remote::RemoteAction;
use rollive_scene::SceneId;

/// Logs every event and asks for a transition; `alloc` hands out a fixed buffer.
const SCRIPT: &str = r#"
(module
  (import "rollive" "log" (func $log (param i32 i32)))
  (import "rollive" "request" (func $request (param i32 i32) (result i32)))
  (memory (export "memory") 1)
  (data (i32.const 0) "{\"type\":\"transition\"}")
  (func (export "alloc") (param i32) (result i32) i32.const 1024)
  (func (export "on_event") (param $ptr i32) (param $len i32)
    (call $log (local.get $ptr) (local.get $len))
    (drop (call $request (i32.const 0) (i32.const 21)))))
"#;

const SPINNER: &str = r#"
(module
  (memory (export "memory") 1)
  (func (export "alloc") (param i32) (result i32) i32.const 0)
  (func (export "on_event") (param i32 i32) (loop br 0)))
"#;

#[test]
fn scripts_receive_events_and_request_actions() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a-auto.wasm"), SCRIPT).unwrap();
    std::fs::write(dir.path().join("b-spin.wasm"), SPINNER).unwrap();
    std::fs::write(dir.path().join("c-broken.wasm"), "(module").unwrap();
    std::fs::write(dir.path().join("notes.txt"), "ignored").unwrap();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&asked);
    let requester: Handler = Arc::new(move |action| {
        log.lock().unwrap().push(action);
        Ok(())
    });
    let mut extensions = Extensions::new().unwrap();
    extensions.load_dir(dir.path(), &requester).unwrap();
    assert_eq!(extensions.names(), ["a-auto", "b-spin"]);
    let event = ExtEvent::SceneChanged {
        scene: SceneId::new(),
        name: "Intro".into(),
    };
    extensions.dispatch(&event);
    extensions.dispatch(&ExtEvent::RecordingStarted);
    assert_eq!(
        *asked.lock().unwrap(),
        [RemoteAction::Transition, RemoteAction::Transition]
    );
    extensions
        .load_dir(&dir.path().join("missing"), &requester)
        .unwrap();
    assert_eq!(extensions.names().len(), 0);
    assert!(format!("{extensions:?}").contains("Extensions"));
}
