use bytemuck::{Pod, Zeroable};

/// Uniforms of one plane pass of the output conversion.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct PlaneUniforms {
    /// YUV matrix rows; the fourth column is the offset.
    pub matrix: [[f32; 4]; 3],
    /// Plane kind (0 luma, 1 interleaved chroma, 2 Cb, 3 Cr, 4 BGRA), transfer, SDR white over
    /// the PQ peak, HDR peak nits.
    pub mode: [f32; 4],
    /// Chroma subsampling, largest code value and the multiplier that shifts it into place.
    pub quant: [f32; 4],
}
