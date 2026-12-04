use super::mapped_frame::MappedFrame;
#[cfg(target_os = "macos")]
use super::surface_frame::SurfaceFrame;

/// What became of a frame converted for the encoders.
#[derive(Debug, Clone)]
pub enum Readout {
    Frame(MappedFrame),
    /// Drawn straight into a surface hardware encoders read in place.
    #[cfg(target_os = "macos")]
    Surface(SurfaceFrame),
    /// Every slot or surface was still held by consumers, so the frame was never converted.
    Skipped,
}

impl Readout {
    pub fn frame(self) -> Option<MappedFrame> {
        match self {
            Self::Frame(frame) => Some(frame),
            Self::Skipped => None,
            #[cfg(target_os = "macos")]
            Self::Surface(_) => None,
        }
    }
}
