use std::borrow::Cow;

use rollive_scene::{Monitoring, SourceId};
use rollive_setup::{Setup, SourceAudio};

/// The setup with the stinger heard as a source of its own, monitored as it asks.
pub fn with_stinger(setup: &Setup, stinger: Option<(SourceId, Monitoring)>) -> Cow<'_, Setup> {
    let Some((id, monitoring)) = stinger else {
        return Cow::Borrowed(setup);
    };
    let mut setup = setup.clone();
    setup.audio.sources.insert(
        id,
        SourceAudio {
            monitoring,
            ..SourceAudio::default()
        },
    );
    Cow::Owned(setup)
}
