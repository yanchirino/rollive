use super::pool_event::PoolEvent;

/// Where a shared encoder hands one output its events.
pub trait PacketSink: Send + Sync {
    /// Queues `event`, waiting while the output's queue is full unless it was released.
    fn send(&self, event: PoolEvent);
    /// Stops making encoders wait: the output is leaving and reads nothing until it has left.
    fn release(&self);
}
