use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether the user turned the virtual camera on.
#[derive(Debug, Clone, Default)]
pub struct VirtualCameraHandle(Arc<AtomicBool>);

impl VirtualCameraHandle {
    pub fn is_on(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub fn set_on(&self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }
}
