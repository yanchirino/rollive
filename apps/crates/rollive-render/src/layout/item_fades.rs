use std::collections::HashMap;
use std::time::Duration;

use rollive_scene::{SceneCollection, SceneItem, SceneItemId, TransitionKind};

#[derive(Debug, Clone, Copy)]
struct Fade {
    visible: bool,
    since: Duration,
    length: Duration,
}

/// Plays each item's show and hide transitions: remembers when its visibility last changed so
/// an item fades in, or keeps drawing while it fades out. Only fades animate; the others cut.
#[derive(Debug, Clone, Default)]
pub struct ItemFades {
    fades: HashMap<SceneItemId, Fade>,
    now: Duration,
}

impl ItemFades {
    /// Notes visibility changes at clock time `now`; items seen for the first time start settled.
    pub fn update(&mut self, collection: &SceneCollection, now: Duration) {
        self.now = now;
        let scenes = collection
            .scenes
            .iter()
            .filter(|s| collection.program_snapshot.is_none() || s.id != collection.program)
            .chain(&collection.program_snapshot);
        let mut seen = Vec::new();
        for item in scenes.flat_map(|s| &s.items) {
            seen.push(item.id);
            let length = transition_length(item);
            self.fades
                .entry(item.id)
                .and_modify(|fade| {
                    if fade.visible != item.visible {
                        *fade = Fade {
                            visible: item.visible,
                            since: now,
                            length,
                        };
                    }
                })
                .or_insert(Fade {
                    visible: item.visible,
                    since: now,
                    length: Duration::ZERO,
                });
        }
        self.fades.retain(|id, _| seen.contains(id));
    }

    /// How opaque `item` is drawn now; `None` when it is hidden and done fading.
    pub fn opacity(&self, item: &SceneItem) -> Option<f32> {
        let Some(fade) = self
            .fades
            .get(&item.id)
            .filter(|f| f.visible == item.visible)
        else {
            return item.visible.then_some(1.0);
        };
        let elapsed = self.now.saturating_sub(fade.since);
        let progress = if fade.length.is_zero() || elapsed >= fade.length {
            1.0
        } else {
            elapsed.as_secs_f32() / fade.length.as_secs_f32()
        };
        match (item.visible, progress < 1.0) {
            (true, _) => Some(progress),
            (false, true) => Some(1.0 - progress),
            (false, false) => None,
        }
    }
}

fn transition_length(item: &SceneItem) -> Duration {
    let transition = if item.visible {
        &item.show_transition
    } else {
        &item.hide_transition
    };
    match transition {
        Some(t) if t.kind == TransitionKind::Fade => {
            Duration::from_millis(u64::from(t.duration_ms))
        }
        _ => Duration::ZERO,
    }
}
