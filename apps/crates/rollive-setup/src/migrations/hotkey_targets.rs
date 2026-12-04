use rollive_scene::{SceneId, SceneItemId, SourceId};
use serde_json::Value;

use super::walkers::parse;
use crate::frontend_action::FrontendAction;
use crate::hotkey::Hotkey;
use crate::hotkey_target::HotkeyTarget;
use crate::item_hotkey::ItemHotkey;
use crate::key_combo::KeyCombo;
use crate::source_hotkey::SourceHotkey;

const SCENE_SHORTCUTS: usize = 9;

pub fn hotkey_targets(value: &mut Value) {
    let Some(old) = value.get("hotkeys").and_then(Value::as_array).cloned() else {
        return;
    };
    let sources: Vec<(SourceId, String)> = value
        .pointer("/scenes/sources")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| {
            let kind = s.pointer("/kind/type").and_then(Value::as_str)?;
            Some((parse(s.get("id"))?, kind.to_owned()))
        })
        .collect();
    let scenes: Vec<SceneId> = value
        .pointer("/scenes/scenes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|s| s.get("kind").and_then(Value::as_str).unwrap_or("scene") == "scene")
        .filter_map(|s| parse(s.get("id")))
        .collect();
    let camera = first_camera_item(value, &sources);
    let mics: Vec<SourceId> = sources
        .iter()
        .filter(|(_, kind)| kind == "audioInput")
        .map(|(s, _)| *s)
        .collect();
    let mut hotkeys: Vec<Hotkey> = old.iter().filter_map(|entry| parse(Some(entry))).collect();
    for entry in &old {
        let keys = entry.get("keys").and_then(Value::as_str).unwrap_or("");
        let action = entry.get("action").and_then(Value::as_str).unwrap_or("");
        let source: Option<SourceId> = parse(entry.get("source"));
        if keys.is_empty() {
            continue;
        }
        let targets = if action == "scenePreview" {
            for (n, scene) in scenes.iter().take(SCENE_SHORTCUTS).enumerate() {
                let combo = format!("{keys}+{}", n + 1);
                bind(&mut hotkeys, HotkeyTarget::Scene { scene: *scene }, &combo);
            }
            Vec::new()
        } else {
            legacy_targets(action, source, &mics, camera)
        };
        for target in targets {
            bind(&mut hotkeys, target, keys);
        }
    }
    if let Ok(list) = serde_json::to_value(hotkeys) {
        value["hotkeys"] = list;
    }
}

fn bind(hotkeys: &mut Vec<Hotkey>, target: HotkeyTarget, keys: &str) {
    let combo = KeyCombo::new(keys);
    match hotkeys.iter_mut().find(|h| h.target == target) {
        Some(hotkey) if !hotkey.bindings.contains(&combo) => hotkey.bindings.push(combo),
        Some(_) => {}
        None => hotkeys.push(Hotkey::new(target, keys)),
    }
}

fn legacy_targets(
    action: &str,
    source: Option<SourceId>,
    mics: &[SourceId],
    camera: Option<(SceneId, SceneItemId)>,
) -> Vec<HotkeyTarget> {
    let frontend = |action: FrontendAction| {
        std::iter::once(action)
            .chain(action.pair())
            .map(|action| HotkeyTarget::Frontend { action })
            .collect()
    };
    let on = |sources: &[SourceId], hotkeys: &[SourceHotkey]| {
        sources
            .iter()
            .flat_map(|source| {
                hotkeys.iter().map(|action| HotkeyTarget::Source {
                    source: *source,
                    action: *action,
                })
            })
            .collect()
    };
    let own = source.map_or_else(Vec::new, |s| vec![s]);
    let media = |hotkey: SourceHotkey| on(&own, &[hotkey]);
    match action {
        "toggleStream" => frontend(FrontendAction::StartStreaming),
        "toggleRecording" => frontend(FrontendAction::StartRecording),
        "pauseRecording" => frontend(FrontendAction::PauseRecording),
        "splitRecording" => frontend(FrontendAction::SplitFile),
        "addMarker" => frontend(FrontendAction::AddChapterMarker),
        "saveReplay" => frontend(FrontendAction::SaveReplay),
        "transition" => frontend(FrontendAction::Transition),
        "toggleStudioMode" => frontend(FrontendAction::EnableStudioMode),
        "toggleMicMute" => on(
            &mics[..mics.len().min(1)],
            &[SourceHotkey::Mute, SourceHotkey::Unmute],
        ),
        "pushToTalk" | "pushToMute" => {
            let hotkey = if action == "pushToTalk" {
                SourceHotkey::PushToTalk
            } else {
                SourceHotkey::PushToMute
            };
            on(if own.is_empty() { mics } else { &own }, &[hotkey])
        }
        "toggleCamera" => camera
            .into_iter()
            .flat_map(|(scene, item)| {
                [ItemHotkey::Show, ItemHotkey::Hide].map(|action| HotkeyTarget::Item {
                    scene,
                    item,
                    action,
                })
            })
            .collect(),
        "mediaPlay" => media(SourceHotkey::MediaPlay),
        "mediaPause" => media(SourceHotkey::MediaPause),
        "mediaPlayPause" => media(SourceHotkey::MediaPlayPause),
        "mediaRestart" => media(SourceHotkey::MediaRestart),
        "mediaStop" => media(SourceHotkey::MediaStop),
        "slideNext" => media(SourceHotkey::SlideNext),
        "slidePrevious" => media(SourceHotkey::SlidePrevious),
        _ => Vec::new(),
    }
}

/// The camera item the old shortcut toggled: the first one in the scene on air.
fn first_camera_item(
    value: &Value,
    sources: &[(SourceId, String)],
) -> Option<(SceneId, SceneItemId)> {
    let program: SceneId = parse(value.pointer("/scenes/program"))?;
    let scene = value
        .pointer("/scenes/scenes")?
        .as_array()?
        .iter()
        .find(|s| parse(s.get("id")) == Some(program))?;
    let item = scene.get("items")?.as_array()?.iter().find(|item| {
        let source: Option<SourceId> = parse(item.get("source"));
        sources
            .iter()
            .any(|(s, kind)| Some(*s) == source && kind == "camera")
    })?;
    Some((program, parse(item.get("id"))?))
}
