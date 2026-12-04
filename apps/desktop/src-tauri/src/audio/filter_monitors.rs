use std::collections::HashMap;

use rollive_audio::Tap;
use rollive_scene::FilterId;

use super::monitor::Monitor;

/// The output device of each monitor filter heard this tick; a filter that stops tapping (turned
/// off, removed or off air) closes its device.
#[derive(Default)]
#[allow(missing_debug_implementations, reason = "holds libav resamplers")]
pub struct FilterMonitors {
    monitors: HashMap<FilterId, Monitor>,
}

impl FilterMonitors {
    pub fn play<'a>(&mut self, taps: impl IntoIterator<Item = Tap<'a>>, rate: u32) {
        let taps: Vec<Tap> = taps.into_iter().collect();
        self.monitors
            .retain(|id, _| taps.iter().any(|tap| tap.filter == *id));
        for tap in taps {
            let monitor = self.monitors.entry(tap.filter).or_default();
            monitor.sync(tap.device, true);
            monitor.play(tap.stereo, rate);
        }
    }

    pub fn clear(&mut self) {
        self.monitors.clear();
    }

    pub fn filters(&self) -> impl Iterator<Item = FilterId> + '_ {
        self.monitors.keys().copied()
    }
}
