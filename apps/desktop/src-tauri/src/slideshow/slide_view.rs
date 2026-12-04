/// What a slideshow shows: the slide it moves away from, the one it moves to (`None` for
/// nothing) and how far along, from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideView {
    pub from: Option<usize>,
    pub to: Option<usize>,
    pub progress: f32,
}
