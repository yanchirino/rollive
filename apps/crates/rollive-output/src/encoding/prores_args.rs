use rollive_setup::{ProResSettings, ProResVariant};

use super::encoder_args::EncoderArgs;
use super::option_keys::PROFILE;

const CODEC: &str = "prores_videotoolbox";

pub fn args(settings: ProResSettings) -> EncoderArgs {
    let variant = match settings.variant {
        ProResVariant::Proxy => "proxy",
        ProResVariant::Lt => "lt",
        ProResVariant::Standard => "standard",
        ProResVariant::Hq => "hq",
        ProResVariant::P4444 => "4444",
        ProResVariant::P4444Xq => "xq",
    };
    EncoderArgs {
        codec: CODEC,
        options: vec![(PROFILE, variant.to_string())],
    }
}
