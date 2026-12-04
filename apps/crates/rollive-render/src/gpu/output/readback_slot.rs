use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use rollive_setup::PlaneShape;

use super::super::device::Gpu;
use super::super::readback::Readback;

/// One frame's worth of plane buffers, mapped together.
#[derive(Debug)]
pub struct ReadbackSlot {
    planes: Vec<Readback>,
    outstanding: Arc<AtomicUsize>,
    failed: Arc<AtomicBool>,
}

impl ReadbackSlot {
    pub fn new(gpu: &Gpu, shapes: &[PlaneShape]) -> Self {
        Self {
            planes: shapes
                .iter()
                .map(|shape| Readback::new(gpu, shape.row_bytes(), shape.height))
                .collect(),
            outstanding: Arc::new(AtomicUsize::new(0)),
            failed: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Records copying each plane texture into its buffer.
    pub fn copy(&self, encoder: &mut wgpu::CommandEncoder, textures: &[&wgpu::Texture]) {
        for (plane, texture) in self.planes.iter().zip(textures) {
            plane.copy(encoder, texture);
        }
    }

    /// Maps every plane once the submitted copies are done.
    pub fn map(&self) {
        self.outstanding.store(self.planes.len(), Ordering::Release);
        self.failed.store(false, Ordering::Release);
        for plane in &self.planes {
            let (outstanding, failed) = (Arc::clone(&self.outstanding), Arc::clone(&self.failed));
            plane.map(move |ok| {
                if !ok {
                    failed.store(true, Ordering::Release);
                }
                outstanding.fetch_sub(1, Ordering::AcqRel);
            });
        }
    }

    /// `None` while a plane is still mapping, then whether every plane mapped.
    pub fn mapped(&self) -> Option<bool> {
        (self.outstanding.load(Ordering::Acquire) == 0)
            .then(|| !self.failed.load(Ordering::Acquire))
    }

    /// A view of every mapped plane, in plane order.
    pub fn views(&self) -> Option<Vec<wgpu::BufferView>> {
        self.planes.iter().map(Readback::view).collect()
    }

    pub fn stride(&self, plane: usize) -> Option<usize> {
        self.planes.get(plane).map(Readback::stride)
    }

    /// The meaningful bytes of `views` with their rows packed tight.
    pub fn tight(&self, views: &[wgpu::BufferView]) -> Vec<Vec<u8>> {
        self.planes
            .iter()
            .zip(views)
            .map(|(plane, view)| plane.tight(view))
            .collect()
    }

    pub fn unmap(&self) {
        for plane in &self.planes {
            plane.unmap();
        }
    }
}
