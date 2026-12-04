use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RenderStats {
    /// Frames presented during the last second.
    pub fps: f32,
    /// Average time spent composing and presenting one frame during the last second.
    pub render_ms: f32,
    /// Average time spent handing the converted program to the outputs during the last second.
    pub readback_ms: f32,
    /// Frames rendered since the render thread started.
    pub rendered_frames: u64,
    /// Frames skipped because rendering fell behind.
    pub lagged_frames: u64,
}
