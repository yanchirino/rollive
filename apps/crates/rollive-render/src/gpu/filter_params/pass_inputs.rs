use super::lut::LutShape;

/// What a pass depends on besides its filter settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassInputs {
    /// Size of the picture entering the pass.
    pub size: (u32, u32),
    /// Base resolution of the canvas.
    pub canvas: (u32, u32),
    /// The loaded table of a LUT filter.
    pub lut: Option<LutShape>,
    /// Pixel size of the loaded image of a mask filter.
    pub mask: Option<(u32, u32)>,
    /// Accumulated offset of a scroll filter, in fractions of the picture.
    pub scroll: [f32; 2],
    /// SDR white of a 16-bit canvas, where HDR filters have a range to work in; `None` on an
    /// 8-bit canvas.
    pub hdr_white_nits: Option<f32>,
}
