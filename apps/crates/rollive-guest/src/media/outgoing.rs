use std::time::Duration;

/// Encoded media for the guest: mix-minus audio (Opus) and the return feed (VP8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outgoing {
    Audio { data: Vec<u8>, duration: Duration },
    Video { data: Vec<u8>, duration: Duration },
}
