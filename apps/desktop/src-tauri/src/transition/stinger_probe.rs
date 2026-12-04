use std::path::Path;

use rollive_content::VideoClip;
use rollive_scene::{TransitionId, TransitionKind};
use rollive_setup::Transitions;

/// Stingers whose clip, or separate matte, is missing or cannot be read.
pub fn unreadable_stingers(transitions: &Transitions) -> Vec<TransitionId> {
    let readable = |path: &str| VideoClip::open(Path::new(path)).is_ok();
    transitions
        .list
        .iter()
        .filter(|t| match &t.kind {
            TransitionKind::Stinger(settings) => {
                !readable(&settings.path) || settings.separate_matte().is_some_and(|m| !readable(m))
            }
            _ => false,
        })
        .map(|t| t.id)
        .collect()
}
