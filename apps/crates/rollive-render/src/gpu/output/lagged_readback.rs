use std::time::Instant;

use rollive_setup::PlaneShape;

use super::super::device::Gpu;
use super::readback_ring::ReadbackRing;
use super::readout::Readout;

/// A readback ring that hands each frame out on the step after it was recorded. A skipped step
/// or a new `key` (size, plane layout) starts over, so the step after it comes back empty.
#[derive(Debug)]
pub struct LaggedReadback<K> {
    gpu: Gpu,
    ring: Option<ReadbackRing>,
    last: Option<(u64, K)>,
}

impl<K: Copy + PartialEq> LaggedReadback<K> {
    pub fn new(gpu: &Gpu) -> Self {
        Self {
            gpu: gpu.clone(),
            ring: None,
            last: None,
        }
    }

    /// Starts `step` with `key` and hands out what became of the frame recorded on the previous
    /// step, once mapped.
    pub fn begin(&mut self, step: u64, key: K) -> Option<Readout> {
        let follows = self
            .last
            .is_some_and(|(last, previous)| last + 1 == step && previous == key);
        self.last = Some((step, key));
        if !follows {
            self.ring = None;
        }
        self.gpu.device.poll(wgpu::PollType::Poll).ok()?;
        self.ring.as_mut().and_then(ReadbackRing::take_ready)
    }

    /// Records copying the plane `textures` of a `size` frame laid out as `shapes`.
    pub fn record(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        size: (u32, u32),
        shapes: &[PlaneShape],
        textures: &[&wgpu::Texture],
    ) {
        self.ring
            .get_or_insert_with(|| ReadbackRing::new(&self.gpu, size, shapes))
            .record(encoder, textures, Instant::now());
    }

    /// Starts mapping what the submit that just went out copied.
    pub fn submitted(&mut self) {
        if let Some(ring) = &mut self.ring {
            ring.submitted();
        }
    }
}
