use rollive_media::units::ms_to_frames;

/// Sound steps whose stamps land this close to the previous end continue it exactly, so rounding
/// never leaves a click between them.
const CONTIGUOUS_FRAMES: u64 = 96;

/// The frame a sound step stamped `at_ms` starts at, snapped to `previous_end` when that is close.
pub fn audio_start(at_ms: u64, previous_end: Option<u64>) -> u64 {
    let start = ms_to_frames(at_ms);
    match previous_end {
        Some(end) if end.abs_diff(start) <= CONTIGUOUS_FRAMES => end,
        _ => start,
    }
}
