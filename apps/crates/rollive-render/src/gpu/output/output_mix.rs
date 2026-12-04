use std::collections::HashMap;

use rollive_media::units::PQ_PEAK_NITS;
use rollive_setup::{ColorFormat, PlaneShape};

use super::super::bind::{linear_sampler, sampler_entry, texture_entry, uniform_entry};
use super::super::buffer_ring::BufferRing;
use super::super::device::Gpu;
use super::super::filter_shader::FilterShader;
use super::super::format::{CANVAS_FORMAT, raw_format};
use super::super::fullscreen::FullscreenPass;
use super::super::render_pipeline::{FRAGMENT_ENTRY, pipeline, pipeline_layout, shader_module};
use super::super::scale_uniforms::ScaleUniforms;
use super::super::upload::extent;
use super::color_matrix::ColorMatrix;
use super::lagged_readback::LaggedReadback;
#[cfg(target_os = "macos")]
use super::lagged_surfaces::LaggedSurfaces;
use super::mix_settings::MixSettings;
use super::p010_shift::P010_SHIFT;
use super::plane_target::PlaneTarget;
use super::plane_uniforms::PlaneUniforms;
use super::readout::Readout;
use super::surface_miss::SurfaceMiss;
use super::transfer::Transfer;
use crate::layout::Kernel;

const SCALED_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const PLANES_PROGRAM: &str = concat!(
    include_str!("../shaders/fullscreen.wgsl"),
    include_str!("../shaders/pass.wgsl"),
    include_str!("../shaders/color.wgsl"),
    include_str!("../shaders/hdr.wgsl"),
    include_str!("../shaders/output_planes.wgsl"),
);
const PLANE_ENTRY: &str = "fs_plane";
const SOURCE: u32 = 0;
const SAMPLER: u32 = 1;
const PARAMS: u32 = 2;
const LUMA: f32 = 0.0;
const CHROMA_PAIR: f32 = 1.0;
const CB: f32 = 2.0;
const CR: f32 = 3.0;
const BGRA: f32 = 4.0;

/// Resamples a canvas to the output size with the chosen kernel (sampling it as it is when the
/// sizes match), converts it to the encoder's pixel format on the GPU and reads back only the
/// output planes, or draws them into surfaces hardware encoders read in place, one frame behind
/// so the render never waits for the GPU.
#[derive(Debug)]
pub struct OutputMix {
    gpu: Gpu,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    scale: wgpu::RenderPipeline,
    planes_module: wgpu::ShaderModule,
    pipeline_layout: wgpu::PipelineLayout,
    plane_pipelines: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
    scaled: Option<wgpu::Texture>,
    targets: Vec<(PlaneShape, wgpu::Texture)>,
    uniforms: BufferRing,
    readback: LaggedReadback<MixSettings>,
    target: PlaneTarget,
    #[cfg(target_os = "macos")]
    surfaces: LaggedSurfaces,
}

fn plane_format(shape: PlaneShape) -> wgpu::TextureFormat {
    use wgpu::TextureFormat::{R8Uint, R16Uint, Rg8Uint, Rg16Uint, Rgba8Uint};
    match (shape.channels, shape.bytes_per_channel) {
        (1, 1) => R8Uint,
        (2, 1) => Rg8Uint,
        (1, _) => R16Uint,
        (2, _) => Rg16Uint,
        _ => Rgba8Uint,
    }
}

fn plane_kind(format: ColorFormat, index: usize) -> f32 {
    match (format, index) {
        (ColorFormat::Rgb, _) => BGRA,
        (_, 0) => LUMA,
        (ColorFormat::I420 | ColorFormat::I444 | ColorFormat::I010, 1) => CB,
        (ColorFormat::I420 | ColorFormat::I444 | ColorFormat::I010, _) => CR,
        _ => CHROMA_PAIR,
    }
}

impl OutputMix {
    pub fn new(gpu: &Gpu) -> Self {
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[
                    texture_entry(SOURCE, wgpu::TextureViewDimension::D2),
                    sampler_entry(SAMPLER),
                    uniform_entry(PARAMS),
                ],
            });
        let pipeline_layout = pipeline_layout(gpu, &layout);
        let scale_module = shader_module(gpu, FilterShader::Scale.source());
        let scale = pipeline(
            gpu,
            &pipeline_layout,
            &scale_module,
            FRAGMENT_ENTRY,
            (SCALED_FORMAT, None),
            &[],
        );
        Self {
            gpu: gpu.clone(),
            layout,
            sampler: linear_sampler(gpu, wgpu::AddressMode::ClampToEdge),
            scale,
            planes_module: shader_module(gpu, PLANES_PROGRAM),
            pipeline_layout,
            plane_pipelines: HashMap::new(),
            scaled: None,
            targets: Vec::new(),
            uniforms: BufferRing::uniforms(gpu),
            readback: LaggedReadback::new(gpu),
            target: PlaneTarget::default(),
            #[cfg(target_os = "macos")]
            surfaces: LaggedSurfaces::new(gpu),
        }
    }

    pub fn set_target(&mut self, target: PlaneTarget) {
        self.target = target;
    }

    /// Records converting `canvas` for the encoders during frame `tick` and hands out the frame
    /// converted on the previous tick, once mapped. A skipped tick or new settings start over,
    /// so the first frame after them comes back empty.
    #[allow(
        clippy::cast_precision_loss,
        reason = "sizes and nits are far below 2^24"
    )]
    pub fn run(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        canvas: &wgpu::Texture,
        settings: &MixSettings,
        tick: u64,
    ) -> Option<Readout> {
        let ready = self.readback.begin(tick, *settings);
        #[cfg(target_os = "macos")]
        let ready = self.surfaces.begin(tick, *settings).or(ready);
        let output = (settings.output.0.max(1), settings.output.1.max(1));
        let base = (canvas.width(), canvas.height());
        let narrow = canvas.format() == CANVAS_FORMAT;
        // HDR curves need linear light, so an 8-bit picture is decoded through its sRGB view.
        let decode = narrow && settings.color.space.is_hdr();
        let linear = !narrow || decode;
        let view_format = if decode {
            canvas.format()
        } else {
            raw_format(canvas.format())
        };
        let canvas_view = canvas.create_view(&wgpu::TextureViewDescriptor {
            format: Some(view_format),
            ..Default::default()
        });
        let source = if output == base {
            canvas_view
        } else {
            let scaled = self.scaled_texture(output);
            let kernel = Kernel::for_output(base, output, settings.filter);
            let scale = ScaleUniforms {
                input: [
                    base.0 as f32,
                    base.1 as f32,
                    1.0 / base.0 as f32,
                    1.0 / base.1 as f32,
                ],
                output: [1.0 / output.0 as f32, 1.0 / output.1 as f32, 0.0, 0.0],
                settings: [kernel.code(), 1.0, 0.0, 0.0],
            };
            let scaled_view = scaled.create_view(&wgpu::TextureViewDescriptor::default());
            let scale_pipeline = self.scale.clone();
            self.pass(
                encoder,
                &scale_pipeline,
                &canvas_view,
                bytemuck::bytes_of(&scale),
                &scaled_view,
            );
            scaled_view
        };
        let shapes = shapes_of(settings);
        match self.surface_targets(settings, &shapes) {
            Ok(targets) => self.encode_planes(encoder, &source, settings, linear, &targets)?,
            #[cfg(target_os = "macos")]
            Err(SurfaceMiss::Exhausted) => {}
            Err(SurfaceMiss::Unavailable) => {
                self.ensure_targets(&shapes);
                let targets = self.targets.clone();
                self.encode_planes(encoder, &source, settings, linear, &targets)?;
                let textures: Vec<&wgpu::Texture> = targets.iter().map(|(_, t)| t).collect();
                self.readback.record(encoder, output, &shapes, &textures);
            }
        }
        ready
    }

    /// Reuses the uniform space and maps the frame copied in the submit that just went out.
    pub fn submitted(&mut self) {
        self.uniforms.rewind();
        self.readback.submitted();
        #[cfg(target_os = "macos")]
        self.surfaces.submitted();
    }

    fn surface_targets(
        &mut self,
        settings: &MixSettings,
        shapes: &[PlaneShape],
    ) -> Result<Vec<(PlaneShape, wgpu::Texture)>, SurfaceMiss> {
        if self.target != PlaneTarget::Surface {
            return Err(SurfaceMiss::Unavailable);
        }
        self.platform_surface_targets(settings, shapes)
    }

    #[cfg(target_os = "macos")]
    fn platform_surface_targets(
        &mut self,
        settings: &MixSettings,
        shapes: &[PlaneShape],
    ) -> Result<Vec<(PlaneShape, wgpu::Texture)>, SurfaceMiss> {
        let planes: Vec<_> = shapes
            .iter()
            .map(|shape| (*shape, plane_format(*shape)))
            .collect();
        for (_, format) in &planes {
            self.ensure_plane_pipeline(*format);
        }
        self.surfaces.targets(settings, &planes)
    }

    #[cfg(not(target_os = "macos"))]
    #[allow(
        clippy::unused_self,
        reason = "only macOS has shareable output surfaces yet"
    )]
    fn platform_surface_targets(
        &mut self,
        _settings: &MixSettings,
        _shapes: &[PlaneShape],
    ) -> Result<Vec<(PlaneShape, wgpu::Texture)>, SurfaceMiss> {
        Err(SurfaceMiss::Unavailable)
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "sizes and nits are far below 2^24"
    )]
    fn encode_planes(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        source: &wgpu::TextureView,
        settings: &MixSettings,
        linear: bool,
        targets: &[(PlaneShape, wgpu::Texture)],
    ) -> Option<()> {
        let output = (settings.output.0.max(1), settings.output.1.max(1));
        let color = settings.color;
        let transfer = Transfer::for_output(color.space, linear);
        let bits = color.format.bit_depth();
        let matrix = ColorMatrix::new(color.space, color.range, bits).uniform_rows();
        for (index, (shape, target)) in targets.iter().enumerate() {
            let format = target.format();
            let uniforms = PlaneUniforms {
                matrix,
                mode: [
                    plane_kind(color.format, index),
                    transfer.code(),
                    color.sdr_white_nits as f32 / PQ_PEAK_NITS,
                    color.hdr_peak_nits as f32,
                ],
                quant: [
                    (output.0 / shape.width.max(1)).max(1) as f32,
                    (output.1 / shape.height.max(1)).max(1) as f32,
                    ((1_u32 << bits) - 1) as f32,
                    if color.format == ColorFormat::P010 {
                        (1_u32 << P010_SHIFT) as f32
                    } else {
                        1.0
                    },
                ],
            };
            let view = target.create_view(&wgpu::TextureViewDescriptor::default());
            let pipeline = self.plane_pipelines.get(&format)?.clone();
            self.pass(
                encoder,
                &pipeline,
                source,
                bytemuck::bytes_of(&uniforms),
                &view,
            );
        }
        Some(())
    }

    /// Keeps one render target per plane while the plane layout holds.
    fn ensure_targets(&mut self, shapes: &[PlaneShape]) {
        if self.targets.iter().map(|(shape, _)| shape).eq(shapes) {
            return;
        }
        self.targets = shapes
            .iter()
            .map(|shape| {
                let format = plane_format(*shape);
                self.ensure_plane_pipeline(format);
                let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
                    label: None,
                    size: extent(shape.width, shape.height, 1),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                });
                (*shape, texture)
            })
            .collect();
    }

    fn scaled_texture(&mut self, size: (u32, u32)) -> wgpu::Texture {
        if let Some(texture) = &self.scaled
            && (texture.width(), texture.height()) == size
        {
            return texture.clone();
        }
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: extent(size.0, size.1, 1),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SCALED_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        self.scaled = Some(texture.clone());
        texture
    }

    fn ensure_plane_pipeline(&mut self, format: wgpu::TextureFormat) {
        if !self.plane_pipelines.contains_key(&format) {
            let pipeline = pipeline(
                &self.gpu,
                &self.pipeline_layout,
                &self.planes_module,
                PLANE_ENTRY,
                (format, None),
                &[],
            );
            self.plane_pipelines.insert(format, pipeline);
        }
    }

    fn pass(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        pipeline: &wgpu::RenderPipeline,
        input: &wgpu::TextureView,
        uniforms: &[u8],
        target: &wgpu::TextureView,
    ) {
        FullscreenPass {
            pipeline,
            layout: &self.layout,
            resources: &[
                wgpu::BindGroupEntry {
                    binding: SOURCE,
                    resource: wgpu::BindingResource::TextureView(input),
                },
                wgpu::BindGroupEntry {
                    binding: SAMPLER,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
            uniforms: (PARAMS, uniforms),
            target,
            clear: wgpu::Color::TRANSPARENT,
        }
        .encode(&self.gpu, encoder, &mut self.uniforms);
    }
}

fn shapes_of(settings: &MixSettings) -> Vec<PlaneShape> {
    let output = (settings.output.0.max(1), settings.output.1.max(1));
    settings.color.format.planes(output.0, output.1)
}
