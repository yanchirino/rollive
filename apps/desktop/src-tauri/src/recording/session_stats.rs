use rollive_media::units::BITS_PER_BYTE;

/// Bytes written and media time of a running recording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SessionStats {
    pub bytes: u64,
    pub elapsed_ms: i64,
}

impl SessionStats {
    /// Average bitrate so far, in kbps (bits per millisecond).
    pub fn kbps(self) -> u64 {
        let ms = u64::try_from(self.elapsed_ms).unwrap_or(0);
        (self.bytes * BITS_PER_BYTE).checked_div(ms).unwrap_or(0)
    }
}
