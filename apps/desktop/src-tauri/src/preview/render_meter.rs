use std::collections::VecDeque;
use std::time::{Duration, Instant};

use rollive_media::units;

use super::render_stats::RenderStats;

const WINDOW: Duration = Duration::from_secs(1);
#[allow(clippy::cast_precision_loss, reason = "a thousand is exact")]
const MS_PER_SECOND: f32 = units::MS_PER_SECOND as f32;

/// Measures real frame rate, per-frame render cost and output readback over the last second on
/// the render thread.
#[derive(Debug, Default)]
pub struct RenderMeter {
    frames: VecDeque<(Instant, Duration, Option<Duration>)>,
}

impl RenderMeter {
    /// `readback` is the time spent handing the converted frame to the outputs, when it was.
    pub fn frame(&mut self, start: Instant, work: Duration, readback: Option<Duration>) {
        self.frames.push_back((start, work, readback));
        while self
            .frames
            .front()
            .is_some_and(|(first, ..)| start.duration_since(*first) >= WINDOW)
        {
            self.frames.pop_front();
        }
    }

    #[allow(clippy::cast_precision_loss, reason = "at most a few hundred frames")]
    pub fn stats(&self, rendered_frames: u64, lagged_frames: u64) -> RenderStats {
        RenderStats {
            fps: self.frames.len() as f32,
            render_ms: average_ms(self.frames.iter().map(|(_, work, _)| *work)),
            readback_ms: average_ms(self.frames.iter().filter_map(|(.., readback)| *readback)),
            rendered_frames,
            lagged_frames,
        }
    }
}

#[allow(clippy::cast_precision_loss, reason = "at most a few hundred frames")]
fn average_ms(durations: impl Iterator<Item = Duration>) -> f32 {
    let (total, count) = durations.fold((Duration::ZERO, 0_u32), |(total, count), d| {
        (total + d, count + 1)
    });
    if count == 0 {
        0.0
    } else {
        total.as_secs_f32() * MS_PER_SECOND / count as f32
    }
}
