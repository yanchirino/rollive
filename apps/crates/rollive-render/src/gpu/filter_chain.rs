use std::time::Duration;

use rollive_scene::FilterKind;

use super::chain_context::ChainContext;
use super::chain_key::ChainKey;
use super::chain_stage::ChainStage;
use super::delay_line::DelayLine;
use super::filter_params::advance_scroll;
use super::format::render_usage;
use super::texture_slot::TextureSlot;

/// One source's filter chain: ping-pong targets sized per pass, a frame queue per render delay,
/// the offset of each scroll filter and the key of the last run, kept across frames.
#[derive(Debug, Default)]
pub struct FilterChain {
    targets: [Option<TextureSlot>; 2],
    output: ChainStage,
    delays: Vec<DelayLine>,
    scrolls: Vec<[f32; 2]>,
    last: Option<Duration>,
    key: Option<ChainKey>,
}

impl FilterChain {
    /// Runs `input` through `filters` at clock time `now`, unless `key` matches the last run and
    /// no filter moves with the clock; whether it ran comes back. A render delay holds the
    /// picture back at its place in the chain.
    pub fn run(
        &mut self,
        context: &mut ChainContext<'_>,
        input: &TextureSlot,
        filters: &[&FilterKind],
        key: Option<ChainKey>,
        now: Duration,
    ) -> bool {
        let key = key.filter(|_| !filters.iter().any(|kind| kind.is_time_based()));
        if key.is_some() && key == self.key {
            return false;
        }
        self.key = key;
        let ChainContext {
            encoder,
            pipeline,
            slot,
            canvas,
            format,
            hdr_white_nits,
        } = context;
        let seconds = self
            .last
            .map_or(0.0, |last| now.saturating_sub(last).as_secs_f32());
        self.last = Some(now);
        let mut stage = ChainStage::Source;
        let (mut delays, mut scrolls) = (0, 0);
        for kind in filters {
            let current = self.picture(stage, input).texture.clone();
            let size = (current.width(), current.height());
            if let FilterKind::RenderDelay { ms } = **kind {
                if self.delays.len() == delays {
                    self.delays.push(DelayLine::default());
                }
                let line = &mut self.delays[delays];
                delays += 1;
                if ms == 0 {
                    *line = DelayLine::default();
                    continue;
                }
                let delay = Duration::from_millis(u64::from(ms));
                line.hold(encoder, &current, now, delay, slot);
                stage = ChainStage::Delay(delays - 1);
                continue;
            }
            let mut offset = [0.0; 2];
            if matches!(kind, FilterKind::Scroll { .. }) {
                if self.scrolls.len() == scrolls {
                    self.scrolls.push([0.0; 2]);
                }
                offset = advance_scroll(kind, size, self.scrolls[scrolls], seconds);
                self.scrolls[scrolls] = offset;
                scrolls += 1;
            }
            let Some(pass) = pipeline.prepare(kind, size, *canvas, offset, *hdr_white_nits) else {
                continue;
            };
            let next = match stage {
                ChainStage::Target(i) => 1 - i,
                ChainStage::Source | ChainStage::Delay(_) => 0,
            };
            let target = match &self.targets[next] {
                Some(target)
                    if target.size() == pass.output_size && target.texture.format() == *format =>
                {
                    target
                }
                _ => self.targets[next].insert(slot(pass.output_size, render_usage(), *format)),
            };
            pipeline.encode(encoder, kind, &pass, &current, &target.texture);
            stage = ChainStage::Target(next);
        }
        self.delays.truncate(delays);
        self.scrolls.truncate(scrolls);
        self.output = stage;
        true
    }

    /// The picture the chain hands to the scene, `source` when no pass ran.
    pub fn output<'a>(&'a self, source: &'a TextureSlot) -> &'a TextureSlot {
        self.picture(self.output, source)
    }

    fn picture<'a>(&'a self, stage: ChainStage, source: &'a TextureSlot) -> &'a TextureSlot {
        match stage {
            ChainStage::Source => None,
            ChainStage::Target(i) => self.targets[i].as_ref(),
            ChainStage::Delay(i) => self.delays.get(i).and_then(DelayLine::shown),
        }
        .unwrap_or(source)
    }
}
