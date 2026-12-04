use rollive_setup::{AppPrefs, MultiviewPrefs};

/// What a multiview draws besides its cells: the user's options and the mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MultiviewLook {
    pub prefs: MultiviewPrefs,
    pub studio_mode: bool,
}

impl From<&AppPrefs> for MultiviewLook {
    fn from(prefs: &AppPrefs) -> Self {
        Self {
            prefs: prefs.multiview,
            studio_mode: prefs.studio_mode,
        }
    }
}
