use crate::track_packet::TrackPacket;

/// What a shared encoder sends each subscribed output.
#[derive(Debug, Clone)]
pub enum PoolEvent {
    Packet(TrackPacket),
    /// The encoder failed and stopped; the output should stop too.
    Error(String),
}
