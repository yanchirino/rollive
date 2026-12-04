/// How a screen, window or application capture is set up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScreenOptions {
    pub show_cursor: bool,
    /// Leaves Rollive's own windows out of a display capture.
    pub hide_rollive: bool,
    /// Canvas frame rate as numerator / denominator; captures run slightly faster than it.
    pub frame_rate: (u32, u32),
    /// The canvas is HDR, so captures use the wide P3 space in half-float.
    pub hdr: bool,
}

impl Default for ScreenOptions {
    fn default() -> Self {
        Self {
            show_cursor: true,
            hide_rollive: true,
            frame_rate: (60, 1),
            hdr: false,
        }
    }
}
