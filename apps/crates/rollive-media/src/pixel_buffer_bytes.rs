#![allow(unsafe_code)]

use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetBaseAddress, CVPixelBufferGetBaseAddressOfPlane,
    CVPixelBufferGetBytesPerRow, CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetHeight,
    CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress, kCVReturnSuccess,
};

use crate::pixel_format::{PixelFormat, chroma_size};

/// Tight rows of `buffer`'s pixels in `format`, copied while the buffer is locked for reading.
pub fn pixel_buffer_bytes(buffer: &CVPixelBuffer, format: PixelFormat) -> Option<Vec<u8>> {
    let width = u32::try_from(CVPixelBufferGetWidth(buffer)).ok()?;
    let height = u32::try_from(CVPixelBufferGetHeight(buffer)).ok()?;
    let flags = CVPixelBufferLockFlags::ReadOnly;
    // SAFETY: the buffer is unlocked below with the same flags.
    if unsafe { CVPixelBufferLockBaseAddress(buffer, flags) } != kCVReturnSuccess {
        return None;
    }
    let mut bytes = Vec::with_capacity(format.byte_len(width, height));
    let copied = match format {
        PixelFormat::Nv12 => {
            let (chroma_width, chroma_height) = chroma_size(width, height);
            let luma = Plane {
                base: CVPixelBufferGetBaseAddressOfPlane(buffer, 0),
                stride: CVPixelBufferGetBytesPerRowOfPlane(buffer, 0),
                row: width as usize,
                rows: height as usize,
            };
            let chroma = Plane {
                base: CVPixelBufferGetBaseAddressOfPlane(buffer, 1),
                stride: CVPixelBufferGetBytesPerRowOfPlane(buffer, 1),
                row: 2 * chroma_width as usize,
                rows: chroma_height as usize,
            };
            luma.copy_into(&mut bytes) && chroma.copy_into(&mut bytes)
        }
        PixelFormat::Rgba8 | PixelFormat::Bgra8 | PixelFormat::Rgba16Float => Plane {
            base: CVPixelBufferGetBaseAddress(buffer),
            stride: CVPixelBufferGetBytesPerRow(buffer),
            row: format.byte_len(width, 1),
            rows: height as usize,
        }
        .copy_into(&mut bytes),
    };
    // SAFETY: locked above with these flags.
    unsafe { CVPixelBufferUnlockBaseAddress(buffer, flags) };
    copied.then_some(bytes)
}

struct Plane {
    base: *mut std::ffi::c_void,
    stride: usize,
    row: usize,
    rows: usize,
}

impl Plane {
    fn copy_into(&self, bytes: &mut Vec<u8>) -> bool {
        if self.base.is_null() || self.stride < self.row {
            return false;
        }
        // SAFETY: a locked plane's base address is valid for `stride × rows` bytes.
        let data =
            unsafe { std::slice::from_raw_parts(self.base.cast::<u8>(), self.stride * self.rows) };
        for line in data.chunks(self.stride) {
            bytes.extend_from_slice(&line[..self.row]);
        }
        true
    }
}
