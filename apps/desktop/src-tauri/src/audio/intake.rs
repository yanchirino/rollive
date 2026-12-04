use std::collections::HashMap;

use rollive_audio::{Buffering, SourceBuffers, SourceResampler};
use rollive_media::{AudioBlock, units};
use rollive_scene::{Source, SourceId};
use rollive_setup::Setup;

const MS_PER_SECOND: i64 = units::MS_PER_SECOND.cast_signed();
const SMOOTHING_MS: i64 = 70;

/// Raw source audio on its way to the mix: resampled per source, placed on the engine clock at its
/// arrival plus the source's sync offset and async video delay, and cut into ticks.
#[allow(missing_debug_implementations, reason = "holds libav resamplers")]
pub struct Intake {
    rate: u32,
    resamplers: HashMap<SourceId, SourceResampler>,
    buffers: SourceBuffers,
}

impl Intake {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            resamplers: HashMap::new(),
            buffers: SourceBuffers::new(SMOOTHING_MS * i64::from(rate) / MS_PER_SECOND),
        }
    }

    /// Adds what each source delivered by engine-clock frame `now`.
    pub fn push(&mut self, blocks: &[(SourceId, AudioBlock)], setup: &Setup, now: i64) {
        self.buffers
            .set_limits(Buffering::new(setup.audio.options.low_latency));
        for (id, block) in blocks {
            let stereo = self
                .resamplers
                .entry(*id)
                .or_default()
                .process(block, self.rate);
            let delay = setup.scenes.source(*id).map_or(0, Source::async_delay_ms);
            let offset_ms = i64::from(setup.audio.source(*id).sync_offset_ms) + i64::from(delay);
            let offset = offset_ms * i64::from(self.rate) / MS_PER_SECOND;
            self.buffers.push(*id, now + offset, &stereo);
        }
        self.resamplers
            .retain(|id, _| setup.scenes.source(*id).is_ok());
        self.buffers.retain(|id| setup.scenes.source(id).is_ok());
    }

    pub fn tick(&mut self, tick_end: i64) -> Vec<(SourceId, Vec<f32>)> {
        self.buffers.tick(tick_end)
    }
}
