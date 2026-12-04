use std::sync::mpsc::SendError;
use std::thread::{self, JoinHandle};

use rollive_output::{EncoderPool, Inbox, OutputError, OutputRequest, Poster};

use super::pool_feed::PoolFeed;

/// Media time an output may fall behind its encoders before they wait for it.
const QUEUE_MS: u64 = 3_000;

/// An output on its own thread reading the shared encoders' packets for its request.
#[derive(Debug)]
pub struct PoolWorker<M, R> {
    poster: Poster<M>,
    thread: JoinHandle<R>,
    fallback: bool,
}

impl<M: Send + 'static, R: Send + 'static> PoolWorker<M, R> {
    pub fn spawn(
        pool: &EncoderPool,
        request: &OutputRequest,
        work: impl FnOnce(PoolFeed<M>) -> R + Send + 'static,
    ) -> Result<Self, OutputError> {
        let inbox = Inbox::new(QUEUE_MS);
        let poster = inbox.poster();
        let subscription = pool.subscribe(request, &inbox)?;
        let fallback = subscription.fallback();
        let feed = PoolFeed {
            subscription,
            inbox,
        };
        Ok(Self {
            poster,
            thread: thread::spawn(move || work(feed)),
            fallback,
        })
    }

    pub fn fallback(&self) -> bool {
        self.fallback
    }

    /// Whether the encoders had to wait for this output since it last caught up.
    pub fn is_stalled(&self) -> bool {
        self.poster.is_stalled()
    }

    pub fn queued_ms(&self) -> u64 {
        self.poster.queued_ms()
    }

    pub fn send(&self, message: M) -> Result<(), SendError<M>> {
        self.poster.post(message).map_err(SendError)
    }

    /// Stops taking messages and waits for the thread to wrap up.
    pub fn finish(self) -> thread::Result<R> {
        let Self { poster, thread, .. } = self;
        drop(poster);
        thread.join()
    }
}
