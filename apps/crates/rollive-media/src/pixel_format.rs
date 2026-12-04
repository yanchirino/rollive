/// How a video frame lays out its pixels in memory; rows are tight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PixelFormat {
    /// Straight-alpha RGBA, one byte per channel.
    Rgba8,
    /// Straight-alpha BGRA, one byte per channel.
    Bgra8,
    /// A full-size luma plane followed by one interleaved `CbCr` plane of half the width and height
    /// (rounded up), 8-bit BT.709 video range.
    Nv12,
    /// RGBA half floats in linear light, where 1.0 is SDR white.
    Rgba16Float,
}

impl PixelFormat {
    /// Bytes a `width` × `height` frame takes.
    pub const fn byte_len(self, width: u32, height: u32) -> usize {
        let pixels = width as usize * height as usize;
        match self {
            Self::Rgba8 | Self::Bgra8 => pixels * 4,
            Self::Rgba16Float => pixels * 8,
            Self::Nv12 => {
                let (chroma_width, chroma_height) = chroma_size(width, height);
                pixels + 2 * chroma_width as usize * chroma_height as usize
            }
        }
    }
}

/// Size of the `CbCr` plane of a 4:2:0 frame of `width` × `height`.
pub const fn chroma_size(width: u32, height: u32) -> (u32, u32) {
    (width.div_ceil(2), height.div_ceil(2))
}
