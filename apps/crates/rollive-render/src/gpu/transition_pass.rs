use std::collections::HashMap;

use rollive_scene::LumaImage;

use super::bind::{linear_sampler, sampler_entry, texture_entry, uniform_entry};
use super::buffer_ring::BufferRing;
use super::device::Gpu;
use super::filter_params::encoded_rgb;
use super::fullscreen::FullscreenPass;
use super::luma_png::luma_png;
use super::render_pipeline::{FRAGMENT_ENTRY, pipeline, pipeline_layout, shader_module};
use super::transition_effect::TransitionEffect;
use super::transition_shader::TransitionShader;
use super::upload::{extent, upload};

const TEX_A: u32 = 0;
const TEX_B: u32 = 1;
const TEX_C: u32 = 2;
const SAMPLER: u32 = 3;
const PARAMS: u32 = 4;
const LUMA_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    values: [f32; 4],
    color: [f32; 4],
    region: [f32; 4],
}

/// Inputs of one transition pass, each a view reading stored values as they are.
#[derive(Debug)]
pub struct PassViews<'a> {
    pub outgoing: &'a wgpu::TextureView,
    pub incoming: &'a wgpu::TextureView,
    pub matte: Option<&'a wgpu::TextureView>,
    pub target: &'a wgpu::TextureView,
    pub format: wgpu::TextureFormat,
}

/// Encodes transition passes, one render pipeline per shader and target format built on first
/// use; luma pictures are decoded once.
#[derive(Debug)]
pub struct TransitionPass {
    gpu: Gpu,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    pipelines: HashMap<(TransitionShader, wgpu::TextureFormat), wgpu::RenderPipeline>,
    sampler: wgpu::Sampler,
    lumas: HashMap<LumaImage, wgpu::TextureView>,
    blank: wgpu::TextureView,
    uniforms: BufferRing,
}

fn luma_view(gpu: &Gpu, size: (u32, u32), rgba: &[u8]) -> wgpu::TextureView {
    upload(
        gpu,
        wgpu::TextureDimension::D2,
        extent(size.0, size.1, 1),
        LUMA_FORMAT,
        rgba,
    )
}

fn params(effect: &TransitionEffect) -> Params {
    let mut p = Params {
        values: [0.0; 4],
        color: [0.0; 4],
        region: [0.0, 0.0, 1.0, 1.0],
    };
    let flag = |on: bool| if on { 1.0 } else { 0.0 };
    match *effect {
        TransitionEffect::Fade { t } => p.values[0] = t,
        TransitionEffect::Swipe { offset, .. } => p.values = [offset.0, offset.1, 0.0, 0.0],
        TransitionEffect::Slide { outgoing, incoming } => {
            p.values = [outgoing.0, outgoing.1, incoming.0, incoming.1];
        }
        TransitionEffect::FadeToColor { rgba, amount, .. } => {
            p.values[0] = amount;
            let [r, g, b] = encoded_rgb(rgba);
            p.color = [r, g, b, 1.0];
        }
        TransitionEffect::LumaWipe {
            progress,
            softness,
            invert,
            ..
        } => p.values = [progress, softness, flag(invert), 0.0],
        TransitionEffect::Matte { region, invert, .. } => {
            p.values[0] = flag(invert);
            p.region = region;
        }
    }
    p
}

impl TransitionPass {
    pub fn new(gpu: &Gpu) -> Self {
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[
                    texture_entry(TEX_A, wgpu::TextureViewDimension::D2),
                    texture_entry(TEX_B, wgpu::TextureViewDimension::D2),
                    texture_entry(TEX_C, wgpu::TextureViewDimension::D2),
                    sampler_entry(SAMPLER),
                    uniform_entry(PARAMS),
                ],
            });
        Self {
            gpu: gpu.clone(),
            pipeline_layout: pipeline_layout(gpu, &layout),
            layout,
            pipelines: HashMap::new(),
            sampler: linear_sampler(gpu, wgpu::AddressMode::ClampToEdge),
            lumas: HashMap::new(),
            blank: luma_view(gpu, (1, 1), &[0; 4]),
            uniforms: BufferRing::uniforms(gpu),
        }
    }

    fn pipeline(&mut self, shader: TransitionShader, format: wgpu::TextureFormat) {
        if self.pipelines.contains_key(&(shader, format)) {
            return;
        }
        let module = shader_module(&self.gpu, shader.source());
        let pipeline = pipeline(
            &self.gpu,
            &self.pipeline_layout,
            &module,
            FRAGMENT_ENTRY,
            (format, None),
            &[],
        );
        self.pipelines.insert((shader, format), pipeline);
    }

    fn luma(&mut self, image: LumaImage) -> Option<&wgpu::TextureView> {
        if !self.lumas.contains_key(&image) {
            let picture = image::load_from_memory(luma_png(image)).ok()?.to_rgba8();
            let view = luma_view(&self.gpu, picture.dimensions(), picture.as_raw());
            self.lumas.insert(image, view);
        }
        self.lumas.get(&image)
    }

    /// Records `effect` between the two scenes into the target, replacing what it held.
    pub fn encode(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        effect: &TransitionEffect,
        views: &PassViews<'_>,
    ) {
        let shader = TransitionShader::of(effect);
        self.pipeline(shader, views.format);
        let luma = match effect {
            TransitionEffect::LumaWipe { image, .. } => self.luma(*image).cloned(),
            _ => None,
        };
        let (a, b) = match effect {
            TransitionEffect::Swipe {
                incoming_on_top: true,
                ..
            } => (views.incoming, views.outgoing),
            TransitionEffect::FadeToColor { incoming: true, .. } => {
                (views.incoming, views.incoming)
            }
            _ => (views.outgoing, views.incoming),
        };
        let c = luma.as_ref().or(views.matte).unwrap_or(&self.blank);
        let Some(pipeline) = self.pipelines.get(&(shader, views.format)) else {
            return;
        };
        FullscreenPass {
            pipeline,
            layout: &self.layout,
            resources: &[
                wgpu::BindGroupEntry {
                    binding: TEX_A,
                    resource: wgpu::BindingResource::TextureView(a),
                },
                wgpu::BindGroupEntry {
                    binding: TEX_B,
                    resource: wgpu::BindingResource::TextureView(b),
                },
                wgpu::BindGroupEntry {
                    binding: TEX_C,
                    resource: wgpu::BindingResource::TextureView(c),
                },
                wgpu::BindGroupEntry {
                    binding: SAMPLER,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
            uniforms: (PARAMS, bytemuck::bytes_of(&params(effect))),
            target: views.target,
            clear: wgpu::Color::BLACK,
        }
        .encode(&self.gpu, encoder, &mut self.uniforms);
    }

    /// Reuses the uniform space once the frame is submitted.
    pub fn rewind(&mut self) {
        self.uniforms.rewind();
    }
}
