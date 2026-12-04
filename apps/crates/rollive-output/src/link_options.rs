use rollive_setup::{ReconnectSettings, StreamDelay};

use crate::drop_thresholds::DropThresholds;

/// How every destination link behaves under congestion, drops and delay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LinkOptions {
    pub thresholds: DropThresholds,
    pub reconnect: ReconnectSettings,
    pub delay: StreamDelay,
}
