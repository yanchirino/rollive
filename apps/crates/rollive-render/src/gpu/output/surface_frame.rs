use std::time::Instant;

use rollive_media::{NativeSurface, Picture, PlaneRows};

/// Encoder planes drawn into a GPU-shareable surface the GPU has finished drawing; the surface
/// goes back to its pool once the last handle is dropped.
#[derive(Debug, Clone)]
pub struct SurfaceFrame {
    pub(super) surface: NativeSurface,
    pub(super) size: (u32, u32),
    pub(super) rendered: Instant,
}

impl SurfaceFrame {
    /// When the frame was rendered, one tick before it is handed out.
    pub fn rendered(&self) -> Instant {
        self.rendered
    }
}

impl Picture for SurfaceFrame {
    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn plane(&self, _index: usize, _row: usize) -> Option<PlaneRows<'_>> {
        None
    }

    fn surface(&self) -> Option<&NativeSurface> {
        Some(&self.surface)
    }
}
