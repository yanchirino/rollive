/// Where the encoder planes are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaneTarget {
    /// Textures copied back to memory, for encoders that read planes on the CPU.
    #[default]
    Readback,
    /// GPU-shareable surfaces hardware encoders read as they are; where the platform or the
    /// format has none, the planes are read back instead.
    Surface,
}
