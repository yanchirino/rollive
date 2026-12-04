use std::sync::Arc;
use std::time::Instant;

use rollive_media::{Picture, PlaneRows, VideoPlanes};

use super::readback_slot::ReadbackSlot;

/// A converted frame still mapped in its readback slot; the slot goes back to the ring once the
/// last handle is dropped.
#[derive(Debug, Clone)]
pub struct MappedFrame {
    // Declared before `slot` so the views are gone by the time the ring sees the slot released.
    pub(super) views: Arc<[wgpu::BufferView]>,
    pub(super) slot: Arc<ReadbackSlot>,
    pub(super) size: (u32, u32),
    pub(super) rendered: Instant,
}

impl MappedFrame {
    /// When the frame was rendered, one tick before it is handed out.
    pub fn rendered(&self) -> Instant {
        self.rendered
    }

    /// The planes copied out with their rows packed tight.
    pub fn planes(&self) -> VideoPlanes {
        VideoPlanes {
            width: self.size.0,
            height: self.size.1,
            planes: self.slot.tight(&self.views),
        }
    }
}

impl Picture for MappedFrame {
    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn plane(&self, index: usize, _row: usize) -> Option<PlaneRows<'_>> {
        Some(PlaneRows {
            data: self.views.get(index)?,
            stride: self.slot.stride(index)?,
        })
    }
}
