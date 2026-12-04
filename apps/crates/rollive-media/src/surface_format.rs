use objc2_core_video::{
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
    kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange,
};

/// The two-plane layouts encoders read straight from a GPU-shareable surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SurfaceFormat {
    Nv12,
    /// 10-bit samples in the high bits of 16-bit words.
    P010,
}

impl SurfaceFormat {
    /// The Core Video pixel format code.
    pub fn code(self) -> u32 {
        match self {
            Self::Nv12 => kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
            Self::P010 => kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange,
        }
    }
}
