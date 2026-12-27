use std::sync::{Mutex, MutexGuard, PoisonError};

/// The tests share one device, and a poll on another test's thread can claim this test's
/// mapping and run its callback only after this thread's own wait has returned.
static DEVICE: Mutex<()> = Mutex::new(());

pub fn exclusive() -> MutexGuard<'static, ()> {
    DEVICE.lock().unwrap_or_else(PoisonError::into_inner)
}
