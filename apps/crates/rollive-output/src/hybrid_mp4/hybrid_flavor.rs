use crate::libav_formats::{MOV, MP4};

/// ISO MP4 or `QuickTime` MOV: they differ in brands, the header placeholder and string layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HybridFlavor {
    Mp4,
    Mov,
}

impl HybridFlavor {
    /// The libav muxer whose sample descriptions this flavour borrows.
    pub const fn libav_format(self) -> &'static str {
        match self {
            Self::Mp4 => MP4,
            Self::Mov => MOV,
        }
    }

    pub const fn placeholder(self) -> &'static [u8; 4] {
        match self {
            Self::Mp4 => b"free",
            Self::Mov => b"wide",
        }
    }
}
