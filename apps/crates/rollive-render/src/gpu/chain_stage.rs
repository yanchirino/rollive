/// Which picture a filter chain currently holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChainStage {
    /// The source as uploaded.
    #[default]
    Source,
    /// One of the two ping-pong targets.
    Target(usize),
    /// The frame a render delay shows.
    Delay(usize),
}
