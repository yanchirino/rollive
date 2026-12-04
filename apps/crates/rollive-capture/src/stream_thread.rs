use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::error::CaptureError;

const POLL: Duration = Duration::from_millis(50);

/// cpal streams are not `Send`, so each one lives on its own thread until `running` is cleared.
pub fn spawn<T: Send + 'static>(
    open: impl FnOnce() -> Result<(cpal::Stream, T), CaptureError> + Send + 'static,
) -> Result<(T, Arc<AtomicBool>), CaptureError> {
    let running = Arc::new(AtomicBool::new(true));
    let alive = running.clone();
    let (ready, started) = mpsc::channel();
    thread::spawn(move || match open() {
        Ok((_stream, value)) => {
            let _ = ready.send(Ok(value));
            while alive.load(Ordering::Relaxed) {
                thread::sleep(POLL);
            }
        }
        Err(error) => {
            let _ = ready.send(Err(error));
        }
    });
    let value = started.recv().map_err(CaptureError::backend)??;
    Ok((value, running))
}
