#[cfg(target_os = "macos")]
use crate::native_surface::NativeSurface;

/// Where a video frame's pixels live.
#[derive(Debug, Clone, PartialEq)]
pub enum FramePixels {
    /// Tight rows in the frame's format.
    Memory(Vec<u8>),
    /// A system surface the GPU can sample without copying it through the CPU.
    #[cfg(target_os = "macos")]
    Native(NativeSurface),
}
