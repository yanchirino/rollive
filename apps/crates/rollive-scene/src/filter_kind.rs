use serde::{Deserialize, Serialize};

use crate::background_removal_mode::BackgroundRemovalMode;
use crate::color_constants::{OPAQUE_BLACK, OPAQUE_WHITE, SDR_WHITE_NITS};
use crate::detector::Detector;
use crate::expander_preset::ExpanderPreset;
use crate::extension_config::ExtensionConfig;
use crate::filter_type::FilterType;
use crate::key_adjust::KeyAdjust;
use crate::key_color::KeyColor;
use crate::mask_mode::MaskMode;
use crate::scale_resolution::ScaleResolution;
use crate::scale_sampling::ScaleSampling;
use crate::sdr_gamma::SdrGamma;
use crate::source_id::SourceId;
use crate::suppression_method::SuppressionMethod;
use crate::tone_transform::ToneTransform;

const SCROLL_LIMIT: u32 = 100;
const NVIDIA_INTENSITY: f32 = 0.5;

/// One video or audio effect; numbers are in the units the properties panel shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FilterKind {
    /// Applied in linear light in this order: gamma −3…3, contrast −4…4, brightness −1…1,
    /// saturation −1…5 (0 neutral), hue shift −180…180°, opacity 0…1, then `multiply` and `add`
    /// (packed `0xRRGGBBAA`; alpha ignored).
    ColorCorrection {
        gamma: f32,
        contrast: f32,
        brightness: f32,
        saturation: f32,
        hue_shift: f32,
        opacity: f32,
        multiply: u32,
        add: u32,
    },
    /// Similarity, smoothness and spill run 1…1000.
    ChromaKey {
        color: KeyColor,
        similarity: f32,
        smoothness: f32,
        spill: f32,
        adjust: KeyAdjust,
    },
    /// A `.cube` (1D or 3D) or `.png` table blended in by `amount` (0…1). `passthrough_alpha`
    /// grades the colour as stored instead of undoing the alpha first.
    Lut {
        path: String,
        amount: f32,
        passthrough_alpha: bool,
    },
    /// Relative mode removes pixels from each edge (−8192…8192; negative pads with
    /// transparency). Absolute mode keeps `width × height` (0…8192) from `left, top`.
    CropPad {
        relative: bool,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: u32,
        height: u32,
    },
    /// Resamples to `resolution`; `undistort` keeps the centre undeformed when the aspect
    /// changes (bicubic and Lanczos only).
    Scale {
        sampling: ScaleSampling,
        resolution: ScaleResolution,
        undistort: bool,
    },
    /// Amount 0…1.
    Sharpen {
        amount: f32,
    },
    /// Removes pixels near `color` in RGB; similarity and smoothness 1…1000.
    ColorKey {
        color: KeyColor,
        similarity: f32,
        smoothness: f32,
        adjust: KeyAdjust,
    },
    /// Keeps linear luma between `min` and `max` (0…1); each edge ramps over its smoothing,
    /// inside the range.
    LumaKey {
        max: f32,
        max_smooth: f32,
        min: f32,
        min_smooth: f32,
    },
    /// An image applied as `mode`, tinted by `color` (packed `0xRRGGBBAA`) at `opacity` (0…1);
    /// without `stretch` it is fitted and centred keeping its aspect.
    ImageMask {
        path: String,
        mode: MaskMode,
        color: u32,
        opacity: f32,
        stretch: bool,
    },
    /// −500…500 pixels per second. `width`/`height` (1…8192) set the output size while their
    /// limit is on; without `looping` the picture stops at its end.
    Scroll {
        horizontal: f32,
        vertical: f32,
        looping: bool,
        limit_width: bool,
        width: u32,
        limit_height: bool,
        height: u32,
    },
    /// Holds the picture back 0…500 ms; filters after it work on the held picture.
    RenderDelay {
        ms: u32,
    },
    /// Delays a live source's frames and its audio 0…20000 ms before they reach the GPU.
    AsyncDelay {
        ms: u32,
    },
    /// Levels in nits: SDR white 80…480, maxima 5…10000.
    HdrTonemap {
        transform: ToneTransform,
        sdr_white_level_nits: u32,
        hdr_input_maximum_nits: u32,
        hdr_output_maximum_nits: u32,
        sdr_input_maximum_nits: u32,
        sdr_output_maximum_nits: u32,
    },
    /// SDR white 80…480 nits; `power` 1.8…2.6 applies with `SdrGamma::Power`.
    SdrOnHdr {
        gamma: SdrGamma,
        sdr_white_level_nits: u32,
        power: f32,
    },
    /// Threshold 0…1; the model runs every `processing_interval` (1…4) frames.
    BackgroundRemoval {
        mode: BackgroundRemovalMode,
        threshold: f32,
        processing_interval: u32,
    },
    /// Intensity 0…1.
    Blur {
        intensity: f32,
    },
    /// Intensity 0…1.
    BackgroundBlur {
        intensity: f32,
    },
    Gain {
        db: f32,
    },
    /// Inverts the waveform.
    Polarity,
    /// `suppress_level_db` (−60…0) drives Speex; `intensity` (0…1) drives NVIDIA.
    NoiseSuppression {
        method: SuppressionMethod,
        suppress_level_db: f32,
        intensity: f32,
    },
    /// Removes rumble below `frequency` Hz.
    HighPass {
        frequency: f32,
    },
    /// Opens above `open_threshold_db`, closes below `close_threshold_db` after `hold_ms`.
    NoiseGate {
        open_threshold_db: f32,
        close_threshold_db: f32,
        attack_ms: f32,
        hold_ms: f32,
        release_ms: f32,
    },
    /// `sidechain` makes another source's level drive the gain, ducking this one under it.
    Compressor {
        ratio: f32,
        threshold_db: f32,
        attack_ms: f32,
        release_ms: f32,
        output_gain_db: f32,
        sidechain: Option<SourceId>,
    },
    /// Downward expander: lowers what falls below the threshold by `ratio`.
    Expander {
        preset: ExpanderPreset,
        ratio: f32,
        threshold_db: f32,
        attack_ms: f32,
        release_ms: f32,
        output_gain_db: f32,
        detector: Detector,
    },
    /// Raises what falls below the threshold; `ratio` 0…1, soft over `knee_db`.
    UpwardCompressor {
        ratio: f32,
        threshold_db: f32,
        attack_ms: f32,
        release_ms: f32,
        output_gain_db: f32,
        knee_db: f32,
        detector: Detector,
    },
    /// Hard ceiling at `threshold_db`.
    Limiter {
        threshold_db: f32,
        release_ms: f32,
    },
    /// Low shelf, mid peak and high shelf gains in dB.
    Equalizer {
        low_db: f32,
        mid_db: f32,
        high_db: f32,
    },
    /// Adds harmonics generated from the content above `frequency` Hz; `amount` 0…1.
    Exciter {
        frequency: f32,
        amount: f32,
    },
    /// Mixes in a compressed copy of the content below `frequency` Hz; `amount` 0…1.
    BassBoost {
        frequency: f32,
        amount: f32,
        threshold_db: f32,
        ratio: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_db: f32,
    },
    /// Copies the audio as the filters above leave it to another output device (empty is the
    /// system default) at `volume` 0…100, a fader position; the chain continues unchanged.
    Monitor {
        device: String,
        volume: f32,
    },
    /// A picture effect run by an installed extension on the source's pixels before upload.
    Extension(ExtensionConfig),
}

impl FilterKind {
    pub const MONITOR_MAX_VOLUME: f32 = 100.0;

    #[allow(
        clippy::too_many_lines,
        reason = "one block of defaults per filter type"
    )]
    pub fn neutral(kind: FilterType) -> Self {
        match kind {
            FilterType::ColorCorrection => Self::ColorCorrection {
                gamma: 0.0,
                contrast: 0.0,
                brightness: 0.0,
                saturation: 0.0,
                hue_shift: 0.0,
                opacity: 1.0,
                multiply: OPAQUE_WHITE,
                add: OPAQUE_BLACK,
            },
            FilterType::ChromaKey => Self::ChromaKey {
                color: KeyColor::Green,
                similarity: 400.0,
                smoothness: 80.0,
                spill: 100.0,
                adjust: KeyAdjust::default(),
            },
            FilterType::Lut => Self::Lut {
                path: String::new(),
                amount: 1.0,
                passthrough_alpha: false,
            },
            FilterType::CropPad => Self::CropPad {
                relative: true,
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
                width: 0,
                height: 0,
            },
            FilterType::Scale => Self::Scale {
                sampling: ScaleSampling::default(),
                resolution: ScaleResolution::default(),
                undistort: false,
            },
            FilterType::Sharpen => Self::Sharpen { amount: 0.08 },
            FilterType::ColorKey => Self::ColorKey {
                color: KeyColor::Green,
                similarity: 80.0,
                smoothness: 50.0,
                adjust: KeyAdjust::default(),
            },
            FilterType::LumaKey => Self::LumaKey {
                max: 1.0,
                max_smooth: 0.0,
                min: 0.0,
                min_smooth: 0.0,
            },
            FilterType::ImageMask => Self::ImageMask {
                path: String::new(),
                mode: MaskMode::default(),
                color: OPAQUE_WHITE,
                opacity: 1.0,
                stretch: false,
            },
            FilterType::Scroll => Self::Scroll {
                horizontal: 0.0,
                vertical: 0.0,
                looping: true,
                limit_width: false,
                width: SCROLL_LIMIT,
                limit_height: false,
                height: SCROLL_LIMIT,
            },
            FilterType::RenderDelay => Self::RenderDelay { ms: 0 },
            FilterType::AsyncDelay => Self::AsyncDelay { ms: 0 },
            FilterType::HdrTonemap => Self::HdrTonemap {
                transform: ToneTransform::SdrReinhard,
                sdr_white_level_nits: SDR_WHITE_NITS,
                hdr_input_maximum_nits: 4000,
                hdr_output_maximum_nits: 1000,
                sdr_input_maximum_nits: 1000,
                sdr_output_maximum_nits: 300,
            },
            FilterType::SdrOnHdr => Self::SdrOnHdr {
                gamma: SdrGamma::Srgb,
                sdr_white_level_nits: SDR_WHITE_NITS,
                power: 2.4,
            },
            FilterType::BackgroundRemoval => Self::BackgroundRemoval {
                mode: BackgroundRemovalMode::Quality,
                threshold: 1.0,
                processing_interval: 1,
            },
            FilterType::Blur => Self::Blur {
                intensity: NVIDIA_INTENSITY,
            },
            FilterType::BackgroundBlur => Self::BackgroundBlur {
                intensity: NVIDIA_INTENSITY,
            },
            FilterType::Gain => Self::Gain { db: 0.0 },
            FilterType::Polarity => Self::Polarity,
            FilterType::NoiseSuppression => Self::NoiseSuppression {
                method: SuppressionMethod::default(),
                suppress_level_db: -30.0,
                intensity: 1.0,
            },
            FilterType::HighPass => Self::HighPass { frequency: 80.0 },
            FilterType::NoiseGate => Self::NoiseGate {
                open_threshold_db: -26.0,
                close_threshold_db: -32.0,
                attack_ms: 25.0,
                hold_ms: 200.0,
                release_ms: 150.0,
            },
            FilterType::Compressor => Self::Compressor {
                ratio: 10.0,
                threshold_db: -18.0,
                attack_ms: 6.0,
                release_ms: 60.0,
                output_gain_db: 0.0,
                sidechain: None,
            },
            FilterType::Expander => Self::expander(ExpanderPreset::Expander),
            FilterType::UpwardCompressor => Self::UpwardCompressor {
                ratio: 0.5,
                threshold_db: -20.0,
                attack_ms: 10.0,
                release_ms: 50.0,
                output_gain_db: 0.0,
                knee_db: 10.0,
                detector: Detector::Rms,
            },
            FilterType::Limiter => Self::Limiter {
                threshold_db: -6.0,
                release_ms: 60.0,
            },
            FilterType::Equalizer => Self::Equalizer {
                low_db: 0.0,
                mid_db: 0.0,
                high_db: 0.0,
            },
            FilterType::Exciter => Self::Exciter {
                frequency: 4000.0,
                amount: 0.25,
            },
            FilterType::BassBoost => Self::BassBoost {
                frequency: 120.0,
                amount: 0.3,
                threshold_db: -30.0,
                ratio: 8.0,
                attack_ms: 5.0,
                release_ms: 120.0,
                makeup_db: 18.0,
            },
            FilterType::Monitor => Self::Monitor {
                device: String::new(),
                volume: Self::MONITOR_MAX_VOLUME,
            },
        }
    }

    /// An expander with the settings of `preset`.
    pub fn expander(preset: ExpanderPreset) -> Self {
        let gate = preset == ExpanderPreset::Gate;
        Self::Expander {
            preset,
            ratio: if gate { 10.0 } else { 2.0 },
            threshold_db: -40.0,
            attack_ms: 10.0,
            release_ms: if gate { 125.0 } else { 50.0 },
            output_gain_db: 0.0,
            detector: Detector::Rms,
        }
    }

    /// Whether the filter's picture moves on with the clock even when its input stays the same.
    pub fn is_time_based(&self) -> bool {
        matches!(
            self,
            Self::Scroll { .. }
                | Self::RenderDelay { .. }
                | Self::AsyncDelay { .. }
                | Self::Extension(_)
        )
    }

    pub fn is_audio(&self) -> bool {
        matches!(
            self,
            Self::Gain { .. }
                | Self::Polarity
                | Self::NoiseSuppression { .. }
                | Self::HighPass { .. }
                | Self::NoiseGate { .. }
                | Self::Compressor { .. }
                | Self::Expander { .. }
                | Self::UpwardCompressor { .. }
                | Self::Limiter { .. }
                | Self::Equalizer { .. }
                | Self::Exciter { .. }
                | Self::BassBoost { .. }
                | Self::Monitor { .. }
        )
    }
}
