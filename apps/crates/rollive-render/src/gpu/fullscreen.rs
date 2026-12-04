use super::buffer_ring::BufferRing;
use super::device::Gpu;

/// One full-screen triangle drawn with `pipeline`, binding `resources` and `uniforms` through
/// `layout`, over `target` cleared to `clear`.
#[derive(Debug)]
pub struct FullscreenPass<'a> {
    pub pipeline: &'a wgpu::RenderPipeline,
    pub layout: &'a wgpu::BindGroupLayout,
    pub resources: &'a [wgpu::BindGroupEntry<'a>],
    pub uniforms: (u32, &'a [u8]),
    pub target: &'a wgpu::TextureView,
    pub clear: wgpu::Color,
}

impl FullscreenPass<'_> {
    /// Records the pass into `encoder`, its uniforms written into `uniforms`.
    pub fn encode(&self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, uniforms: &mut BufferRing) {
        let (binding, contents) = self.uniforms;
        let (buffer, offset) = uniforms.push(contents);
        let mut entries = self.resources.to_vec();
        entries.push(wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &buffer,
                offset: 0,
                size: wgpu::BufferSize::new(contents.len() as u64),
            }),
        });
        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: self.layout,
            entries: &entries,
        });
        let mut render = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: self.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(self.clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        render.set_pipeline(self.pipeline);
        render.set_bind_group(0, &bind_group, &[u32::try_from(offset).unwrap_or(u32::MAX)]);
        render.draw(0..3, 0..1);
    }
}
