use bytemuck::{Pod, Zeroable};

/// Uniforms of a resampling pass, laid out as the scale kernels expect.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct ScaleUniforms {
    /// Input size in `xy`, its reciprocal in `zw`.
    pub input: [f32; 4],
    /// Output texel size in `xy`.
    pub output: [f32; 4],
    /// Kernel code and undistort factor.
    pub settings: [f32; 4],
}
