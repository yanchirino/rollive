use wgpu::util::DeviceExt;

use super::device::Gpu;

/// A texture extent of at least one texel on every axis.
pub fn extent(width: u32, height: u32, depth: u32) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: width.max(1),
        height: height.max(1),
        depth_or_array_layers: depth.max(1),
    }
}

/// A sampled-only texture holding `data`, viewed whole.
pub fn upload(
    gpu: &Gpu,
    dimension: wgpu::TextureDimension,
    size: wgpu::Extent3d,
    format: wgpu::TextureFormat,
    data: &[u8],
) -> wgpu::TextureView {
    gpu.device
        .create_texture_with_data(
            &gpu.queue,
            &wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            data,
        )
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// Overwrites `texture` with tight rows of `size` texels in its format.
pub fn write(gpu: &Gpu, texture: &wgpu::Texture, size: (u32, u32), data: &[u8]) {
    let Some(texel) = texture.format().block_copy_size(None) else {
        return;
    };
    gpu.queue.write_texture(
        texture.as_image_copy(),
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(size.0 * texel),
            rows_per_image: None,
        },
        wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
    );
}
