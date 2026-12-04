use super::audio_codec::AudioCodec;

/// One audio encoder of mixed track `track`; outputs asking for equal settings share it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AudioEncoderSettings {
    pub track: usize,
    pub kbps: u32,
    pub sample_rate: u32,
    pub channels: u16,
    pub codec: AudioCodec,
}
