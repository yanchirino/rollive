use rollive_render::Canvas;
use rollive_setup::OutputCanvas;

/// The textures one output canvas switches scenes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwitchCanvases {
    pub program: Canvas,
    pub outgoing: Canvas,
    pub incoming: Canvas,
}

impl From<OutputCanvas> for SwitchCanvases {
    fn from(canvas: OutputCanvas) -> Self {
        match canvas {
            OutputCanvas::Main => Self {
                program: Canvas::Program,
                outgoing: Canvas::Outgoing,
                incoming: Canvas::Incoming,
            },
            OutputCanvas::Vertical => Self {
                program: Canvas::Vertical,
                outgoing: Canvas::VerticalOutgoing,
                incoming: Canvas::VerticalIncoming,
            },
        }
    }
}
