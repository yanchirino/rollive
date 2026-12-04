use rollive_scene::SourceKind;
use rollive_setup::{AppPrefs, PushKey, PushToTalk, SetupStore, adopt_destinations};

use super::error::Result;

/// Destinations that saved setups still carry themselves join the app-wide list; tells whether
/// the list changed.
pub(super) fn adopt_saved_destinations(store: &SetupStore, prefs: &mut AppPrefs) -> Result<bool> {
    let mut changed = false;
    for summary in store.summaries()? {
        let mut setup = store.load(&summary.name)?;
        if adopt_destinations(&mut prefs.destinations, &mut setup) {
            store.save(&setup)?;
            changed = true;
        }
    }
    Ok(changed)
}

/// An older app-wide push-to-talk becomes each microphone's own, in every saved setup.
pub(super) fn move_push_to_talk(store: &SetupStore, legacy: PushToTalk) -> Result<()> {
    if !legacy.enabled {
        return Ok(());
    }
    let push = PushKey {
        enabled: true,
        delay_ms: legacy.release_ms,
    };
    for summary in store.summaries()? {
        let mut setup = store.load(&summary.name)?;
        let mics: Vec<_> = setup
            .scenes
            .sources
            .iter()
            .filter(|s| matches!(s.kind, SourceKind::AudioInput { .. }))
            .map(|s| s.id)
            .collect();
        for id in mics {
            setup.audio.sources.entry(id).or_default().push_to_talk = push;
        }
        store.save(&setup)?;
    }
    Ok(())
}
