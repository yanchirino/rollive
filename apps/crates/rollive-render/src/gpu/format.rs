pub const CANVAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
/// Canvas format for high-precision and HDR output: linear values where 1.0 is SDR white.
pub const WIDE_CANVAS_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The canvas format read and written without sRGB conversion, for items blending without it.
pub const RAW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The canvas format for 8-bit or wide (16-bit) output.
pub fn canvas_format(wide: bool) -> wgpu::TextureFormat {
    if wide {
        WIDE_CANVAS_FORMAT
    } else {
        CANVAS_FORMAT
    }
}

/// The view format that reads `format`'s stored values without decoding; floating-point
/// textures store linear values already.
pub fn raw_format(format: wgpu::TextureFormat) -> wgpu::TextureFormat {
    if format == CANVAS_FORMAT {
        RAW_FORMAT
    } else {
        format
    }
}

/// Usage of a texture drawn into, sampled and read back.
pub fn render_usage() -> wgpu::TextureUsages {
    wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_SRC
}
