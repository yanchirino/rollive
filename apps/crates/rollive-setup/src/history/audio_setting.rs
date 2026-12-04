/// The mixer setting one audio step changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioSetting {
    Volume,
    Muted,
    Mono,
    Balance,
    SyncOffset,
    Monitoring,
    Tracks,
    PushToTalk,
    PushToMute,
    /// More than one at once.
    Several,
}

impl AudioSetting {
    /// Sliders and number fields send a stream of values while dragged.
    pub fn repeatable(self) -> bool {
        matches!(
            self,
            Self::Volume | Self::Balance | Self::SyncOffset | Self::PushToTalk | Self::PushToMute
        )
    }
}
