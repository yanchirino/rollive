use std::collections::HashSet;

use rollive_scene::{Activity, SceneCollection, SourceId};

use super::frame_plan::FramePlan;

/// Sources a view shows or a canvas draws this frame, through nested scenes, transitions and
/// fades too; only these get their pictures uploaded and filtered.
#[derive(Debug, Clone, Default)]
pub struct VisibleSources {
    activity: Activity,
    drawn: HashSet<SourceId>,
}

impl VisibleSources {
    pub fn new(scenes: &SceneCollection, frame: &FramePlan) -> Self {
        let drawn = frame
            .canvases
            .iter()
            .flat_map(|(_, draws)| draws)
            .chain(frame.nested.iter().flat_map(|(_, draws)| draws))
            .map(|draw| draw.source)
            .collect();
        Self {
            activity: Activity::of(scenes),
            drawn,
        }
    }

    pub fn contains(&self, source: SourceId) -> bool {
        self.activity.is_showing(source) || self.drawn.contains(&source)
    }
}
