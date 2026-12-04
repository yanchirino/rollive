use std::sync::Arc;

/// Runs work on the app's main thread, where the page engine lives.
pub type MainThread = Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>;
