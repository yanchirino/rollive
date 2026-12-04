/// A mask image uploaded for sampling.
#[derive(Debug)]
pub struct LoadedMask {
    pub view: wgpu::TextureView,
    pub size: (u32, u32),
}
