use rollive_scene::{StingerSettings, TransitionKind, TransitionPoint};
use serde_json::{Value, json};

use super::hotkey_targets::hotkey_targets;
use super::walkers::scene_items;
use crate::transitions::Transitions;

/// Transitions became a named list, item transitions carry each kind's settings and hotkeys
/// became targets with several combinations. The old transition is kept as the current one
/// (a stinger with its cut point), each old action maps to its pair or target, and the scene
/// shortcut's modifiers plus 1–9 become each of the first nine scenes' own shortcut.
pub fn studio_workflow(value: &mut Value) {
    transition_list(value);
    item_transition_kinds(value);
    hotkey_targets(value);
}

fn transition_list(value: &mut Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    if object.contains_key("transitions") && !object.contains_key("transition") {
        return;
    }
    let old = object.remove("transition").unwrap_or(Value::Null);
    let mut transitions = Transitions::default();
    let kind = old.get("kind").and_then(Value::as_str).unwrap_or("fade");
    transitions.duration_ms = old
        .get("durationMs")
        .and_then(Value::as_u64)
        .map_or(transitions.duration_ms, |ms| {
            u32::try_from(ms).unwrap_or(u32::MAX)
        });
    let cut = (kind == "cut")
        .then(|| transitions.add("", TransitionKind::Cut).ok())
        .flatten();
    let stinger = old.get("stinger").filter(|s| s.is_object()).and_then(|s| {
        let path = s.get("path").and_then(Value::as_str)?.to_owned();
        let cut_ms = s.get("cutMs").and_then(Value::as_u64).unwrap_or(0);
        let settings = StingerSettings {
            path,
            point: TransitionPoint::Ms(u32::try_from(cut_ms).unwrap_or(u32::MAX)),
            ..StingerSettings::default()
        };
        transitions.add("", TransitionKind::Stinger(settings)).ok()
    });
    let current = match kind {
        "cut" => cut,
        "stinger" => stinger,
        _ => None,
    };
    if let Some(id) = current {
        transitions.current = id;
    }
    if let Ok(list) = serde_json::to_value(transitions) {
        object.insert("transitions".into(), list);
    }
}

fn item_transition_kinds(value: &mut Value) {
    for item in scene_items(value) {
        for phase in ["showTransition", "hideTransition"] {
            if let Some(kind) = item.get_mut(phase).and_then(|t| t.get_mut("kind"))
                && let Some(name) = kind.as_str()
            {
                *kind = json!({ "type": name });
            }
        }
    }
}
