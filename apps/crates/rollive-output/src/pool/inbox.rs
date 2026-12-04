use std::sync::Arc;

use super::inbox_item::InboxItem;
use super::inbox_queue::InboxQueue;
use super::packet_sink::PacketSink;
use super::poster::Poster;

/// The single queue an output reads: its encoders' events and its own messages, in order. Queued
/// packets are bounded by the media time they span; a full inbox makes the encoders wait rather
/// than lose packets. Dropping it discards what is left.
#[derive(Debug)]
pub struct Inbox<M>(Arc<InboxQueue<M>>);

impl<M: Send + 'static> Inbox<M> {
    pub fn new(capacity_ms: u64) -> Self {
        Self(Arc::new(InboxQueue::new(capacity_ms)))
    }

    pub fn poster(&self) -> Poster<M> {
        Poster(Arc::clone(&self.0))
    }

    /// The next entry, waiting for one; `None` once the poster is gone and what it posted before
    /// has been read.
    pub fn recv(&self) -> Option<InboxItem<M>> {
        self.0.recv()
    }

    /// Everything queued now, without waiting.
    pub fn drain(&self) -> Vec<InboxItem<M>> {
        self.0.drain()
    }

    pub fn is_stalled(&self) -> bool {
        self.0.is_stalled()
    }

    pub(crate) fn sink(&self) -> Arc<dyn PacketSink> {
        Arc::clone(&self.0) as Arc<dyn PacketSink>
    }
}

impl<M> Drop for Inbox<M> {
    fn drop(&mut self) {
        self.0.end();
    }
}
