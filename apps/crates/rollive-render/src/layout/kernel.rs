use rollive_scene::ScaleFilter;
use rollive_setup::DownscaleFilter;

/// Scales closer to 1 than this draw the picture as it is.
const UNSCALED_EPSILON: f32 = 1e-4;
/// Items drawn below this scale on either axis shrink past half size.
const LOW_RES_SCALE: f32 = 0.5;

/// Resampling kernel the quad and scale shaders switch on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kernel {
    Point,
    Bilinear,
    Bicubic,
    Lanczos,
    Area,
    /// Eight bilinear taps spread over the output pixel, for downscales past half size.
    LowRes,
}

impl Kernel {
    pub fn code(self) -> f32 {
        match self {
            Self::Point => 0.0,
            Self::Bilinear => 1.0,
            Self::Bicubic => 2.0,
            Self::Lanczos => 3.0,
            Self::Area => 4.0,
            Self::LowRes => 5.0,
        }
    }

    /// `self`, or the low-resolution kernel when the picture shrinks past half size; point
    /// sampling never gives way.
    #[must_use]
    pub fn for_scale(self, below_half: bool) -> Self {
        if below_half && self != Self::Point {
            Self::LowRes
        } else {
            self
        }
    }

    /// The kernel an item with `filter` drawn at `scale` uses; bilinear items stay bilinear at
    /// any scale.
    pub fn for_item(filter: ScaleFilter, scale: (f32, f32)) -> Self {
        let unscaled =
            (scale.0 - 1.0).abs() < UNSCALED_EPSILON && (scale.1 - 1.0).abs() < UNSCALED_EPSILON;
        let chosen = match filter {
            ScaleFilter::Point => Self::Point,
            ScaleFilter::Disable | ScaleFilter::Bilinear => return Self::Bilinear,
            _ if unscaled => return Self::Bilinear,
            ScaleFilter::Bicubic => Self::Bicubic,
            ScaleFilter::Lanczos => Self::Lanczos,
            ScaleFilter::Area => Self::Area,
        };
        chosen.for_scale(scale.0 < LOW_RES_SCALE || scale.1 < LOW_RES_SCALE)
    }

    /// The kernel that resamples a `base` canvas to `output`; the output mix gives way only when
    /// both axes shrink past half size.
    pub fn for_output(base: (u32, u32), output: (u32, u32), filter: DownscaleFilter) -> Self {
        let chosen = match filter {
            DownscaleFilter::Bilinear => Self::Bilinear,
            DownscaleFilter::Bicubic => Self::Bicubic,
            DownscaleFilter::Lanczos => Self::Lanczos,
            DownscaleFilter::Area => Self::Area,
        };
        chosen.for_scale(output.0 < base.0 / 2 && output.1 < base.1 / 2)
    }
}
