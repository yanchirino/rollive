use serde_json::Value;

use super::walkers::sources;

/// macOS has no game capture: saved game sources become window captures of the same window.
pub fn game_capture_to_window(value: &mut Value) {
    if !cfg!(target_os = "macos") {
        return;
    }
    for kind in sources(value) {
        if kind.get("type").and_then(Value::as_str) == Some("game") {
            kind["type"] = "window".into();
        }
    }
}
