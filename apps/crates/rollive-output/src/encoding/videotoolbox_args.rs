use rollive_media::units::MS_PER_SECOND;
use rollive_setup::{FrameRate, HardwareCodec, SpatialAq, VideoToolboxSettings, VtRateControl};

use super::encoder_args::EncoderArgs;
use super::option_keys::{
    B_FRAMES, BITRATE, BUFFER_SIZE, FLAGS, GLOBAL_QUALITY, GOP, MAX_RATE, PROFILE, QP_TO_LAMBDA,
    QSCALE_FLAG, gop, kbps, profile,
};

const H264: &str = "h264_videotoolbox";
const HEVC: &str = "hevc_videotoolbox";
const CONSTANT_BIT_RATE: &str = "constant_bit_rate";
const SPATIAL_AQ: &str = "spatial_aq";
const REALTIME: &str = "realtime";
const PRIO_SPEED: &str = "prio_speed";
const SPEED_FIRST_FPS: u32 = 60;
const ENABLED: &str = "1";
const DISABLED: &str = "0";
const REORDERED_FRAMES: &str = "2";

/// Quality mode passes the 0…100 quality as `global_quality`, which the encoder reads back as a
/// fraction; the bitrate limit becomes a cap over its window. Without `realtime` the encoder
/// may fall behind the frame rate to raise quality.
pub fn args(settings: &VideoToolboxSettings, rate: FrameRate, low_latency: bool) -> EncoderArgs {
    let codec = match settings.codec {
        HardwareCodec::H264 => H264,
        HardwareCodec::Hevc => HEVC,
    };
    let mut options = vec![
        (PROFILE, profile(settings.profile).to_string()),
        (REALTIME, ENABLED.to_string()),
    ];
    if rate.ceil() >= SPEED_FIRST_FPS {
        options.push((PRIO_SPEED, ENABLED.to_string()));
    }
    match settings.rate_control {
        VtRateControl::Cbr => {
            options.push((BITRATE, kbps(settings.bitrate_kbps)));
            options.push((CONSTANT_BIT_RATE, ENABLED.to_string()));
        }
        VtRateControl::Abr => options.push((BITRATE, kbps(settings.bitrate_kbps))),
        VtRateControl::Crf => {
            options.push((FLAGS, QSCALE_FLAG.to_string()));
            options.push((
                GLOBAL_QUALITY,
                (settings.quality * QP_TO_LAMBDA).to_string(),
            ));
        }
    }
    if settings.limit_bitrate && settings.rate_control != VtRateControl::Cbr {
        let window =
            u64::from(settings.max_bitrate_kbps) * u64::from(settings.max_bitrate_window_ms);
        options.push((MAX_RATE, kbps(settings.max_bitrate_kbps)));
        options.push((BUFFER_SIZE, kbps(window / MS_PER_SECOND)));
    }
    if let Some(gop) = gop(settings.keyint_s, rate) {
        options.push((GOP, gop));
    }
    let reordered = if settings.bframes && !low_latency {
        REORDERED_FRAMES
    } else {
        DISABLED
    };
    options.push((B_FRAMES, reordered.to_string()));
    match settings.spatial_aq {
        SpatialAq::Auto => {}
        SpatialAq::Enabled => options.push((SPATIAL_AQ, ENABLED.to_string())),
        SpatialAq::Disabled => options.push((SPATIAL_AQ, DISABLED.to_string())),
    }
    EncoderArgs { codec, options }
}
