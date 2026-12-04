use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks `value`, recovering it when another thread panicked while holding it.
pub(crate) fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}
