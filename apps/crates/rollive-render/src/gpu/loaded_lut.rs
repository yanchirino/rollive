use super::filter_params::LutShape;

/// A colour table uploaded as an `Rgba16Float` texture, 1D or 3D.
#[derive(Debug)]
pub struct LoadedLut {
    pub view: wgpu::TextureView,
    pub shape: LutShape,
}
