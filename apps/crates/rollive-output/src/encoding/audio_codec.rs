use ffmpeg_next::codec;
use ffmpeg_next::format::{Sample, sample};

/// Audio compression of one encoder: AAC for files, RTMP and SRT; Opus for WebRTC (WHIP).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AudioCodec {
    #[default]
    Aac,
    Opus,
}

impl AudioCodec {
    pub fn id(self) -> codec::Id {
        match self {
            Self::Aac => codec::Id::AAC,
            Self::Opus => codec::Id::OPUS,
        }
    }

    /// libopus only takes interleaved samples; the AAC encoder only planar ones.
    pub(crate) fn sample_format(self) -> Sample {
        match self {
            Self::Aac => Sample::F32(sample::Type::Planar),
            Self::Opus => Sample::F32(sample::Type::Packed),
        }
    }
}
