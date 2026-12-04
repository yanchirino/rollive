use std::sync::{Arc, Mutex, PoisonError};

use rollive_media::VideoFrame;

use crate::capture_failure::CaptureFailure;

/// Latest-frame mailbox between a capture callback and the render thread; older frames are dropped.
/// It also carries the reason the capture stopped, if it did.
#[derive(Debug, Clone, Default)]
pub struct FrameSlot {
    frame: Arc<Mutex<Option<VideoFrame>>>,
    failure: Arc<Mutex<Option<CaptureFailure>>>,
}

impl FrameSlot {
    pub fn put(&self, frame: VideoFrame) {
        *lock(&self.frame) = Some(frame);
    }

    pub fn take(&self) -> Option<VideoFrame> {
        lock(&self.frame).take()
    }

    pub fn fail(&self, failure: CaptureFailure) {
        *lock(&self.failure) = Some(failure);
    }

    pub fn failure(&self) -> Option<CaptureFailure> {
        lock(&self.failure).clone()
    }
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}
