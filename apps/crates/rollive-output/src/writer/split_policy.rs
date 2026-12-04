use crate::track_packet::TrackPacket;

/// When a recording moves on to a new file; zero turns a limit off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SplitPolicy {
    pub max_time_us: i64,
    pub max_bytes: u64,
}

impl SplitPolicy {
    pub const NONE: Self = Self {
        max_time_us: 0,
        max_bytes: 0,
    };

    /// Only a video keyframe can open a part: on a manual request, when it would push the part
    /// past the size limit, or when the part already spans the time limit since `start_us`.
    pub fn should_split(
        &self,
        packet: &TrackPacket,
        written: u64,
        start_us: i64,
        manual: bool,
    ) -> bool {
        if !packet.is_video_key() {
            return false;
        }
        if manual {
            return true;
        }
        let size = packet.packet.size() as u64;
        if self.max_bytes > 0 && written + size >= self.max_bytes {
            return true;
        }
        self.max_time_us > 0 && packet.micros() - start_us >= self.max_time_us
    }
}
