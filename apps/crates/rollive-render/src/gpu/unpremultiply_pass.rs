use super::bind::texture_entry;
use super::device::Gpu;
use super::format::RAW_FORMAT;
use super::render_pipeline::{FRAGMENT_ENTRY, pipeline, pipeline_layout, shader_module};

const PROGRAM: &str = concat!(
    include_str!("shaders/fullscreen.wgsl"),
    include_str!("shaders/unpremultiply.wgsl")
);

/// Turns a premultiplied 8-bit texture into straight alpha in a same-sized source texture,
/// keeping the stored values undecoded as the CPU upload does.
#[derive(Debug)]
pub struct UnpremultiplyPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

impl UnpremultiplyPass {
    pub fn new(gpu: &Gpu) -> Self {
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[texture_entry(0, wgpu::TextureViewDimension::D2)],
            });
        let module = shader_module(gpu, PROGRAM);
        let pipeline = pipeline(
            gpu,
            &pipeline_layout(gpu, &layout),
            &module,
            FRAGMENT_ENTRY,
            (RAW_FORMAT, None),
            &[],
        );
        Self { pipeline, layout }
    }

    /// Draws `source` into `target`, a raw view of a texture of the same size.
    pub fn run(&self, gpu: &Gpu, source: &wgpu::Texture, target: &wgpu::TextureView) {
        let view = source.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut render = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            render.set_pipeline(&self.pipeline);
            render.set_bind_group(0, &bind_group, &[]);
            render.draw(0..3, 0..1);
        }
        gpu.queue.submit([encoder.finish()]);
    }
}
