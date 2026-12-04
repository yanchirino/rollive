use super::canvas::Canvas;
use crate::layout::Rect;

/// One layer of a presented frame, painted in order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Present {
    /// Solid packed `0xRRGGBBAA` colour.
    Fill(u32, Rect),
    /// A canvas stretched over the first rectangle, painted only inside the second if given.
    Canvas(Canvas, Rect, Option<Rect>),
    /// A picture uploaded with [`super::Compositor::set_overlay`], stretched over the rectangle.
    Overlay(u64, Rect),
}
