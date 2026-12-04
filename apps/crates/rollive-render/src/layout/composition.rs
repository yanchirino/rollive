use super::draw::Draw;
use super::nested::Nested;

/// One scene's draws, bottom to top, and the textures they need rendered beforehand.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Composition {
    pub draws: Vec<Draw>,
    pub nested: Vec<Nested>,
}
