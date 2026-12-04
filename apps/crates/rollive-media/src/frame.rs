/// Straight-alpha RGBA8 pixels, row-major, no padding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Frame {
    /// One pixel of a packed `0xRRGGBBAA` colour.
    pub fn solid(rgba: u32) -> Self {
        Self {
            width: 1,
            height: 1,
            rgba: rgba.to_be_bytes().to_vec(),
        }
    }
}
