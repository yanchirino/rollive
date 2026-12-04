/// Whether a colour table maps each channel on its own or the whole colour at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LutDim {
    /// One curve per channel, `size` entries long.
    D1,
    /// A `size`³ cube, red varying fastest, then green, then blue.
    D3,
}
