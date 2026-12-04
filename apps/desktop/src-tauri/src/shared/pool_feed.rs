use rollive_output::{Inbox, InboxItem, OutputError, PoolEvent, Subscription};

use super::pool_task::PoolTask;

/// What a pool worker's thread reads: one inbox with the encoders' packets and the messages sent
/// to it, in order.
#[derive(Debug)]
pub struct PoolFeed<M> {
    pub(super) subscription: Subscription,
    pub(super) inbox: Inbox<M>,
}

impl<M: Send + 'static> PoolFeed<M> {
    pub fn subscription(&self) -> &Subscription {
        &self.subscription
    }

    /// Feeds `task`, waiting for each entry, until the worker is finished or the task fails.
    pub fn drive(&self, task: &mut impl PoolTask<Message = M>) -> Result<(), OutputError> {
        while let Some(item) = self.inbox.recv() {
            match item {
                InboxItem::Event(event) => task.event(event)?,
                InboxItem::Message(message) => task.message(message),
            }
        }
        Ok(())
    }

    /// Leaves the encoders and returns the packets they still handed over.
    pub fn leave(self) -> Vec<PoolEvent> {
        let Self {
            subscription,
            inbox,
        } = self;
        drop(subscription);
        inbox
            .drain()
            .into_iter()
            .filter_map(|item| match item {
                InboxItem::Event(event) => Some(event),
                InboxItem::Message(_) => None,
            })
            .collect()
    }
}
