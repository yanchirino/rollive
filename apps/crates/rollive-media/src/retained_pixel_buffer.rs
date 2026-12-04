#![allow(unsafe_code)]

use objc2_core_foundation::CFRetained;
use objc2_core_video::{CVPixelBuffer, CVPixelBufferGetIOSurface};
use objc2_io_surface::IOSurfaceRef;

use crate::pixel_buffer_bytes::pixel_buffer_bytes;
use crate::pixel_format::PixelFormat;

/// An IOSurface-backed pixel buffer held so its pool cannot hand it out again while it is in use.
#[derive(Clone)]
pub struct RetainedPixelBuffer {
    buffer: CFRetained<CVPixelBuffer>,
    surface: CFRetained<IOSurfaceRef>,
}

// SAFETY: Core Video buffers and IOSurfaces are reference counted atomically, and this type only
// reads them.
unsafe impl Send for RetainedPixelBuffer {}
// SAFETY: as above; no method mutates the buffer.
unsafe impl Sync for RetainedPixelBuffer {}

impl RetainedPixelBuffer {
    /// `None` when `buffer` is not backed by an `IOSurface`.
    pub fn new(buffer: &CVPixelBuffer) -> Option<Self> {
        let surface = CVPixelBufferGetIOSurface(Some(buffer))?;
        Some(Self {
            buffer: CFRetained::from(buffer),
            surface,
        })
    }

    pub fn io_surface(&self) -> &IOSurfaceRef {
        &self.surface
    }

    pub fn pixel_buffer(&self) -> &CVPixelBuffer {
        &self.buffer
    }

    /// The pixels copied into tight rows of `format`.
    pub fn read(&self, format: PixelFormat) -> Option<Vec<u8>> {
        pixel_buffer_bytes(&self.buffer, format)
    }
}

impl PartialEq for RetainedPixelBuffer {
    fn eq(&self, other: &Self) -> bool {
        CFRetained::as_ptr(&self.buffer) == CFRetained::as_ptr(&other.buffer)
    }
}

impl std::fmt::Debug for RetainedPixelBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RetainedPixelBuffer")
    }
}
