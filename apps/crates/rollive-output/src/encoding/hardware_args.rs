use rollive_setup::{
    FrameRate, HardwareCodec, HardwareRateControl, HardwareSettings, NvencPreset, NvencSettings,
    PresetHardwareSettings, SpeedPreset,
};

use super::encoder_args::EncoderArgs;
use super::option_keys::{
    B_FRAMES, BITRATE, FLAGS, GLOBAL_QUALITY, GOP, MAX_RATE, PRESET, PROFILE, QP_TO_LAMBDA,
    QSCALE_FLAG, gop, kbps, profile,
};

const RC: &str = "rc";
const RC_MODE: &str = "rc_mode";
const QP: &str = "qp";
const QP_I: &str = "qp_i";
const QP_P: &str = "qp_p";
const QUALITY: &str = "quality";

fn codec(codec: HardwareCodec, h264: &'static str, hevc: &'static str) -> &'static str {
    match codec {
        HardwareCodec::H264 => h264,
        HardwareCodec::Hevc => hevc,
    }
}

/// Bitrate, cap, keyframes, B-frames and profile, which every GPU family names the same way.
fn common(settings: &HardwareSettings, rate: FrameRate) -> Vec<(&'static str, String)> {
    let mut options = vec![(PROFILE, profile(settings.profile).to_string())];
    match settings.rate_control {
        HardwareRateControl::Cbr => {
            options.push((BITRATE, kbps(settings.bitrate_kbps)));
            options.push((MAX_RATE, kbps(settings.bitrate_kbps)));
        }
        HardwareRateControl::Vbr => {
            options.push((BITRATE, kbps(settings.bitrate_kbps)));
            options.push((MAX_RATE, kbps(settings.max_bitrate_kbps)));
        }
        HardwareRateControl::Cqp => {}
    }
    if let Some(gop) = gop(settings.keyint_s, rate) {
        options.push((GOP, gop));
    }
    options.push((B_FRAMES, settings.bframes.to_string()));
    options
}

pub fn nvenc(settings: &NvencSettings, rate: FrameRate) -> EncoderArgs {
    let common_settings = &settings.common;
    let mut options = common(common_settings, rate);
    let preset = match settings.preset {
        NvencPreset::P1 => "p1",
        NvencPreset::P2 => "p2",
        NvencPreset::P3 => "p3",
        NvencPreset::P4 => "p4",
        NvencPreset::P5 => "p5",
        NvencPreset::P6 => "p6",
        NvencPreset::P7 => "p7",
    };
    options.push((PRESET, preset.to_string()));
    let rc = match common_settings.rate_control {
        HardwareRateControl::Cbr => "cbr",
        HardwareRateControl::Vbr => "vbr",
        HardwareRateControl::Cqp => {
            options.push((QP, common_settings.cqp.to_string()));
            "constqp"
        }
    };
    options.push((RC, rc.to_string()));
    EncoderArgs {
        codec: codec(common_settings.codec, "h264_nvenc", "hevc_nvenc"),
        options,
    }
}

pub fn qsv(settings: &PresetHardwareSettings, rate: FrameRate) -> EncoderArgs {
    let common_settings = &settings.common;
    let mut options = common(common_settings, rate);
    let preset = match settings.preset {
        SpeedPreset::Speed => "veryfast",
        SpeedPreset::Balanced => "medium",
        SpeedPreset::Quality => "veryslow",
    };
    options.push((PRESET, preset.to_string()));
    if common_settings.rate_control == HardwareRateControl::Cqp {
        options.push((FLAGS, QSCALE_FLAG.to_string()));
        options.push((
            GLOBAL_QUALITY,
            (common_settings.cqp * QP_TO_LAMBDA).to_string(),
        ));
    }
    EncoderArgs {
        codec: codec(common_settings.codec, "h264_qsv", "hevc_qsv"),
        options,
    }
}

pub fn amf(settings: &PresetHardwareSettings, rate: FrameRate) -> EncoderArgs {
    let common_settings = &settings.common;
    let mut options = common(common_settings, rate);
    let quality = match settings.preset {
        SpeedPreset::Speed => "speed",
        SpeedPreset::Balanced => "balanced",
        SpeedPreset::Quality => "quality",
    };
    options.push((QUALITY, quality.to_string()));
    let rc = match common_settings.rate_control {
        HardwareRateControl::Cbr => "cbr",
        HardwareRateControl::Vbr => "vbr_peak",
        HardwareRateControl::Cqp => {
            options.push((QP_I, common_settings.cqp.to_string()));
            options.push((QP_P, common_settings.cqp.to_string()));
            "cqp"
        }
    };
    options.push((RC, rc.to_string()));
    EncoderArgs {
        codec: codec(common_settings.codec, "h264_amf", "hevc_amf"),
        options,
    }
}

pub fn vaapi(settings: &HardwareSettings, rate: FrameRate) -> EncoderArgs {
    let mut options = common(settings, rate);
    let mode = match settings.rate_control {
        HardwareRateControl::Cbr => "CBR",
        HardwareRateControl::Vbr => "VBR",
        HardwareRateControl::Cqp => {
            options.push((QP, settings.cqp.to_string()));
            "CQP"
        }
    };
    options.push((RC_MODE, mode.to_string()));
    EncoderArgs {
        codec: codec(settings.codec, "h264_vaapi", "hevc_vaapi"),
        options,
    }
}
