use super::device::Gpu;
use super::format::{RAW_FORMAT, raw_format};
use super::upload::extent;

/// A sampled texture with the bind groups the quad pipeline needs to draw it, decoding sRGB or
/// reading the stored values as they are.
#[derive(Debug, Clone)]
pub struct TextureSlot {
    pub texture: wgpu::Texture,
    pub bind_group: wgpu::BindGroup,
    pub raw_bind_group: wgpu::BindGroup,
}

impl TextureSlot {
    /// A `format` texture of `size` (at least 1×1) bound for drawing through `layout`.
    pub fn new(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        size: (u32, u32),
        usage: wgpu::TextureUsages,
        format: wgpu::TextureFormat,
    ) -> Self {
        let raw = raw_format(format);
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: extent(size.0, size.1, 1),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: if raw == format { &[] } else { &[RAW_FORMAT] },
        });
        let bind = |format| {
            let view = texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(format),
                ..Default::default()
            });
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            })
        };
        let bind_group = bind(format);
        let raw_bind_group = bind(raw);
        Self {
            texture,
            bind_group,
            raw_bind_group,
        }
    }

    pub fn size(&self) -> (u32, u32) {
        (self.texture.width(), self.texture.height())
    }

    /// The format a view renders with, as decoded or raw values.
    pub fn format(&self, raw: bool) -> wgpu::TextureFormat {
        if raw {
            raw_format(self.texture.format())
        } else {
            self.texture.format()
        }
    }

    /// A view to render into, as sRGB or raw values.
    pub fn view(&self, raw: bool) -> wgpu::TextureView {
        self.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.format(raw)),
            ..Default::default()
        })
    }
}
