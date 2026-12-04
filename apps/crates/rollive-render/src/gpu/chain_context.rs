use super::filter_pipeline::FilterPipeline;
use super::texture_slot::TextureSlot;

/// Makes a drawable texture of a size with the given usage.
pub type MakeSlot<'a> =
    &'a dyn Fn((u32, u32), wgpu::TextureUsages, wgpu::TextureFormat) -> TextureSlot;

/// What every filter chain shares while it runs.
pub struct ChainContext<'a> {
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub pipeline: &'a mut FilterPipeline,
    pub slot: MakeSlot<'a>,
    /// Base resolution of the canvas.
    pub canvas: (u32, u32),
    /// Format of the canvas, which chain targets render in.
    pub format: wgpu::TextureFormat,
    /// SDR white of a 16-bit canvas.
    pub hdr_white_nits: Option<f32>,
}
