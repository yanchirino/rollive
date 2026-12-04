use std::borrow::Cow;

use crate::bgra::bgra_to_rgba;
use crate::frame::Frame;
use crate::frame_pixels::FramePixels;
use crate::half_to_rgba::half_to_rgba;
use crate::nv12_to_rgba::nv12_to_rgba;
use crate::pixel_format::PixelFormat;

/// A picture of a live source in the pixel format it was captured in.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoFrame {
    pub width: u32,
    pub height: u32,
    pub format: PixelFormat,
    pub pixels: FramePixels,
}

impl VideoFrame {
    /// Tight rows of the frame's format, read back from its surface when it lives in one.
    pub fn bytes(&self) -> Option<Cow<'_, [u8]>> {
        match &self.pixels {
            FramePixels::Memory(bytes) => Some(Cow::Borrowed(bytes)),
            #[cfg(target_os = "macos")]
            FramePixels::Native(crate::NativeSurface::IoSurface(buffer)) => {
                buffer.read(self.format).map(Cow::Owned)
            }
        }
    }

    /// Whether the frame keeps a system surface its capture would otherwise reuse.
    pub fn holds_surface(&self) -> bool {
        !matches!(self.pixels, FramePixels::Memory(_))
    }

    /// The frame without a system surface, so the capture can reuse that surface while this
    /// copy waits.
    pub fn detached(&self) -> Option<Self> {
        Some(Self {
            pixels: FramePixels::Memory(self.bytes()?.into_owned()),
            ..*self
        })
    }

    /// Straight-alpha RGBA8, for consumers working on the CPU.
    pub fn to_rgba(&self) -> Option<Frame> {
        let bytes = self.bytes()?;
        let (width, height) = (self.width, self.height);
        if bytes.len() < self.format.byte_len(width, height) {
            return None;
        }
        let rgba = match self.format {
            PixelFormat::Rgba8 => bytes.into_owned(),
            PixelFormat::Bgra8 => {
                return Some(bgra_to_rgba(&bytes, width, height, 4 * width as usize));
            }
            PixelFormat::Nv12 => nv12_to_rgba(&bytes, width, height),
            PixelFormat::Rgba16Float => half_to_rgba(&bytes),
        };
        Some(Frame {
            width,
            height,
            rgba,
        })
    }
}

impl From<Frame> for VideoFrame {
    fn from(frame: Frame) -> Self {
        Self {
            width: frame.width,
            height: frame.height,
            format: PixelFormat::Rgba8,
            pixels: FramePixels::Memory(frame.rgba),
        }
    }
}
