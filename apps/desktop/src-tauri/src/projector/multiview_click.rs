use rollive_scene::SceneCommand;
use rollive_setup::Setup;

use super::multiview_hit::multiview_hit;
use super::multiview_look::MultiviewLook;

/// What a click at `point` on a multiview window of `size` does, when clicking switches: a
/// click selects the scene as the scene list does, a double click in studio mode takes it.
pub fn multiview_click(
    setup: &Setup,
    look: &MultiviewLook,
    size: (u32, u32),
    point: (f32, f32),
    double: bool,
) -> Option<SceneCommand> {
    if !look.prefs.click_to_switch {
        return None;
    }
    let scene = multiview_hit(setup, look.prefs.layout, size, point)?;
    let scenes = &setup.scenes;
    match (double, look.studio_mode) {
        (true, true) => (scenes.program != scene).then_some(SceneCommand::Take { scene }),
        (true, false) => None,
        (false, true) => (scenes.preview != Some(scene))
            .then_some(SceneCommand::SetPreview { scene: Some(scene) }),
        (false, false) => (scenes.program != scene).then_some(SceneCommand::SetProgram { scene }),
    }
}
