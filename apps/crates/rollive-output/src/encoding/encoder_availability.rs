use rollive_setup::{ColorSettings, EncoderId, FrameRate, OutputCanvas};

use super::encoder_args::EncoderArgs;
use super::encoder_settings::EncoderSettings;
use super::video_encoder::VideoEncoder;

const PROBE_SIZE: (u32, u32) = (320, 180);

/// Encoders that open on this machine: libav must know them and the hardware must accept a
/// small session.
pub fn available_encoders() -> Vec<EncoderId> {
    EncoderId::ALL.into_iter().filter(|id| opens(*id)).collect()
}

fn opens(id: EncoderId) -> bool {
    let encoder = id.defaults();
    let codec = EncoderArgs::for_settings(&encoder, FrameRate::default(), false).codec;
    if ffmpeg_next::init().is_err() || ffmpeg_next::encoder::find_by_name(codec).is_none() {
        return false;
    }
    let settings = EncoderSettings {
        canvas: OutputCanvas::Main,
        width: PROBE_SIZE.0,
        height: PROBE_SIZE.1,
        rate: FrameRate::default(),
        color: ColorSettings::default(),
        encoder,
        low_latency: false,
        dynamic: false,
    };
    VideoEncoder::open(&settings).is_ok_and(|opened| !opened.fallback())
}
