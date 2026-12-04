use rollive_render::Rect;

/// A label to draw at the bottom of a multiview cell.
#[derive(Debug, Clone, PartialEq)]
pub struct LabelSpot {
    pub text: String,
    pub cell: Rect,
}
