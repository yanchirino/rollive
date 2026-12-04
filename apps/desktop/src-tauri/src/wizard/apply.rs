use rollive_setup::{EncoderId, FrameRate, Setup};

use super::recommendation::Recommendation;

/// Writes a recommendation into the setup; the canvas (base size) is left alone. A software
/// encoder gives way to `preferred` when that one is hardware.
pub fn apply(setup: &mut Setup, recommendation: &Recommendation, preferred: EncoderId) {
    for encoder in [&mut setup.stream.encoder, &mut setup.recording.encoder] {
        if preferred.is_hardware() && !encoder.id().is_hardware() {
            *encoder = encoder.switched_to(preferred);
        }
    }
    setup.video.output_width = recommendation.output_width;
    setup.video.output_height = recommendation.output_height;
    setup.video.frame_rate = FrameRate::new(recommendation.fps, 1);
    setup
        .stream
        .encoder
        .set_bitrate_kbps(recommendation.stream_kbps);
    setup
        .recording
        .encoder
        .set_bitrate_kbps(recommendation.record_kbps);
}
