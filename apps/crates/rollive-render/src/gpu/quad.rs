use rollive_scene::BlendMode;

use crate::layout::Vertex;

/// One quad ready to encode: what it samples and how it blends.
pub(super) struct Quad<'a> {
    pub bind_group: &'a wgpu::BindGroup,
    pub vertices: [Vertex; 6],
    pub mode: BlendMode,
    pub raw: bool,
}
