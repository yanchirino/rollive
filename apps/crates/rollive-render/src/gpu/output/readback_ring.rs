use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Instant;

use rollive_setup::PlaneShape;

use super::super::device::Gpu;
use super::mapped_frame::MappedFrame;
use super::readback_slot::ReadbackSlot;
use super::readout::Readout;
use super::slot_state::SlotState;

/// One frame being copied, one waiting to be mapped and one held by a consumer.
const SLOTS: usize = 3;
/// Room for consumers that queue frames or keep them referenced while encoding, before a frame
/// has to be skipped.
const MAX_SLOTS: usize = 8;

/// Persistent readback slots for one output size and plane layout. Each frame is copied into a
/// free slot and mapped after its submit; the oldest mapped frame is handed out without waiting.
/// The ring grows while consumers hold every slot, up to `MAX_SLOTS`.
#[derive(Debug)]
pub struct ReadbackRing {
    gpu: Gpu,
    size: (u32, u32),
    shapes: Vec<PlaneShape>,
    slots: Vec<Arc<ReadbackSlot>>,
    states: Vec<SlotState>,
    /// Recorded frames in order; `None` for one skipped because no slot was free.
    order: VecDeque<Option<usize>>,
}

impl ReadbackRing {
    pub fn new(gpu: &Gpu, size: (u32, u32), shapes: &[PlaneShape]) -> Self {
        Self {
            gpu: gpu.clone(),
            size,
            shapes: shapes.to_vec(),
            slots: (0..SLOTS)
                .map(|_| Arc::new(ReadbackSlot::new(gpu, shapes)))
                .collect(),
            states: vec![SlotState::Free; SLOTS],
            order: VecDeque::with_capacity(MAX_SLOTS),
        }
    }

    /// Records copying the plane `textures` rendered at `rendered`, or a skip when consumers
    /// hold every slot the ring may have.
    pub fn record(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        textures: &[&wgpu::Texture],
        rendered: Instant,
    ) {
        for (slot, state) in self.slots.iter().zip(&mut self.states) {
            if *state == SlotState::Delivered && Arc::strong_count(slot) == 1 {
                slot.unmap();
                *state = SlotState::Free;
            }
        }
        let free = self.states.iter().position(|s| *s == SlotState::Free);
        let Some(index) = free.or_else(|| self.grow()) else {
            self.order.push_back(None);
            return;
        };
        self.slots[index].copy(encoder, textures);
        self.states[index] = SlotState::Recorded(rendered);
        self.order.push_back(Some(index));
    }

    fn grow(&mut self) -> Option<usize> {
        if self.slots.len() >= MAX_SLOTS {
            return None;
        }
        self.slots
            .push(Arc::new(ReadbackSlot::new(&self.gpu, &self.shapes)));
        self.states.push(SlotState::Free);
        Some(self.slots.len() - 1)
    }

    /// Starts mapping the slots whose copies were just submitted.
    pub fn submitted(&mut self) {
        for (slot, state) in self.slots.iter().zip(&mut self.states) {
            if let SlotState::Recorded(rendered) = *state {
                slot.map();
                *state = SlotState::Mapping(rendered);
            }
        }
    }

    /// The oldest frame once it is mapped; the device must have been polled for its callbacks.
    pub fn take_ready(&mut self) -> Option<Readout> {
        let Some(index) = *self.order.front()? else {
            self.order.pop_front();
            return Some(Readout::Skipped);
        };
        let SlotState::Mapping(rendered) = self.states[index] else {
            return None;
        };
        let mapped = self.slots[index].mapped()?;
        self.order.pop_front();
        let views = mapped.then(|| self.slots[index].views()).flatten();
        let Some(views) = views else {
            self.slots[index] = Arc::new(ReadbackSlot::new(&self.gpu, &self.shapes));
            self.states[index] = SlotState::Free;
            return None;
        };
        self.states[index] = SlotState::Delivered;
        Some(Readout::Frame(MappedFrame {
            views: views.into(),
            slot: Arc::clone(&self.slots[index]),
            size: self.size,
            rendered,
        }))
    }
}
