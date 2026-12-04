use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rollive_setup::{Setup, SetupStore};

const DEBOUNCE: Duration = Duration::from_millis(250);
const THREAD_NAME: &str = "setup-writer";

enum WriterMessage {
    Save(Arc<Setup>),
    Flush(Sender<()>),
}

/// Writes setups on its own thread, keeping only the latest state of a burst of changes.
#[derive(Debug)]
pub struct SetupWriter {
    sender: Option<Sender<WriterMessage>>,
    thread: Option<JoinHandle<()>>,
}

impl SetupWriter {
    pub fn new(store: SetupStore) -> Self {
        let (sender, receiver) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name(THREAD_NAME.into())
            .spawn(move || run(&store, &receiver))
            .ok();
        Self {
            sender: Some(sender),
            thread,
        }
    }

    pub fn save(&self, setup: Arc<Setup>) {
        self.send(WriterMessage::Save(setup));
    }

    /// Blocks until every queued setup is on disk.
    pub fn flush(&self) {
        let (ack, done) = mpsc::channel();
        if self.send(WriterMessage::Flush(ack)) {
            let _ = done.recv();
        }
    }

    fn send(&self, message: WriterMessage) -> bool {
        self.sender
            .as_ref()
            .is_some_and(|sender| sender.send(message).is_ok())
    }
}

impl Drop for SetupWriter {
    fn drop(&mut self) {
        self.sender = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(store: &SetupStore, receiver: &Receiver<WriterMessage>) {
    let mut pending: Option<(Arc<Setup>, Instant)> = None;
    loop {
        let message = match &pending {
            None => match receiver.recv() {
                Ok(message) => message,
                Err(_) => return,
            },
            Some((_, due)) => {
                match receiver.recv_timeout(due.saturating_duration_since(Instant::now())) {
                    Ok(message) => message,
                    Err(RecvTimeoutError::Timeout) => {
                        write(store, pending.take());
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => {
                        write(store, pending.take());
                        return;
                    }
                }
            }
        };
        match message {
            WriterMessage::Save(setup) => {
                let due = match pending.take() {
                    Some((queued, due)) if queued.name == setup.name => due,
                    other => {
                        write(store, other);
                        Instant::now() + DEBOUNCE
                    }
                };
                pending = Some((setup, due));
            }
            WriterMessage::Flush(ack) => {
                write(store, pending.take());
                let _ = ack.send(());
            }
        }
    }
}

fn write(store: &SetupStore, pending: Option<(Arc<Setup>, Instant)>) {
    if let Some((setup, _)) = pending
        && let Err(error) = store.save(&setup)
    {
        tracing::error!(%error, setup = %setup.name, "could not save the setup");
    }
}
