use rollive_scene::FilterKind;

/// Everything a filter chain's output depends on besides the clock; an equal key means the
/// previous output still holds.
#[derive(Debug, Clone, PartialEq)]
pub struct ChainKey {
    pub input: u64,
    pub filters: Vec<FilterKind>,
    pub canvas: (u32, u32),
    pub format: wgpu::TextureFormat,
    pub hdr_white_nits: Option<f32>,
    /// Version of the LUTs and masks filters read.
    pub tables: u64,
}
