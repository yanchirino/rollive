/// Which side of an audio device is captured: what it records, or what it plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioDirection {
    Input,
    Output,
}
