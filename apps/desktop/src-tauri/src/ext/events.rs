use rollive_ext::ExtEvent;
use rollive_remote::RemoteState;

/// The events a state change implies, in the order scripts should see them.
pub fn events_between(old: &RemoteState, new: &RemoteState) -> Vec<ExtEvent> {
    let mut events = Vec::new();
    if let Some(scene) = new.program.filter(|p| old.program != Some(*p)) {
        let name = new
            .scenes
            .iter()
            .find(|s| s.id == scene)
            .map_or_else(String::new, |s| s.name.clone());
        events.push(ExtEvent::SceneChanged { scene, name });
    }
    match (old.recording, new.recording) {
        (false, true) => events.push(ExtEvent::RecordingStarted),
        (true, false) => events.push(ExtEvent::RecordingStopped),
        _ => {}
    }
    match (old.streaming, new.streaming) {
        (false, true) => events.push(ExtEvent::StreamingStarted),
        (true, false) => events.push(ExtEvent::StreamingStopped),
        _ => {}
    }
    events
}
