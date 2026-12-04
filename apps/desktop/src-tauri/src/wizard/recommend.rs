use rollive_setup::Platform;

use super::probe_result::ProbeResult;
use super::quality::{LADDER, RECORD_FACTOR, SOFTWARE_MAX_HEIGHT, UPLOAD_HEADROOM_PERCENT};
use super::recommendation::Recommendation;
use super::wizard_request::WizardRequest;

const PERCENT: u32 = 100;

/// Picks output size, fps and bitrates from the request, the canvas, the encoder and the network.
/// `probes` pairs each destination's platform with its measurement.
pub fn recommend(
    request: WizardRequest,
    base: (u32, u32),
    hardware_encoder: bool,
    probes: &[(Platform, ProbeResult)],
) -> Recommendation {
    let mut max_height = request.max_height.min(base.1);
    if !hardware_encoder {
        max_height = max_height.min(SOFTWARE_MAX_HEIGHT);
    }
    let budget = if request.usage.streams() && !probes.is_empty() {
        probes
            .iter()
            .map(|(platform, probe)| {
                platform
                    .max_kbps()
                    .min(probe.upload_kbps * UPLOAD_HEADROOM_PERCENT / PERCENT)
            })
            .min()
    } else {
        None
    };
    let fits = |&&(height, fps, kbps): &&(u32, u32, u32)| {
        height <= max_height && fps <= request.fps && budget.is_none_or(|b| kbps <= b)
    };
    let (height, fps, need) = *LADDER
        .iter()
        .find(fits)
        .unwrap_or(&LADDER[LADDER.len() - 1]);
    Recommendation {
        output_width: even(base.0 * height / base.1.max(1)),
        output_height: height,
        fps,
        stream_kbps: budget.unwrap_or(need),
        record_kbps: need * RECORD_FACTOR,
        hardware_encoder,
        probes: probes.iter().map(|(_, probe)| *probe).collect(),
    }
}

fn even(value: u32) -> u32 {
    value & !1
}
