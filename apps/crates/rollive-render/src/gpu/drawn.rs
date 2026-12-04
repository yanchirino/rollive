use super::texture_slot::TextureSlot;

/// What a source draws from: its texture, whether it holds premultiplied colour and the size
/// layouts measure it by.
pub(super) struct Drawn<'a> {
    pub slot: &'a TextureSlot,
    pub premultiplied: bool,
    pub size: (u32, u32),
}
