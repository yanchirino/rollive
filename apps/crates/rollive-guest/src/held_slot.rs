use std::time::Instant;

/// A slot kept for a guest who dropped out, so they get it back if they return in time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldSlot {
    pub token: String,
    pub slot: u8,
    pub until: Instant,
}
