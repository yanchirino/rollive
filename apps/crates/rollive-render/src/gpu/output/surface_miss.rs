/// Why a frame's planes are not drawn into a shareable surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceMiss {
    /// Encoders still hold every surface the pool may have, so the frame is skipped.
    #[cfg(target_os = "macos")]
    Exhausted,
    /// No surface fits this platform, format or setting, so the planes are read back.
    Unavailable,
}
