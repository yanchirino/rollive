use rollive_audio::{Level, SILENCE_DB, amplitude_to_db};
use rollive_capture::{AudioDirection, ChannelSetup};
use rollive_scene::{SourceId, SourceKind};
use rollive_setup::Setup;

use super::input_target::InputTarget;
use super::source_level::SourceLevel;

/// The audio capture sources among `heard` and what each one opens.
pub fn input_targets(setup: &Setup, heard: &[SourceId]) -> Vec<(SourceId, InputTarget)> {
    setup
        .scenes
        .sources
        .iter()
        .filter(|s| heard.contains(&s.id))
        .filter_map(|s| match &s.kind {
            SourceKind::AudioInput {
                device_id,
                downmix,
                channel_map,
            } => Some((
                s.id,
                device(AudioDirection::Input, device_id, *downmix, channel_map),
            )),
            SourceKind::AudioDeviceOutput {
                device_id,
                downmix,
                channel_map,
            } => Some((
                s.id,
                device(AudioDirection::Output, device_id, *downmix, channel_map),
            )),
            SourceKind::AudioOutput { app } => Some((s.id, InputTarget::System(app.clone()))),
            _ => None,
        })
        .collect()
}

fn device(direction: AudioDirection, id: &str, downmix: bool, map: &[i32]) -> InputTarget {
    InputTarget::Device {
        direction,
        id: id.to_string(),
        channels: ChannelSetup {
            downmix,
            map: map.to_vec(),
        },
    }
}

/// Meter reading of a processed (post-fader) stereo block and the input peaks before the fader.
pub fn level(
    source: SourceId,
    stereo: &[f32],
    input_peaks: [f32; 2],
    true_peak: bool,
) -> SourceLevel {
    let level = Level::measure(stereo, true_peak);
    SourceLevel {
        source,
        peak_db: level.peak_db,
        input_peak_db: input_peaks.map(|p| amplitude_to_db(p).max(SILENCE_DB)),
    }
}
