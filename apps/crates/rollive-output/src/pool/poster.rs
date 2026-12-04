use std::sync::Arc;

use super::inbox_queue::InboxQueue;

/// The sending half of an inbox for the output's own messages; dropping it closes the inbox once
/// what was posted before has been read.
#[derive(Debug)]
pub struct Poster<M>(pub(super) Arc<InboxQueue<M>>);

impl<M> Poster<M> {
    /// Queues `message` without waiting; gives it back when the inbox's reader is gone.
    pub fn post(&self, message: M) -> Result<(), M> {
        self.0.post(message)
    }

    /// Whether encoders had to wait for this output since its queue last emptied.
    pub fn is_stalled(&self) -> bool {
        self.0.is_stalled()
    }

    /// Media time of the packets waiting in this output's queue.
    pub fn queued_ms(&self) -> u64 {
        self.0.queued_ms()
    }
}

impl<M> Drop for Poster<M> {
    fn drop(&mut self) {
        self.0.close();
    }
}
