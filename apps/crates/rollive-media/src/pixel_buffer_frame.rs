use objc2_core_video::{
    CVPixelBuffer, CVPixelBufferGetHeight, CVPixelBufferGetPixelFormatType, CVPixelBufferGetWidth,
    kCVPixelFormatType_32BGRA, kCVPixelFormatType_32RGBA, kCVPixelFormatType_64RGBAHalf,
    kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
};

use crate::frame_pixels::FramePixels;
use crate::native_surface::NativeSurface;
use crate::pixel_buffer_bytes::pixel_buffer_bytes;
use crate::pixel_format::PixelFormat;
use crate::retained_pixel_buffer::RetainedPixelBuffer;
use crate::video_frame::VideoFrame;

/// A frame of `buffer`: its `IOSurface` held for the GPU, or its pixels copied when it has none.
/// `None` for pixel formats Rollive does not read.
#[allow(non_upper_case_globals, reason = "Core Video names its format codes")]
pub fn pixel_buffer_frame(buffer: &CVPixelBuffer) -> Option<VideoFrame> {
    let format = match CVPixelBufferGetPixelFormatType(buffer) {
        kCVPixelFormatType_32BGRA => PixelFormat::Bgra8,
        kCVPixelFormatType_32RGBA => PixelFormat::Rgba8,
        kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange => PixelFormat::Nv12,
        kCVPixelFormatType_64RGBAHalf => PixelFormat::Rgba16Float,
        _ => return None,
    };
    let pixels = match RetainedPixelBuffer::new(buffer) {
        Some(retained) => FramePixels::Native(NativeSurface::IoSurface(retained)),
        None => FramePixels::Memory(pixel_buffer_bytes(buffer, format)?),
    };
    Some(VideoFrame {
        width: u32::try_from(CVPixelBufferGetWidth(buffer)).ok()?,
        height: u32::try_from(CVPixelBufferGetHeight(buffer)).ok()?,
        format,
        pixels,
    })
}
