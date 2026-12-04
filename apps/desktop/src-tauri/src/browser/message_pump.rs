use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use super::main_thread::MainThread;

/// The longest the engine goes without a pass even when it asks for none, so work it never
/// announced still runs.
pub const MAX_PUMP_DELAY: Duration = Duration::from_millis(1000 / 30);

const THREAD_NAME: &str = "rollive-page-pump";

/// Runs the page engine's message loop work on the main thread when the engine asks for it,
/// merging requests that arrive before the pass they ask for.
#[derive(Debug, Clone)]
pub struct MessagePump {
    requests: Sender<Duration>,
}

impl MessagePump {
    pub fn new(main_thread: MainThread, work: fn()) -> Self {
        let (requests, queue) = mpsc::channel::<Duration>();
        thread::Builder::new()
            .name(THREAD_NAME.into())
            .spawn(move || {
                let mut due = Instant::now() + MAX_PUMP_DELAY;
                loop {
                    match queue.recv_timeout(due.saturating_duration_since(Instant::now())) {
                        Ok(delay) => due = due.min(Instant::now() + delay),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                    if Instant::now() >= due {
                        main_thread(Box::new(work));
                        due = Instant::now() + MAX_PUMP_DELAY;
                    }
                }
            })
            .expect("spawning the page pump thread");
        Self { requests }
    }

    /// Asks for a pass after `delay`, or sooner when one is already due.
    pub fn schedule(&self, delay: Duration) {
        let _ = self.requests.send(delay);
    }
}
