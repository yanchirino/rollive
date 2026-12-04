use rollive_setup::RecordingContainer;

use crate::hybrid_mp4::HybridFlavor;
use crate::libav_formats::{FLV, FRAGMENTED, MATROSKA, MOV, MOVFLAGS, MP4, MPEG_TS};

/// How a container is written: by the hybrid muxer or by libav with a format and its options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContainerFormat {
    Hybrid(HybridFlavor),
    Libav {
        format: &'static str,
        option: Option<(&'static str, &'static str)>,
    },
}

impl ContainerFormat {
    pub(crate) fn of(container: RecordingContainer) -> Self {
        let libav = |format, option| Self::Libav { format, option };
        match container {
            RecordingContainer::HybridMp4 => Self::Hybrid(HybridFlavor::Mp4),
            RecordingContainer::HybridMov => Self::Hybrid(HybridFlavor::Mov),
            RecordingContainer::Flv => libav(FLV, None),
            RecordingContainer::Mkv => libav(MATROSKA, None),
            RecordingContainer::Mp4 => libav(MP4, None),
            RecordingContainer::Mov => libav(MOV, None),
            RecordingContainer::FragmentedMp4 => libav(MP4, Some((MOVFLAGS, FRAGMENTED))),
            RecordingContainer::FragmentedMov => libav(MOV, Some((MOVFLAGS, FRAGMENTED))),
            RecordingContainer::MpegTs => libav(MPEG_TS, None),
        }
    }
}
