/// Frames mixed per engine tick.
pub const TICK_FRAMES: usize = 1024;
const MAX_TICKS: u32 = 45;
const LOW_LATENCY_TICKS: u32 = 1;

/// How far the mix may lag real time to wait for late sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Buffering {
    pub max_ticks: u32,
    /// Low latency keeps the lag at `max_ticks` instead of growing it on demand.
    pub fixed: bool,
}

impl Buffering {
    pub const fn new(low_latency: bool) -> Self {
        if low_latency {
            Self {
                max_ticks: LOW_LATENCY_TICKS,
                fixed: true,
            }
        } else {
            Self {
                max_ticks: MAX_TICKS,
                fixed: false,
            }
        }
    }
}
