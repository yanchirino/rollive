use rollive_scene::Deinterlace;

use super::texture_slot::TextureSlot;
use crate::clock::FieldClock;

/// One source's deinterlacing: the frame before the current one, the picture it produces and
/// the timing of the second field.
#[derive(Debug, Default)]
pub struct Deinterlacer {
    pub settings: Deinterlace,
    pub previous: Option<TextureSlot>,
    pub output: Option<TextureSlot>,
    pub clock: FieldClock,
    /// A frame arrived since the last pass.
    pub fresh: bool,
}
