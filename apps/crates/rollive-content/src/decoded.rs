use rollive_media::Frame;

/// One step of a media file, stamped with when it plays from the start, at the playback speed.
#[derive(Debug, Clone, PartialEq)]
pub enum Decoded {
    Video {
        at_ms: i64,
        frame: Frame,
    },
    /// Interleaved stereo at [`rollive_media::units::AUDIO_RATE`].
    Audio {
        at_ms: i64,
        samples: Vec<f32>,
    },
}
