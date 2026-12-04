use rollive_setup::EncoderId;

/// How a running encoder takes a new target bitrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitrateMode {
    /// libavcodec hands the context's rate fields to the encoder on the next frame.
    Live,
    /// libavcodec ignores rate changes once open: the encoder is opened again where a keyframe
    /// is due.
    Reopen,
    /// The encoder runs without a bitrate to change.
    Fixed,
}

impl BitrateMode {
    pub fn of(id: EncoderId, rate_limited: bool) -> Self {
        if !rate_limited {
            return Self::Fixed;
        }
        match id {
            EncoderId::X264
            | EncoderId::NvencH264
            | EncoderId::NvencHevc
            | EncoderId::QsvH264
            | EncoderId::QsvHevc => Self::Live,
            EncoderId::ProRes => Self::Fixed,
            EncoderId::VideoToolboxH264
            | EncoderId::VideoToolboxHevc
            | EncoderId::AmfH264
            | EncoderId::AmfHevc
            | EncoderId::VaapiH264
            | EncoderId::VaapiHevc => Self::Reopen,
        }
    }
}
