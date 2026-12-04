use rollive_setup::{FrameRate, X264Preset, X264Profile, X264RateControl, X264Settings, X264Tune};

use super::encoder_args::EncoderArgs;
use super::option_keys::{
    BITRATE, BUFFER_SIZE, CRF, GOP, MAX_RATE, PRESET, PROFILE, TUNE, gop, kbps,
};

const CODEC: &str = "libx264";
const PARAMS: &str = "x264-params";
const FILLER: &str = "filler=1";
const PARAM_SEPARATOR: &str = ":";

/// CBR and ABR both run x264's average-bitrate mode capped at the bitrate, CBR padding with
/// filler; VBR is CRF capped at the bitrate and CRF is uncapped.
pub fn args(settings: &X264Settings, rate: FrameRate) -> EncoderArgs {
    let mut options = vec![(PRESET, preset(settings.preset).to_string())];
    if let Some(profile) = profile(settings.profile) {
        options.push((PROFILE, profile.to_string()));
    }
    if let Some(tune) = tune(settings.tune) {
        options.push((TUNE, tune.to_string()));
    }
    let buffer = if settings.use_buffer {
        settings.buffer_kbps
    } else {
        settings.bitrate_kbps
    };
    let capped = [
        (MAX_RATE, kbps(settings.bitrate_kbps)),
        (BUFFER_SIZE, kbps(buffer)),
    ];
    let mut params = Vec::new();
    match settings.rate_control {
        X264RateControl::Cbr | X264RateControl::Abr => {
            options.push((BITRATE, kbps(settings.bitrate_kbps)));
            options.extend(capped);
            if settings.rate_control == X264RateControl::Cbr {
                params.push(FILLER.to_string());
            }
        }
        X264RateControl::Vbr => {
            options.push((CRF, settings.crf.to_string()));
            options.extend(capped);
        }
        X264RateControl::Crf => options.push((CRF, settings.crf.to_string())),
    }
    if let Some(gop) = gop(settings.keyint_s, rate) {
        options.push((GOP, gop));
    }
    params.extend(settings.options.split_whitespace().map(str::to_string));
    if !params.is_empty() {
        options.push((PARAMS, params.join(PARAM_SEPARATOR)));
    }
    EncoderArgs {
        codec: CODEC,
        options,
    }
}

fn preset(preset: X264Preset) -> &'static str {
    match preset {
        X264Preset::Ultrafast => "ultrafast",
        X264Preset::Superfast => "superfast",
        X264Preset::Veryfast => "veryfast",
        X264Preset::Faster => "faster",
        X264Preset::Fast => "fast",
        X264Preset::Medium => "medium",
        X264Preset::Slow => "slow",
        X264Preset::Slower => "slower",
        X264Preset::Veryslow => "veryslow",
        X264Preset::Placebo => "placebo",
    }
}

fn profile(profile: X264Profile) -> Option<&'static str> {
    match profile {
        X264Profile::None => None,
        X264Profile::Baseline => Some("baseline"),
        X264Profile::Main => Some("main"),
        X264Profile::High => Some("high"),
    }
}

fn tune(tune: X264Tune) -> Option<&'static str> {
    match tune {
        X264Tune::None => None,
        X264Tune::Film => Some("film"),
        X264Tune::Animation => Some("animation"),
        X264Tune::Grain => Some("grain"),
        X264Tune::StillImage => Some("stillimage"),
        X264Tune::Psnr => Some("psnr"),
        X264Tune::Ssim => Some("ssim"),
        X264Tune::FastDecode => Some("fastdecode"),
        X264Tune::ZeroLatency => Some("zerolatency"),
    }
}
