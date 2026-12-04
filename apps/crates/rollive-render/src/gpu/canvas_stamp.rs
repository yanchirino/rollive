use crate::layout::Draw;

/// The draws a canvas was last rendered from and the picture version of each one's source;
/// an equal stamp means rendering again would paint the same pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct CanvasStamp {
    pub draws: Vec<Draw>,
    pub pictures: Vec<u64>,
}
