/// Frames handed to the video encoders and how many of them a busy encoder had to skip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EncoderStats {
    pub total_frames: u64,
    pub skipped_frames: u64,
}
