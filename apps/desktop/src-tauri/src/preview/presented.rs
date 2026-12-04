use super::layout::PreviewLayout;

/// What the windows showed when last presented; while idle, an equal state is not presented
/// again.
#[derive(Debug, Clone, PartialEq)]
pub struct Presented {
    pub revision: u64,
    pub size: (u32, u32),
    pub layout: PreviewLayout,
    pub projectors: Vec<(String, PreviewLayout)>,
}
