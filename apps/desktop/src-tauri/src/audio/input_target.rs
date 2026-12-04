use rollive_capture::{AudioDirection, ChannelSetup};

/// What an audio source captures: a device (what it records or what it plays) by id, or what
/// the computer plays (everything, or one application by bundle id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputTarget {
    Device {
        direction: AudioDirection,
        id: String,
        channels: ChannelSetup,
    },
    System(Option<String>),
}
