use std::collections::HashMap;

use rollive_audio::{FilterChain, Tap, apply_balance, apply_gain, apply_mono, channel_peaks};
use rollive_scene::SourceId;
use rollive_setup::Setup;

/// Stereo blocks at the engine rate after each source's processing chain.
pub type Processed = Vec<(SourceId, Vec<f32>)>;

/// Per-source filter state kept between engine ticks.
#[derive(Debug, Default)]
pub struct Chains {
    chains: HashMap<SourceId, FilterChain>,
    input_peaks: HashMap<SourceId, [f32; 2]>,
}

impl Chains {
    /// The source's audio filters, then balance, mono and fader, on one tick of raw stereo.
    pub fn process(&mut self, raw: &[(SourceId, Vec<f32>)], setup: &Setup, rate: u32) -> Processed {
        self.chains
            .retain(|id, _| raw.iter().any(|(source, _)| source == id));
        self.input_peaks
            .retain(|id, _| raw.iter().any(|(source, _)| source == id));
        raw.iter()
            .map(|(id, block)| {
                let settings = setup.audio.source(*id);
                let chain = self.chains.entry(*id).or_default();
                let filters = setup.scenes.source(*id).map_or(&[][..], |s| &s.filters);
                chain.sync(filters, rate);
                let mut stereo = block.clone();
                chain.process(&mut stereo, raw);
                let peaks = self.input_peaks.entry(*id).or_default();
                for (peak, now) in peaks.iter_mut().zip(channel_peaks(&stereo)) {
                    *peak = peak.max(now);
                }
                apply_balance(&mut stereo, settings.balance);
                if settings.mono {
                    apply_mono(&mut stereo);
                }
                apply_gain(&mut stereo, settings.volume_db, settings.muted);
                (*id, stereo)
            })
            .collect()
    }

    /// What each monitor filter copied during the last [`Self::process`].
    pub fn taps(&self) -> impl Iterator<Item = Tap<'_>> {
        self.chains.values().flat_map(FilterChain::taps)
    }

    /// Each source's loudest pre-fader sample per channel since the last call.
    pub fn take_input_peaks(&mut self) -> HashMap<SourceId, [f32; 2]> {
        std::mem::take(&mut self.input_peaks)
    }
}
