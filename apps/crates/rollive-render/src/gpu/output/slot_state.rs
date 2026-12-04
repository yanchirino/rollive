use std::time::Instant;

/// Where a readback slot is in its cycle; the instant is when its frame was rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotState {
    Free,
    /// Its copy is recorded but not yet submitted.
    Recorded(Instant),
    Mapping(Instant),
    /// Handed out; it comes back once the last handle to it is dropped.
    Delivered,
}
