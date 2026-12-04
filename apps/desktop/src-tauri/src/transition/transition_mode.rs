use std::time::Instant;

/// Whether a transition runs on its own from `started` or follows the T-bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransitionMode {
    Auto { started: Instant },
    Manual,
}
