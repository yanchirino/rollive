use super::pool_event::PoolEvent;

/// One entry of an output's inbox, in arrival order.
#[derive(Debug)]
pub enum InboxItem<M> {
    Event(PoolEvent),
    Message(M),
}
