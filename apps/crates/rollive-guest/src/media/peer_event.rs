/// Encoded media codecs a guest browser may send.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoCodec {
    Vp8,
    Vp9,
    H264,
}

/// What a guest connection reports, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PeerEvent {
    Connected,
    /// One complete encoded video frame.
    Video {
        codec: VideoCodec,
        data: Vec<u8>,
    },
    /// One Opus packet.
    Audio(Vec<u8>),
    Closed,
}
