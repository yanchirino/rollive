use super::super::filter_shader::FilterShader;

/// One shader pass: its uniforms and the size of the picture it hands to the next filter.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterPass {
    pub shader: FilterShader,
    pub uniforms: Vec<u8>,
    pub output_size: (u32, u32),
}

impl FilterPass {
    pub fn new(
        shader: FilterShader,
        uniforms: &impl bytemuck::Pod,
        output_size: (u32, u32),
    ) -> Self {
        Self {
            shader,
            uniforms: bytemuck::bytes_of(uniforms).to_vec(),
            output_size: (output_size.0.max(1), output_size.1.max(1)),
        }
    }
}
