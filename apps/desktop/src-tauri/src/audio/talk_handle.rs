use crate::shared::lock;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rollive_scene::SourceId;
use rollive_setup::{PushKey, SourceAudio};

use super::push::Push;

#[derive(Debug, Default)]
struct Keys {
    /// Held keys; `None` is the key shared by every source.
    held: HashMap<(Push, Option<SourceId>), bool>,
    /// When each source's push effect ends after its key was let go.
    until: HashMap<(Push, SourceId), Instant>,
}

/// Push-to-talk and push-to-mute key state, shared by the hotkey command and the audio engine.
#[derive(Debug, Clone, Default)]
pub struct TalkHandle(Arc<Mutex<Keys>>);

impl TalkHandle {
    pub fn set(&self, push: Push, source: Option<SourceId>, held: bool) {
        lock(&self.0).held.insert((push, source), held);
    }

    /// Whether the source's push keys silence it at `now`: push-to-mute while held or within its
    /// delay, push-to-talk unless held or within its delay.
    pub fn silenced(&self, source: SourceId, audio: &SourceAudio, now: Instant) -> bool {
        let mut keys = lock(&self.0);
        let mut active = |push: Push, setting: PushKey| {
            let held = [Some(source), None]
                .iter()
                .any(|key| keys.held.get(&(push, *key)).copied().unwrap_or(false));
            if held {
                let delay = Duration::from_millis(u64::from(setting.delay_ms));
                keys.until.insert((push, source), now + delay);
            }
            held || keys
                .until
                .get(&(push, source))
                .is_some_and(|until| now < *until)
        };
        let muting = audio.push_to_mute.enabled && active(Push::Mute, audio.push_to_mute);
        let talking = !audio.push_to_talk.enabled || active(Push::Talk, audio.push_to_talk);
        muting || !talking
    }
}
