use std::collections::HashMap;

use rollive_media::units::{AUDIO_RATE, STEREO};
use rollive_scene::SourceId;

use crate::buffering::{Buffering, TICK_FRAMES};
use crate::source_buffer::SourceBuffer;

#[allow(clippy::cast_possible_wrap, reason = "a tick is 1024 frames")]
const TICK: i64 = TICK_FRAMES as i64;
/// How long every source must arrive on time before the mix gives buffering back.
const SETTLE_FRAMES: i64 = 10 * AUDIO_RATE as i64;

/// Aligns every source on the engine clock and cuts the mix into ticks. Audio that arrives for
/// time already mixed makes the mix lag one or more ticks more, up to the buffering limit; once
/// every source has arrived on time for a while, the lag the sources no longer need is given back
/// one tick at a time.
#[derive(Debug)]
pub struct SourceBuffers {
    buffers: HashMap<SourceId, SourceBuffer>,
    ticks: u32,
    mixed_to: i64,
    smoothing: i64,
    limits: Buffering,
    calm_since: Option<i64>,
    /// The least audio any source had queued past the mix since `calm_since`, which starts at the
    /// first tick mixed with the current lag.
    headroom: i64,
    retiring: u32,
}

impl SourceBuffers {
    /// `smoothing` is the arrival jitter, in frames, still treated as contiguous audio.
    pub fn new(smoothing: i64) -> Self {
        Self {
            buffers: HashMap::new(),
            ticks: 0,
            mixed_to: i64::MIN,
            smoothing,
            limits: Buffering::new(false),
            calm_since: None,
            headroom: i64::MAX,
            retiring: 0,
        }
    }

    /// Ticks the mix currently lags real time.
    pub const fn ticks(&self) -> u32 {
        self.ticks
    }

    pub fn set_limits(&mut self, limits: Buffering) {
        self.limits = limits;
        self.ticks = if limits.fixed {
            limits.max_ticks
        } else {
            self.ticks.min(limits.max_ticks)
        };
    }

    pub fn push(&mut self, source: SourceId, end: i64, stereo: &[f32]) {
        let start = self
            .buffers
            .entry(source)
            .or_default()
            .push(end, stereo, self.smoothing);
        if self.limits.fixed {
            return;
        }
        if start < self.mixed_to {
            let late = u32::try_from((self.mixed_to - start + TICK - 1) / TICK).unwrap_or(u32::MAX);
            self.ticks = self.ticks.saturating_add(late).min(self.limits.max_ticks);
            self.calm_since = None;
            self.retiring = 0;
            self.headroom = i64::MAX;
        } else if self.calm_since.is_some() {
            self.headroom = self.headroom.min(start - self.mixed_to);
        }
    }

    pub fn retain(&mut self, keep: impl Fn(SourceId) -> bool) {
        self.buffers.retain(|id, _| keep(*id));
    }

    /// The tick of every source that plays `ticks()` ticks before the clock reaches `tick_end`.
    pub fn tick(&mut self, tick_end: i64) -> Vec<(SourceId, Vec<f32>)> {
        let from = tick_end - (i64::from(self.ticks) + 1) * TICK;
        if !self.retire(tick_end) {
            self.mixed_to = from + TICK;
            return self
                .buffers
                .iter_mut()
                .map(|(id, buffer)| (*id, buffer.take(from)))
                .collect();
        }
        self.mixed_to = from + 2 * TICK;
        self.buffers
            .iter_mut()
            .map(|(id, buffer)| {
                let due = buffer.take(from);
                (*id, crossfade(&due, &buffer.take(from + TICK)))
            })
            .collect()
    }

    /// Whether this tick gives one tick of lag back: the sources' spare audio, measured over a
    /// calm window, is retired tick by tick.
    fn retire(&mut self, tick_end: i64) -> bool {
        if self.limits.fixed || self.ticks == 0 {
            self.calm_since = None;
            self.retiring = 0;
            self.headroom = i64::MAX;
            return false;
        }
        let since = *self.calm_since.get_or_insert(tick_end);
        if self.retiring == 0 && tick_end - since >= SETTLE_FRAMES {
            let spare = u32::try_from(self.headroom / TICK).unwrap_or(u32::MAX);
            self.retiring = spare.min(self.ticks);
            self.calm_since = Some(tick_end);
        }
        if self.retiring == 0 {
            return false;
        }
        self.retiring -= 1;
        self.ticks -= 1;
        if self.retiring == 0 {
            self.calm_since = Some(tick_end);
            self.headroom = i64::MAX;
        }
        true
    }
}

/// Skips a tick without a click: fades from the tick due now into the one after it.
fn crossfade(due: &[f32], next: &[f32]) -> Vec<f32> {
    #[allow(clippy::cast_precision_loss, reason = "a tick is 1024 frames")]
    let span = TICK_FRAMES as f32;
    let (due, _) = due.as_chunks::<STEREO>();
    let (next, _) = next.as_chunks::<STEREO>();
    due.iter()
        .zip(next)
        .enumerate()
        .flat_map(|(frame, (due, next))| {
            #[allow(clippy::cast_precision_loss, reason = "a tick is 1024 frames")]
            let weight = frame as f32 / span;
            std::array::from_fn::<f32, STEREO, _>(|side| {
                due[side] + (next[side] - due[side]) * weight
            })
        })
        .collect()
}
