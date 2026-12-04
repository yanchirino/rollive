use std::collections::VecDeque;
use std::time::Duration;

use super::chain_context::MakeSlot;
use super::texture_slot::TextureSlot;

/// Upper bound on held frames so a long delay at a high frame rate cannot exhaust GPU memory.
pub const MAX_FRAMES: usize = 64;

/// Timestamped copies of a picture; the front is what the chain continues with.
#[derive(Debug, Default)]
pub struct DelayLine {
    pub frames: VecDeque<(Duration, TextureSlot)>,
    pub spare: Vec<TextureSlot>,
}

impl DelayLine {
    /// Queues a copy of `current` taken at `now` and drops what `delay` no longer shows.
    pub fn hold(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        current: &wgpu::Texture,
        now: Duration,
        delay: Duration,
        slot: MakeSlot<'_>,
    ) {
        let size = (current.width(), current.height());
        if self.frames.front().is_some_and(|(_, held)| {
            held.size() != size || held.texture.format() != current.format()
        }) {
            self.frames.clear();
            self.spare.clear();
        }
        let copy = self.spare.pop().unwrap_or_else(|| {
            slot(
                size,
                wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                current.format(),
            )
        });
        encoder.copy_texture_to_texture(
            current.as_image_copy(),
            copy.texture.as_image_copy(),
            current.size(),
        );
        self.frames.push_back((now, copy));
        self.advance(now, delay);
    }

    /// Recycles frames that a newer one already covers at `now - delay`.
    pub fn advance(&mut self, now: Duration, delay: Duration) {
        let due = now.saturating_sub(delay);
        while self.frames.len() > MAX_FRAMES || (self.frames.len() > 1 && self.frames[1].0 <= due) {
            if let Some((_, slot)) = self.frames.pop_front() {
                self.spare.push(slot);
            }
        }
    }

    pub fn shown(&self) -> Option<&TextureSlot> {
        self.frames.front().map(|(_, slot)| slot)
    }
}
