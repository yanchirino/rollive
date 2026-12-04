use std::sync::Arc;

use crate::encoded_packet::EncodedPacket;
use crate::track::Track;

/// A shared encoded packet with the track an output files it under; one encoder's packet can sit
/// on a different track in each output.
#[derive(Debug, Clone)]
pub struct TrackPacket {
    pub track: Track,
    pub packet: Arc<EncodedPacket>,
}

impl TrackPacket {
    pub fn is_video_key(&self) -> bool {
        self.track == Track::Video && self.packet.is_key()
    }

    pub fn micros(&self) -> i64 {
        self.packet.micros()
    }

    /// The same packet with its timestamps moved `micros` earlier.
    pub(crate) fn shifted(&self, micros: i64) -> Self {
        Self {
            track: self.track,
            packet: Arc::new(self.packet.shifted(self.packet.ticks(micros))),
        }
    }
}
