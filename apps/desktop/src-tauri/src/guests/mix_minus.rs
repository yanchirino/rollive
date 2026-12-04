use rollive_scene::SourceId;
use rollive_setup::Setup;
use uuid::Uuid;

use crate::audio::bus;

/// What `guest` hears: the program, minus their own sources when mix-minus is on.
pub fn mix_for(
    guest: Uuid,
    mix_minus: bool,
    processed: &[(SourceId, Vec<f32>)],
    guest_sources: &[(SourceId, Uuid)],
    setup: &Setup,
) -> Vec<f32> {
    let own = |id: SourceId| guest_sources.iter().any(|(s, g)| *s == id && *g == guest);
    bus(processed, |id| {
        setup.audio.source(id).monitoring.in_output() && !(mix_minus && own(id))
    })
}
