/// What the playing side asks of a decode thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    /// Decode from `ms` on, for feed generation `generation`.
    Seek {
        ms: u64,
        generation: u64,
    },
    SetLooped(bool),
}
