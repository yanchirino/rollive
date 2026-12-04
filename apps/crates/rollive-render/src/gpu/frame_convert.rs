use rollive_media::NV12_TO_RGB;
use wgpu::util::DeviceExt;

use super::bind::{layout_entry, linear_sampler, sampler_entry, texture_entry};
use super::device::Gpu;
use super::format::RAW_FORMAT;
use super::render_pipeline::{pipeline, pipeline_layout, shader_module};

const PROGRAM: &str = concat!(
    include_str!("shaders/fullscreen.wgsl"),
    include_str!("shaders/frame_convert.wgsl")
);
const PACKED_ENTRY: &str = "fs_packed";
const NV12_ENTRY: &str = "fs_nv12";

/// Turns captured pictures stored in other layouts into the stored values of an 8-bit source
/// texture, as the CPU upload of RGBA leaves them.
#[derive(Debug)]
pub struct FrameConvert {
    packed: (wgpu::RenderPipeline, wgpu::BindGroupLayout),
    nv12: (wgpu::RenderPipeline, wgpu::BindGroupLayout),
    sampler: wgpu::Sampler,
    matrix: wgpu::Buffer,
}

impl FrameConvert {
    pub fn new(gpu: &Gpu) -> Self {
        let module = shader_module(gpu, PROGRAM);
        let texture = |binding| texture_entry(binding, wgpu::TextureViewDimension::D2);
        let matrix_entry = layout_entry(
            3,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        );
        let stage = |entries: &[wgpu::BindGroupLayoutEntry], fragment| {
            let layout = gpu
                .device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: None,
                    entries,
                });
            let pipeline = pipeline(
                gpu,
                &pipeline_layout(gpu, &layout),
                &module,
                fragment,
                (RAW_FORMAT, None),
                &[],
            );
            (pipeline, layout)
        };
        Self {
            packed: stage(&[texture(0)], PACKED_ENTRY),
            nv12: stage(
                &[texture(0), texture(1), sampler_entry(2), matrix_entry],
                NV12_ENTRY,
            ),
            sampler: linear_sampler(gpu, wgpu::AddressMode::ClampToEdge),
            matrix: gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::cast_slice(&NV12_TO_RGB),
                    usage: wgpu::BufferUsages::UNIFORM,
                }),
        }
    }

    /// Records copying `source`, a same-sized texture of any 8-bit channel order, into `target`.
    pub fn packed(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::Texture,
        target: &wgpu::TextureView,
    ) {
        let (pipeline, layout) = &self.packed;
        let view = view(source);
        let bind_group = bind_group(gpu, layout, &[wgpu::BindingResource::TextureView(&view)]);
        draw(encoder, pipeline, &bind_group, target);
    }

    /// Records converting the `luma` and `chroma` planes of a 4:2:0 picture into `target`.
    pub fn nv12(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        luma: &wgpu::Texture,
        chroma: &wgpu::Texture,
        target: &wgpu::TextureView,
    ) {
        let (pipeline, layout) = &self.nv12;
        let (luma, chroma) = (view(luma), view(chroma));
        let bind_group = bind_group(
            gpu,
            layout,
            &[
                wgpu::BindingResource::TextureView(&luma),
                wgpu::BindingResource::TextureView(&chroma),
                wgpu::BindingResource::Sampler(&self.sampler),
                self.matrix.as_entire_binding(),
            ],
        );
        draw(encoder, pipeline, &bind_group, target);
    }
}

fn view(texture: &wgpu::Texture) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

fn bind_group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    resources: &[wgpu::BindingResource<'_>],
) -> wgpu::BindGroup {
    let entries: Vec<wgpu::BindGroupEntry<'_>> = (0..)
        .zip(resources)
        .map(|(binding, resource)| wgpu::BindGroupEntry {
            binding,
            resource: resource.clone(),
        })
        .collect();
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &entries,
    })
}

fn draw(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::RenderPipeline,
    bind_group: &wgpu::BindGroup,
    target: &wgpu::TextureView,
) {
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
    render.set_pipeline(pipeline);
    render.set_bind_group(0, bind_group, &[]);
    render.draw(0..3, 0..1);
}
