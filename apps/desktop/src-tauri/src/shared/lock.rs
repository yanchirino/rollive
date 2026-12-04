use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks `value`, recovering the data when a panicking holder poisoned it.
pub fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}
