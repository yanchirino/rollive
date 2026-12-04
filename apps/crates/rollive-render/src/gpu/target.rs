use super::texture_slot::TextureSlot;

/// Where a batch of quads is drawn.
pub(super) enum Target<'a> {
    Slot(&'a TextureSlot),
    View(&'a wgpu::TextureView, wgpu::TextureFormat),
}
