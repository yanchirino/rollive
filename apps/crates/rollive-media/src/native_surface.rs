use crate::retained_pixel_buffer::RetainedPixelBuffer;

/// A captured picture kept in the system's GPU-shareable memory.
#[derive(Debug, Clone, PartialEq)]
pub enum NativeSurface {
    IoSurface(RetainedPixelBuffer),
}
