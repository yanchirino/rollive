use rollive_media::units::BITS_PER_BYTE;
use rollive_setup::Setup;

use crate::encoding::recording_encoder;

const KBIT: u64 = 1000;

/// Recording bitrate assumed when nothing is recording: the effective video bitrate plus the
/// audio of every recorded track.
pub fn estimate_kbps(setup: &Setup) -> u64 {
    let video = recording_encoder(setup).bitrate_kbps().unwrap_or(0);
    let tracks = setup.recording.track_indexes().len() as u64;
    u64::from(video) + tracks * u64::from(setup.recording.audio_kbps)
}

/// Seconds until `free_bytes` fill at `kbps`; `None` without a bitrate.
pub fn seconds_left(free_bytes: u64, kbps: u64) -> Option<u64> {
    (kbps > 0).then(|| free_bytes * BITS_PER_BYTE / (kbps * KBIT))
}
