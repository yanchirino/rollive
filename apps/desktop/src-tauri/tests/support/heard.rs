use rollive_scene::SourceId;
use rollive_setup::Setup;

/// Sources the program plays sound from.
pub fn heard(setup: &Setup) -> Vec<SourceId> {
    rollive_desktop::audio::on_air(setup, None)
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}
