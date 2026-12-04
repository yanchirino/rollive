use rollive_media::units::PQ_PEAK_NITS;
use rollive_setup::ColorSpace;

const HLG_NOMINAL_NITS: f64 = 1000.0;

/// What turns canvas values into the encoded signal before the YUV matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transfer {
    /// The values are sRGB-encoded already (an 8-bit canvas read raw).
    Encoded,
    /// Linear SDR values get the sRGB curve.
    Srgb,
    Pq,
    Hlg,
}

impl Transfer {
    /// `linear` tells whether the canvas holds linear light (the 16-bit one) or encoded values.
    pub fn for_output(space: ColorSpace, linear: bool) -> Self {
        match space {
            ColorSpace::Bt2100Pq => Self::Pq,
            ColorSpace::Bt2100Hlg => Self::Hlg,
            _ if linear => Self::Srgb,
            _ => Self::Encoded,
        }
    }

    pub fn code(self) -> f32 {
        match self {
            Self::Encoded => 0.0,
            Self::Srgb => 1.0,
            Self::Pq => 2.0,
            Self::Hlg => 3.0,
        }
    }

    /// Applies the curve to one pixel; `sdr_white` and `hdr_peak` are in nits and only matter
    /// for HDR, where 1.0 on the canvas is SDR white.
    pub fn apply(self, rgb: [f64; 3], sdr_white: f64, hdr_peak: f64) -> [f64; 3] {
        match self {
            Self::Encoded => rgb.map(|v| v.clamp(0.0, 1.0)),
            Self::Srgb => rgb.map(|v| linear_to_srgb(v.clamp(0.0, 1.0))),
            Self::Pq => rec709_to_rec2020(rgb.map(|v| v * sdr_white / pq_peak())).map(linear_to_pq),
            Self::Hlg => linear_to_hlg(
                rec709_to_rec2020(rgb.map(|v| v * sdr_white / pq_peak())),
                hdr_peak,
            ),
        }
    }
}

pub fn linear_to_srgb(u: f64) -> f64 {
    if u <= 0.003_130_8 {
        12.92 * u
    } else {
        1.055 * u.powf(1.0 / 2.4) - 0.055
    }
}

fn pq_peak() -> f64 {
    f64::from(PQ_PEAK_NITS)
}

/// SMPTE ST 2084 of a linear value in units of 10 000 nits.
pub fn linear_to_pq(x: f64) -> f64 {
    let c = x.abs().powf(0.159_301_757_8);
    ((0.835_937_5 + 18.851_562_5 * c) / (1.0 + 18.6875 * c)).powf(78.843_75)
}

#[allow(
    clippy::excessive_precision,
    reason = "coefficients kept as published for the GPU shader"
)]
fn rec709_to_rec2020(v: [f64; 3]) -> [f64; 3] {
    let row = |r: [f64; 3]| r[0] * v[0] + r[1] * v[1] + r[2] * v[2];
    [
        row([
            0.627_403_895_934_699,
            0.329_283_038_377_883_7,
            0.043_313_065_687_417_225,
        ]),
        row([
            0.069_097_289_358_232_075,
            0.919_540_395_075_458_7,
            0.011_362_315_566_309_178,
        ]),
        row([
            0.016_391_438_875_150_28,
            0.088_013_307_877_225_75,
            0.895_595_253_247_624,
        ]),
    ]
}

fn linear_to_hlg_channel(u: f64) -> f64 {
    if u <= 1.0 / 12.0 {
        (3.0 * u).sqrt()
    } else {
        (12.0 * u - 0.284_668_92).log2() * 0.178_832_77 * std::f64::consts::LN_2 + 0.559_910_73
    }
}

/// HLG of linear light in units of 10 000 nits; masters brighter than 1000 nits are rolled off
/// first in the GPU path, which this nominal-peak reference leaves out.
fn linear_to_hlg(rgb: [f64; 3], hdr_peak: f64) -> [f64; 3] {
    let scale = if hdr_peak > HLG_NOMINAL_NITS {
        pq_peak() / hdr_peak
    } else {
        pq_peak() / HLG_NOMINAL_NITS
    };
    let rgb = rgb.map(|v| v.clamp(0.0, 1.0) * scale);
    let yd = (0.2627 * rgb[0] + 0.678 * rgb[1] + 0.0593 * rgb[2]).max(6.103_52e-5);
    let gain = yd.powf(-1.0 / 6.0);
    rgb.map(|v| linear_to_hlg_channel(v * gain))
}
