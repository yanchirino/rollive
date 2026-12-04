use std::collections::HashMap;

use rollive_media::{Lut, LutDim};
use rollive_scene::FilterKind;

use super::bind::{linear_sampler, sampler_entry, texture_entry, uniform_entry};
use super::buffer_ring::BufferRing;
use super::device::Gpu;
use super::filter_params::{FilterPass, LutShape, PassInputs, filter_pass};
use super::filter_shader::FilterShader;
use super::format::CANVAS_FORMAT;
use super::fullscreen::FullscreenPass;
use super::loaded_lut::LoadedLut;
use super::loaded_mask::LoadedMask;
use super::render_pipeline::{FRAGMENT_ENTRY, pipeline, pipeline_layout, shader_module};
use super::upload::{extent, upload};

const LUT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const HALF_BYTES: usize = 2;
const SOURCE: u32 = 0;
const CLAMPED: u32 = 1;
const PARAMS: u32 = 2;
const TABLE_3D: u32 = 3;
const TABLE_1D: u32 = 4;
const MASK: u32 = 5;
const WRAPPING: u32 = 6;

/// Encodes filter passes, one render pipeline per filter shader built on first use; LUTs and
/// masks are cached by file path.
#[derive(Debug)]
pub struct FilterPipeline {
    gpu: Gpu,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    pipelines: HashMap<(FilterShader, wgpu::TextureFormat), wgpu::RenderPipeline>,
    clamped: wgpu::Sampler,
    wrapping: wgpu::Sampler,
    luts: HashMap<String, LoadedLut>,
    masks: HashMap<String, LoadedMask>,
    no_table_3d: wgpu::TextureView,
    no_table_1d: wgpu::TextureView,
    no_mask: wgpu::TextureView,
    uniforms: BufferRing,
}

impl FilterPipeline {
    pub fn new(gpu: &Gpu) -> Self {
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[
                    texture_entry(SOURCE, wgpu::TextureViewDimension::D2),
                    sampler_entry(CLAMPED),
                    uniform_entry(PARAMS),
                    texture_entry(TABLE_3D, wgpu::TextureViewDimension::D3),
                    texture_entry(TABLE_1D, wgpu::TextureViewDimension::D2),
                    texture_entry(MASK, wgpu::TextureViewDimension::D2),
                    sampler_entry(WRAPPING),
                ],
            });
        let pipeline_layout = pipeline_layout(gpu, &layout);
        let blank = [0_u8; 4 * HALF_BYTES];
        Self {
            gpu: gpu.clone(),
            layout,
            pipeline_layout,
            pipelines: HashMap::new(),
            clamped: linear_sampler(gpu, wgpu::AddressMode::ClampToEdge),
            wrapping: linear_sampler(gpu, wgpu::AddressMode::Repeat),
            luts: HashMap::new(),
            masks: HashMap::new(),
            no_table_3d: upload(
                gpu,
                wgpu::TextureDimension::D3,
                extent(1, 1, 1),
                LUT_FORMAT,
                &blank,
            ),
            no_table_1d: upload(
                gpu,
                wgpu::TextureDimension::D2,
                extent(1, 1, 1),
                LUT_FORMAT,
                &blank,
            ),
            no_mask: upload(
                gpu,
                wgpu::TextureDimension::D2,
                extent(1, 1, 1),
                CANVAS_FORMAT,
                &[u8::MAX; 4],
            ),
            uniforms: BufferRing::uniforms(gpu),
        }
    }

    /// Uploads `lut` for LUT filters reading `key`.
    pub fn set_lut(&mut self, key: &str, lut: &Lut) {
        let bytes: Vec<u8> = lut.texels.iter().flat_map(|t| t.to_le_bytes()).collect();
        let (dimension, size) = match lut.dim {
            LutDim::D1 => (wgpu::TextureDimension::D2, extent(lut.size, 1, 1)),
            LutDim::D3 => (
                wgpu::TextureDimension::D3,
                extent(lut.size, lut.size, lut.size),
            ),
        };
        let shape = LutShape {
            dim: lut.dim,
            size: lut.size,
            domain_min: lut.domain_min,
            domain_max: lut.domain_max,
        };
        let view = upload(&self.gpu, dimension, size, LUT_FORMAT, &bytes);
        self.luts.insert(key.to_string(), LoadedLut { view, shape });
    }

    pub fn has_lut(&self, key: &str) -> bool {
        self.luts.contains_key(key)
    }

    /// Uploads straight-alpha RGBA8 pixels as the mask image under `key`.
    pub fn set_mask(&mut self, key: &str, size: (u32, u32), rgba: &[u8]) {
        let view = upload(
            &self.gpu,
            wgpu::TextureDimension::D2,
            extent(size.0, size.1, 1),
            CANVAS_FORMAT,
            rgba,
        );
        self.masks
            .insert(key.to_string(), LoadedMask { view, size });
    }

    pub fn has_mask(&self, key: &str) -> bool {
        self.masks.contains_key(key)
    }

    /// The pass `kind` runs on a `size` picture, with its LUT or mask if loaded.
    pub fn prepare(
        &self,
        kind: &FilterKind,
        size: (u32, u32),
        canvas: (u32, u32),
        scroll: [f32; 2],
        hdr_white_nits: Option<f32>,
    ) -> Option<FilterPass> {
        let lut = match kind {
            FilterKind::Lut { path, .. } => self.luts.get(path).map(|l| l.shape),
            _ => None,
        };
        let mask = match kind {
            FilterKind::ImageMask { path, .. } => self.masks.get(path).map(|m| m.size),
            _ => None,
        };
        filter_pass(
            kind,
            &PassInputs {
                size,
                canvas,
                lut,
                mask,
                scroll,
                hdr_white_nits,
            },
        )
    }

    /// Records `pass` reading `input` and overwriting `target`.
    pub fn encode(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        kind: &FilterKind,
        pass: &FilterPass,
        input: &wgpu::Texture,
        target: &wgpu::Texture,
    ) {
        let mask = match kind {
            FilterKind::ImageMask { path, .. } => self.masks.get(path).map(|m| m.view.clone()),
            _ => None,
        };
        self.encode_with(encoder, Some(kind), pass, (input, mask.as_ref()), target);
    }

    /// Records a deinterlace `pass` reading the current frame `input` and the one before it.
    pub fn encode_deinterlace(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        pass: &FilterPass,
        input: &wgpu::Texture,
        previous: &wgpu::Texture,
        target: &wgpu::Texture,
    ) {
        let previous = previous.create_view(&wgpu::TextureViewDescriptor::default());
        self.encode_with(encoder, None, pass, (input, Some(&previous)), target);
    }

    fn encode_with(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        kind: Option<&FilterKind>,
        pass: &FilterPass,
        (input, second): (&wgpu::Texture, Option<&wgpu::TextureView>),
        target: &wgpu::Texture,
    ) {
        let target_format = target.format();
        self.ensure_pipeline(pass.shader, target_format);
        let (table_3d, table_1d) = match kind {
            Some(FilterKind::Lut { path, .. }) => match self.luts.get(path) {
                Some(l) if l.shape.dim == LutDim::D1 => (&self.no_table_3d, &l.view),
                Some(l) => (&l.view, &self.no_table_1d),
                None => (&self.no_table_3d, &self.no_table_1d),
            },
            _ => (&self.no_table_3d, &self.no_table_1d),
        };
        let mask = second.unwrap_or(&self.no_mask);
        let view = input.create_view(&wgpu::TextureViewDescriptor::default());
        let target = target.create_view(&wgpu::TextureViewDescriptor::default());
        let Some(pipeline) = self.pipelines.get(&(pass.shader, target_format)) else {
            return;
        };
        FullscreenPass {
            pipeline,
            layout: &self.layout,
            resources: &[
                wgpu::BindGroupEntry {
                    binding: SOURCE,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: CLAMPED,
                    resource: wgpu::BindingResource::Sampler(&self.clamped),
                },
                wgpu::BindGroupEntry {
                    binding: TABLE_3D,
                    resource: wgpu::BindingResource::TextureView(table_3d),
                },
                wgpu::BindGroupEntry {
                    binding: TABLE_1D,
                    resource: wgpu::BindingResource::TextureView(table_1d),
                },
                wgpu::BindGroupEntry {
                    binding: MASK,
                    resource: wgpu::BindingResource::TextureView(mask),
                },
                wgpu::BindGroupEntry {
                    binding: WRAPPING,
                    resource: wgpu::BindingResource::Sampler(&self.wrapping),
                },
            ],
            uniforms: (PARAMS, &pass.uniforms),
            target: &target,
            clear: wgpu::Color::TRANSPARENT,
        }
        .encode(&self.gpu, encoder, &mut self.uniforms);
    }

    /// Reuses the uniform space once the frame is submitted.
    pub fn rewind(&mut self) {
        self.uniforms.rewind();
    }

    fn ensure_pipeline(&mut self, shader: FilterShader, format: wgpu::TextureFormat) {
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
}
