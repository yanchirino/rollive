use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use rollive_media::units::BYTES_PER_PIXEL;
use rollive_media::{FramePixels, Lut, PixelFormat, VideoFrame};
use rollive_scene::{
    BlendMethod, BlendMode, Deinterlace, DeinterlaceMode, FilterKind, SDR_WHITE_NITS, SourceId,
};
use rollive_setup::{ColorFormat, ColorSettings, DownscaleFilter};

use super::bind::{linear_sampler, sampler_entry, texture_entry};
use super::blend_state::blend_state;
use super::buffer_ring::BufferRing;
use super::canvas::Canvas;
use super::canvas_stamp::CanvasStamp;
use super::chain_context::ChainContext;
use super::chain_key::ChainKey;
use super::deinterlacer::Deinterlacer;
use super::device::Gpu;
use super::drawn::Drawn;
use super::filter_chain::FilterChain;
use super::filter_params::deinterlace_pass;
use super::filter_pipeline::FilterPipeline;
use super::format::{CANVAS_FORMAT, canvas_format, raw_format, render_usage};
use super::frame_encoder::FrameEncoder;
use super::frame_upload::FrameUpload;
use super::output::{LaggedReadback, MixSettings, OutputMix, PlaneTarget, Readout};
use super::present::Present;
use super::quad::Quad;
use super::readback::Readback;
use super::render_pipeline::{FRAGMENT_ENTRY, pipeline, pipeline_layout, shader_module};
use super::source_versions::SourceVersions;
use super::target::Target;
use super::texture_slot::TextureSlot;
use super::transition_effect::TransitionEffect;
use super::transition_pass::{PassViews, TransitionPass};
use super::unpremultiply_pass::UnpremultiplyPass;
use super::upload::write;
use crate::layout::{Draw, Nested, QuadSource, Vertex, clipped, quad};

const CLEAR: wgpu::Color = wgpu::Color::BLACK;
const QUAD_PROGRAM: &str = concat!(
    include_str!("quad.wgsl"),
    include_str!("shaders/scale_kernels.wgsl")
);

/// Draws scene layouts into offscreen canvases and presents canvases into any target view. Every
/// pass of a frame is recorded into one command encoder, submitted when a view is presented, a
/// canvas is read back or the frame ends.
#[derive(Debug)]
pub struct Compositor {
    gpu: Gpu,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    shader: wgpu::ShaderModule,
    pipelines: HashMap<(wgpu::TextureFormat, BlendMode), wgpu::RenderPipeline>,
    sources: HashMap<SourceId, TextureSlot>,
    published: HashMap<SourceId, (u32, u32)>,
    nested: HashMap<SourceId, TextureSlot>,
    canvases: HashMap<Canvas, TextureSlot>,
    fills: HashMap<u32, TextureSlot>,
    overlays: HashMap<u64, TextureSlot>,
    filters: FilterPipeline,
    transitions: TransitionPass,
    chains: HashMap<SourceId, FilterChain>,
    deinterlacers: HashMap<SourceId, Deinterlacer>,
    size: (u32, u32),
    format: wgpu::TextureFormat,
    sdr_white_nits: f32,
    mixes: HashMap<(Canvas, MixSettings), OutputMix>,
    source_mixes: HashMap<SourceId, (OutputMix, u64)>,
    feed: Option<TextureSlot>,
    feed_readback: LaggedReadback<(u32, u32)>,
    frame: RefCell<FrameEncoder>,
    vertices: RefCell<BufferRing>,
    ticks: u64,
    narrow: Option<TextureSlot>,
    canvas_readback: Option<Readback>,
    unpremultiply: Option<UnpremultiplyPass>,
    frame_upload: FrameUpload,
    versions: SourceVersions,
    tables: u64,
    stamps: HashMap<Canvas, CanvasStamp>,
    nested_stamps: HashMap<SourceId, CanvasStamp>,
    revision: u64,
}

impl Compositor {
    #[allow(clippy::cast_precision_loss, reason = "nit levels are far below 2^24")]
    pub fn new(gpu: Gpu, size: (u32, u32)) -> Self {
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[
                    texture_entry(0, wgpu::TextureViewDimension::D2),
                    sampler_entry(1),
                ],
            });
        let sampler = linear_sampler(&gpu, wgpu::AddressMode::ClampToEdge);
        let shader = shader_module(&gpu, QUAD_PROGRAM);
        let filters = FilterPipeline::new(&gpu);
        let transitions = TransitionPass::new(&gpu);
        let frame = RefCell::new(FrameEncoder::new(&gpu));
        let vertices = RefCell::new(BufferRing::vertices(&gpu));
        let feed_readback = LaggedReadback::new(&gpu);
        let mut compositor = Self {
            frame,
            vertices,
            filters,
            transitions,
            chains: HashMap::new(),
            deinterlacers: HashMap::new(),
            gpu,
            layout,
            sampler,
            shader,
            pipelines: HashMap::new(),
            sources: HashMap::new(),
            published: HashMap::new(),
            nested: HashMap::new(),
            canvases: HashMap::new(),
            fills: HashMap::new(),
            overlays: HashMap::new(),
            size: (0, 0),
            format: CANVAS_FORMAT,
            sdr_white_nits: SDR_WHITE_NITS as f32,
            mixes: HashMap::new(),
            source_mixes: HashMap::new(),
            feed: None,
            feed_readback,
            ticks: 0,
            narrow: None,
            canvas_readback: None,
            unpremultiply: None,
            frame_upload: FrameUpload::default(),
            versions: SourceVersions::default(),
            tables: 0,
            stamps: HashMap::new(),
            nested_stamps: HashMap::new(),
            revision: 0,
        };
        compositor.resize(size);
        compositor
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn canvas_format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Follows the output colour: the canvases switch between 8 and 16 bits per channel, and
    /// filter chains and nested scenes are rebuilt in the new format on their next pass.
    #[allow(clippy::cast_precision_loss, reason = "nit levels are far below 2^24")]
    pub fn set_output_color(&mut self, color: &ColorSettings) {
        self.sdr_white_nits = color.sdr_white_nits as f32;
        let format = canvas_format(color.wide_canvas());
        if self.format == format {
            return;
        }
        self.format = format;
        self.chains.clear();
        self.nested.clear();
        self.nested_stamps.clear();
        self.make_canvases();
    }

    /// Recreates the canvases when the base resolution changes.
    pub fn resize(&mut self, size: (u32, u32)) {
        if self.size == size {
            return;
        }
        self.size = size;
        self.make_canvases();
    }

    fn make_canvases(&mut self) {
        let size = self.size;
        self.stamps.clear();
        self.revision += 1;
        self.canvases.retain(|canvas, _| canvas.fixed());
        for canvas in [
            Canvas::Program,
            Canvas::Preview,
            Canvas::Outgoing,
            Canvas::Incoming,
            Canvas::Focus,
        ] {
            let slot = self.slot_as(size, render_usage(), self.format);
            self.canvases.insert(canvas, slot);
        }
    }

    /// Makes a scene, source or vertical canvas of `size`, keeping it while the size stays the same.
    pub fn size_canvas(&mut self, canvas: Canvas, size: (u32, u32)) {
        if canvas.fixed()
            || self
                .canvases
                .get(&canvas)
                .is_some_and(|slot| slot.size() == (size.0.max(1), size.1.max(1)))
        {
            return;
        }
        let slot = self.slot_as(size, render_usage(), self.format);
        self.canvases.insert(canvas, slot);
        self.written(canvas);
    }

    /// Drops the scene, source and vertical canvases nothing shows any more.
    pub fn retain_canvases(&mut self, shown: &[Canvas]) {
        self.canvases
            .retain(|canvas, _| canvas.fixed() || shown.contains(canvas));
        let canvases = &self.canvases;
        self.stamps
            .retain(|canvas, _| canvases.contains_key(canvas));
    }

    /// Changes whenever a canvas or overlay gets new pixels, so an unchanged value means
    /// presenting again would show the same picture.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Changes with every new picture uploaded for `source`.
    pub fn generation(&self, source: SourceId) -> u64 {
        self.versions.input(source)
    }

    /// Marks `canvas` as painted outside a plain render, so the next render draws it again.
    fn written(&mut self, canvas: Canvas) {
        self.stamps.remove(&canvas);
        self.revision += 1;
    }

    fn stamp(&self, draws: &[Draw]) -> CanvasStamp {
        CanvasStamp {
            draws: draws.to_vec(),
            pictures: draws
                .iter()
                .map(|d| self.versions.picture(d.source))
                .collect(),
        }
    }

    /// Renders `effect` from the `outgoing` canvas to the `incoming` one into `target`.
    pub fn transition(
        &mut self,
        target: Canvas,
        outgoing: Canvas,
        incoming: Canvas,
        effect: &TransitionEffect,
    ) {
        let view = |slot: &TextureSlot| slot.view(true);
        let (Some(a), Some(b), Some(out)) = (
            self.canvases.get(&outgoing).map(view),
            self.canvases.get(&incoming).map(view),
            self.canvases.get(&target),
        ) else {
            return;
        };
        let format = out.format(true);
        let target_view = out.view(true);
        let matte = match effect {
            TransitionEffect::Matte { matte, .. } => {
                input(&self.sources, &self.deinterlacers, *matte).map(|slot| slot.view(true))
            }
            _ => None,
        };
        let views = PassViews {
            outgoing: &a,
            incoming: &b,
            matte: matte.as_ref(),
            target: &target_view,
            format,
        };
        self.transitions
            .encode(self.frame.get_mut().encoder(), effect, &views);
        self.written(target);
    }

    /// Uploads a single-colour source of `size` pixels; `rgba` is packed `0xRRGGBBAA`. One texel
    /// stands for the whole picture, while layouts measure it at `size`.
    pub fn set_color(&mut self, source: SourceId, rgba: u32, size: (u32, u32)) {
        let slot = self.solid(rgba);
        self.sources.insert(source, slot);
        self.published.insert(source, size);
        self.versions.input_changed(source);
    }

    /// Uploads straight-alpha RGBA8 pixels (`width * height * 4` bytes) as `source`'s texture.
    /// A live source keeps its texture while its size holds, so each frame is only a copy.
    pub fn set_pixels(&mut self, source: SourceId, size: (u32, u32), rgba: &[u8]) {
        let texture = self.next_slot(source, size, CANVAS_FORMAT, upload_usage());
        write(&self.gpu, &texture.texture, size, rgba);
        self.versions.input_changed(source);
    }

    /// Makes `frame`, in any pixel format, `source`'s picture; system surfaces are sampled by the
    /// GPU without passing through the CPU.
    pub fn set_frame(&mut self, source: SourceId, frame: &VideoFrame) {
        let size = (frame.width, frame.height);
        if let (PixelFormat::Rgba8, FramePixels::Memory(rgba)) = (frame.format, &frame.pixels) {
            self.set_pixels(source, size, rgba);
            return;
        }
        let format = FrameUpload::slot_format(frame.format);
        let target = self.next_slot(source, size, format, FrameUpload::slot_usage());
        self.frame_upload.fill(
            &self.gpu,
            self.frame.get_mut().encoder(),
            source,
            frame,
            &target,
        );
        self.versions.input_changed(source);
    }

    /// The texture `source`'s next picture goes into: the current one while size, format and
    /// usage hold. A deinterlaced source instead swaps in the texture of its previous frame,
    /// keeping the outgoing one without a copy, which a queued write would otherwise overtake
    /// inside the frame's single submit.
    fn next_slot(
        &mut self,
        source: SourceId,
        size: (u32, u32),
        format: wgpu::TextureFormat,
        usage: wgpu::TextureUsages,
    ) -> TextureSlot {
        self.published.remove(&source);
        let fits = |slot: &TextureSlot| {
            slot.size() == size && slot.texture.format() == format && slot.texture.usage() == usage
        };
        let reused = self.sources.get(&source).is_some_and(fits);
        let fresh =
            || TextureSlot::new(&self.gpu, &self.layout, &self.sampler, size, usage, format);
        if let Some(deinterlacer) = self.deinterlacers.get_mut(&source) {
            let next = match deinterlacer.previous.take() {
                Some(previous) if reused && fits(&previous) => previous,
                _ => fresh(),
            };
            let outgoing = self.sources.insert(source, next);
            deinterlacer.previous = outgoing.filter(|_| reused);
            deinterlacer.fresh = true;
        } else if !reused {
            self.sources.insert(source, fresh());
        }
        self.sources[&source].clone()
    }

    /// Makes `texture`, premultiplied 8-bit colour such as a page painted on the GPU, `source`'s
    /// picture without leaving the GPU.
    pub fn set_premultiplied(&mut self, source: SourceId, texture: &wgpu::Texture) {
        let size = (texture.width(), texture.height());
        let usage = wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::RENDER_ATTACHMENT;
        self.published.remove(&source);
        if !self
            .sources
            .get(&source)
            .is_some_and(|slot| slot.size() == size && slot.texture.usage() == usage)
        {
            let slot = self.slot(size, usage);
            self.sources.insert(source, slot);
        }
        let pass = self
            .unpremultiply
            .get_or_insert_with(|| UnpremultiplyPass::new(&self.gpu));
        if let Some(slot) = self.sources.get(&source) {
            pass.run(&self.gpu, texture, &slot.view(true));
        }
        self.versions.input_changed(source);
    }

    fn solid(&self, rgba: u32) -> TextureSlot {
        self.upload((1, 1), &rgba.to_be_bytes())
    }

    fn upload(&self, size: (u32, u32), rgba: &[u8]) -> TextureSlot {
        let slot = self.slot(size, upload_usage());
        write(&self.gpu, &slot.texture, size, rgba);
        slot
    }

    /// Pixel size of every source as the scene sees it, after its filters, including the
    /// scenes and groups rendered as textures.
    pub fn source_sizes(&self) -> Vec<(SourceId, (u32, u32))> {
        self.sources
            .keys()
            .chain(self.nested.keys())
            .filter_map(|id| Some((*id, self.drawn(*id)?.size)))
            .collect()
    }

    /// Makes `source` draw nothing until its next picture.
    pub fn clear_source(&mut self, source: SourceId) {
        self.sources.remove(&source);
        self.published.remove(&source);
        self.frame_upload.retain(|id| id != source);
        self.versions.input_changed(source);
    }

    /// Uploads a picture drawn over presented frames, such as a label, under `id`.
    pub fn set_overlay(&mut self, id: u64, size: (u32, u32), rgba: &[u8]) {
        let slot = self.upload(size, rgba);
        self.overlays.insert(id, slot);
        self.revision += 1;
    }

    /// Drops every overlay but `alive`.
    pub fn retain_overlays(&mut self, alive: &[u64]) {
        self.overlays.retain(|id, _| alive.contains(id));
    }

    /// Drops textures of sources that no longer exist.
    pub fn retain_sources(&mut self, alive: &[SourceId]) {
        self.sources.retain(|id, _| alive.contains(id));
        self.published.retain(|id, _| alive.contains(id));
        self.chains.retain(|id, _| alive.contains(id));
        self.deinterlacers.retain(|id, _| alive.contains(id));
        self.nested.retain(|id, _| alive.contains(id));
        self.source_mixes.retain(|id, _| alive.contains(id));
        self.frame_upload.retain(|id| alive.contains(&id));
        self.versions.retain(alive);
    }

    /// Uploads a colour table for LUT filters reading `key`.
    pub fn set_lut(&mut self, key: &str, lut: &Lut) {
        self.filters.set_lut(key, lut);
        self.tables += 1;
    }

    pub fn has_lut(&self, key: &str) -> bool {
        self.filters.has_lut(key)
    }

    /// Uploads straight-alpha RGBA8 pixels as the image mask filters read under `key`.
    pub fn set_mask(&mut self, key: &str, size: (u32, u32), rgba: &[u8]) {
        self.filters.set_mask(key, size, rgba);
        self.tables += 1;
    }

    pub fn has_mask(&self, key: &str) -> bool {
        self.filters.has_mask(key)
    }

    /// Deinterlaces `source`'s current frame at clock time `now`, before its filters; turning it
    /// off drops the kept frames.
    pub fn deinterlace(&mut self, source: SourceId, settings: Deinterlace, now: Duration) {
        if settings.mode == DeinterlaceMode::Disable {
            self.deinterlacers.remove(&source);
            return;
        }
        let Some(input) = self.sources.get(&source) else {
            return;
        };
        let deinterlacer = self
            .deinterlacers
            .entry(source)
            .or_insert_with(|| Deinterlacer {
                fresh: true,
                ..Deinterlacer::default()
            });
        deinterlacer.settings = settings;
        if deinterlacer.fresh {
            deinterlacer.clock.frame(now);
            deinterlacer.fresh = false;
        }
        let size = input.size();
        let second = settings.mode.doubles_rate() && deinterlacer.clock.second_field(now);
        let Some(pass) = deinterlace_pass(settings, size, second) else {
            return;
        };
        let output = match deinterlacer.output.take() {
            Some(output) if output.size() == size => output,
            _ => TextureSlot::new(
                &self.gpu,
                &self.layout,
                &self.sampler,
                size,
                render_usage(),
                CANVAS_FORMAT,
            ),
        };
        let previous = deinterlacer
            .previous
            .as_ref()
            .map_or(&input.texture, |p| &p.texture);
        self.filters.encode_deinterlace(
            self.frame.get_mut().encoder(),
            &pass,
            &input.texture,
            previous,
            &output.texture,
        );
        deinterlacer.output = Some(output);
        self.versions.picture_changed(source);
    }

    /// Runs `source`'s current texture through `filters` at clock time `now`; later draws use
    /// the result, kept while neither the picture nor the filters change. An empty chain drops
    /// the source's filter state.
    pub fn apply_filters(&mut self, source: SourceId, filters: &[&FilterKind], now: Duration) {
        let input = input(&self.sources, &self.deinterlacers, source);
        let Some(input) = input.filter(|_| !filters.is_empty()) else {
            if self.chains.remove(&source).is_some() {
                self.versions.picture_changed(source);
            }
            return;
        };
        let hdr_white_nits = (self.format != CANVAS_FORMAT).then_some(self.sdr_white_nits);
        let deinterlaced = self
            .deinterlacers
            .get(&source)
            .is_some_and(|d| d.output.is_some());
        let key = (!deinterlaced).then(|| ChainKey {
            input: self.versions.input(source),
            filters: filters.iter().map(|kind| (*kind).clone()).collect(),
            canvas: self.size,
            format: self.format,
            hdr_white_nits,
            tables: self.tables,
        });
        let (gpu, layout, sampler) = (&self.gpu, &self.layout, &self.sampler);
        let slot =
            |size, usage, format| TextureSlot::new(gpu, layout, sampler, size, usage, format);
        let mut context = ChainContext {
            encoder: self.frame.get_mut().encoder(),
            pipeline: &mut self.filters,
            slot: &slot,
            canvas: self.size,
            format: self.format,
            hdr_white_nits,
        };
        let ran =
            self.chains
                .entry(source)
                .or_default()
                .run(&mut context, input, filters, key, now);
        if ran {
            self.versions.picture_changed(source);
        }
    }

    fn drawn(&self, source: SourceId) -> Option<Drawn<'_>> {
        if let Some(slot) = self.nested.get(&source) {
            return Some(Drawn {
                slot,
                premultiplied: true,
                size: slot.size(),
            });
        }
        let input = input(&self.sources, &self.deinterlacers, source)?;
        if let Some(chain) = self.chains.get(&source) {
            let slot = chain.output(input);
            return Some(Drawn {
                slot,
                premultiplied: false,
                size: slot.size(),
            });
        }
        Some(Drawn {
            slot: input,
            premultiplied: false,
            size: self
                .published
                .get(&source)
                .copied()
                .unwrap_or_else(|| input.size()),
        })
    }

    pub fn canvas_texture(&self, canvas: Canvas) -> Option<&wgpu::Texture> {
        self.canvases.get(&canvas).map(|slot| &slot.texture)
    }

    /// Copies a canvas back to the CPU as tight RGBA rows (sRGB-encoded, as displayed); a wide
    /// canvas is first drawn into an 8-bit one. Submits the frame and waits for the copy.
    pub fn read_canvas(&mut self, canvas: Canvas) -> Option<rollive_media::Frame> {
        if self.format == CANVAS_FORMAT {
            let texture = self.canvases.get(&canvas)?.texture.clone();
            return self.read_texture(&texture);
        }
        let pixels = self.space(canvas);
        if self
            .narrow
            .as_ref()
            .is_none_or(|slot| slot.size() != pixels)
        {
            self.narrow = Some(self.slot(pixels, render_usage()));
        }
        let narrow = self.narrow.as_ref()?;
        let (view, texture) = (narrow.view(false), narrow.texture.clone());
        let size = float_size(pixels);
        self.draw_layers(
            &view,
            CANVAS_FORMAT,
            size,
            &[Present::Canvas(canvas, whole(size), None)],
        );
        self.read_texture(&texture)
    }

    /// Records scaling `canvas` to the output size and converting it to the encoder's planes,
    /// in the conversion kept for `settings`; what became of the frame it converted on the
    /// previous tick comes back once mapped.
    pub fn mix_output(&mut self, canvas: Canvas, settings: &MixSettings) -> Option<Readout> {
        let texture = &self.canvases.get(&canvas)?.texture;
        let gpu = &self.gpu;
        let mix = self
            .mixes
            .entry((canvas, *settings))
            .or_insert_with(|| OutputMix::new(gpu));
        mix.run(
            self.frame.get_mut().encoder(),
            texture,
            settings,
            self.ticks,
        )
    }

    /// Draws the planes of `canvas`'s conversion kept for `settings` into `target` from now on.
    pub fn set_plane_target(
        &mut self,
        canvas: Canvas,
        settings: &MixSettings,
        target: PlaneTarget,
    ) {
        let gpu = &self.gpu;
        self.mixes
            .entry((canvas, *settings))
            .or_insert_with(|| OutputMix::new(gpu))
            .set_target(target);
    }

    /// Drops the output conversions no encoder reads any more.
    pub fn retain_output_mixes(&mut self, keep: &[(Canvas, MixSettings)]) {
        self.mixes.retain(|mix, _| keep.contains(mix));
    }

    /// Records converting `source`'s latest picture, at its own size, to `color`'s planes; what
    /// became of the picture converted on the previous call comes back once mapped.
    pub fn mix_source(&mut self, source: SourceId, color: &ColorSettings) -> Option<Readout> {
        let texture = &self.sources.get(&source)?.texture;
        let (mix, step) = self
            .source_mixes
            .entry(source)
            .or_insert_with(|| (OutputMix::new(&self.gpu), 0));
        *step += 1;
        let settings = MixSettings {
            output: (texture.width(), texture.height()),
            filter: DownscaleFilter::default(),
            color: *color,
        };
        mix.run(self.frame.get_mut().encoder(), texture, &settings, *step)
    }

    /// Drops the per-source conversions once nothing records them.
    pub fn clear_source_mixes(&mut self) {
        self.source_mixes.clear();
    }

    /// Records drawing `canvas` reduced to `size` as sRGB-encoded RGBA and copying it back; the
    /// copy recorded on the previous frame comes back once mapped.
    pub fn return_feed(
        &mut self,
        canvas: Canvas,
        size: (u32, u32),
    ) -> Option<rollive_media::Frame> {
        let size = (size.0.max(1), size.1.max(1));
        let ready = self.feed_readback.begin(self.ticks, size);
        if self.feed.as_ref().is_none_or(|slot| slot.size() != size) {
            self.feed = Some(self.slot(size, render_usage()));
        }
        let feed = self.feed.as_ref()?;
        let (view, texture) = (feed.view(false), feed.texture.clone());
        let target = float_size(size);
        self.draw_layers(
            &view,
            CANVAS_FORMAT,
            target,
            &[Present::Canvas(canvas, whole(target), None)],
        );
        self.feed_readback.record(
            self.frame.get_mut().encoder(),
            size,
            &ColorFormat::Rgb.planes(size.0, size.1),
            &[&texture],
        );
        let planes = ready?.frame()?.planes();
        Some(rollive_media::Frame {
            width: planes.width,
            height: planes.height,
            rgba: planes.planes.into_iter().next()?,
        })
    }

    /// Submits what the frame still holds and starts the next one.
    pub fn end_frame(&mut self) {
        self.submit();
        self.ticks += 1;
    }

    fn submit(&mut self) {
        self.frame.get_mut().submit();
        self.vertices.get_mut().rewind();
        self.filters.rewind();
        self.transitions.rewind();
        for mix in self.mixes.values_mut() {
            mix.submitted();
        }
        for (mix, _) in self.source_mixes.values_mut() {
            mix.submitted();
        }
        self.feed_readback.submitted();
    }

    fn read_texture(&mut self, texture: &wgpu::Texture) -> Option<rollive_media::Frame> {
        let (width, height) = (texture.width(), texture.height());
        let row = width as usize * BYTES_PER_PIXEL;
        if !self
            .canvas_readback
            .as_ref()
            .is_some_and(|readback| readback.fits(row, height))
        {
            self.canvas_readback = Some(Readback::new(&self.gpu, row, height));
        }
        let readback = self.canvas_readback.as_ref()?;
        readback.copy(self.frame.get_mut().encoder(), texture);
        self.submit();
        let readback = self.canvas_readback.as_ref()?;
        readback.map(|_| {});
        self.gpu
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .ok()?;
        let Some(rgba) = readback.rows() else {
            self.canvas_readback = None;
            return None;
        };
        readback.unmap();
        Some(rollive_media::Frame {
            width,
            height,
            rgba,
        })
    }

    /// Renders `draws` into `canvas`; draws whose source has no texture are skipped.
    pub fn render(&mut self, canvas: Canvas, draws: &[Draw]) {
        self.draw_into(canvas, draws, Some(CLEAR));
    }

    /// Paints `draws` on top of what `canvas` already holds.
    pub fn overlay(&mut self, canvas: Canvas, draws: &[Draw]) {
        self.draw_into(canvas, draws, None);
    }

    /// Renders each scene or group texture in order, dropping the ones no longer listed; a
    /// texture whose draws and pictures did not change keeps its pixels.
    pub fn render_nested(&mut self, layers: &[(Nested, Vec<Draw>)]) {
        self.nested
            .retain(|id, _| layers.iter().any(|(n, _)| n.source == *id));
        let nested = &self.nested;
        self.nested_stamps.retain(|id, _| nested.contains_key(id));
        for (nested, draws) in layers {
            let fits = self
                .nested
                .get(&nested.source)
                .is_some_and(|slot| slot.size() == nested.size);
            if !fits {
                let slot = self.slot_as(nested.size, render_usage(), self.format);
                self.nested.insert(nested.source, slot);
                self.nested_stamps.remove(&nested.source);
            }
            self.prepare(draws, self.format);
        }
        for (nested, draws) in layers {
            let own: Vec<Draw> = draws
                .iter()
                .filter(|d| d.source != nested.source)
                .copied()
                .collect();
            let stamp = self.stamp(&own);
            if self.nested_stamps.get(&nested.source) == Some(&stamp) {
                continue;
            }
            let Some(target) = self.nested.get(&nested.source) else {
                continue;
            };
            let size = float_size(target.size());
            let quads = self.quads(&own, size);
            self.encode(
                &Target::Slot(target),
                &quads,
                Some(wgpu::Color::TRANSPARENT),
            );
            self.versions.picture_changed(nested.source);
            self.nested_stamps.insert(nested.source, stamp);
            self.revision += 1;
        }
    }

    /// Blends `source` over `target` at `alpha` (0 keeps `target`, 1 replaces it).
    pub fn blend(&mut self, target: Canvas, source: Canvas, alpha: f32) {
        let size = float_size(self.size);
        self.pipeline(self.format, BlendMode::Normal);
        let (Some(from), Some(to)) = (self.canvases.get(&source), self.canvases.get(&target))
        else {
            return;
        };
        let draw = Draw {
            alpha,
            ..Draw::stretched(SourceId::default(), whole(size))
        };
        let quads = [Quad {
            bind_group: &from.bind_group,
            vertices: quad(&draw, stretched(from), size),
            mode: BlendMode::Normal,
            raw: false,
        }];
        self.encode(&Target::Slot(to), &quads, None);
        self.written(target);
    }

    /// The size of the coordinates `canvas` is drawn in: the base resolution, however small a
    /// scene or source is shown, except on the vertical canvases.
    fn space(&self, canvas: Canvas) -> (u32, u32) {
        match (canvas, self.canvases.get(&canvas)) {
            (canvas, Some(slot)) if canvas.vertical() => slot.size(),
            _ => self.size,
        }
    }

    /// Draws into `canvas`; a clearing render whose draws and pictures match the canvas's last
    /// one is skipped, since the canvas already holds that picture.
    fn draw_into(&mut self, canvas: Canvas, draws: &[Draw], clear: Option<wgpu::Color>) {
        let stamp = clear.is_some().then(|| self.stamp(draws));
        if stamp.is_some() && self.stamps.get(&canvas) == stamp.as_ref() {
            return;
        }
        let size = float_size(self.space(canvas));
        self.prepare(draws, self.format);
        let quads = self.quads(draws, size);
        let Some(target) = self.canvases.get(&canvas) else {
            return;
        };
        self.encode(&Target::Slot(target), &quads, clear);
        self.written(canvas);
        if let Some(stamp) = stamp {
            self.stamps.insert(canvas, stamp);
        }
    }

    /// Builds the pipelines `draws` blend with.
    fn prepare(&mut self, draws: &[Draw], format: wgpu::TextureFormat) {
        for draw in draws {
            let format = if draw.blend_method == BlendMethod::SrgbOff {
                raw_format(format)
            } else {
                format
            };
            self.pipeline(format, draw.blend_mode);
        }
    }

    fn quads(&self, draws: &[Draw], target: (f32, f32)) -> Vec<Quad<'_>> {
        draws
            .iter()
            .filter_map(|d| {
                let picture = self.drawn(d.source)?;
                let raw = d.blend_method == BlendMethod::SrgbOff;
                let source = QuadSource {
                    size: picture.size,
                    texture: picture.slot.size(),
                    premultiplied: picture.premultiplied,
                };
                Some(Quad {
                    bind_group: if raw {
                        &picture.slot.raw_bind_group
                    } else {
                        &picture.slot.bind_group
                    },
                    vertices: quad(d, source, target),
                    mode: d.blend_mode,
                    raw,
                })
            })
            .collect()
    }

    /// Paints `layers` in order into `view` (e.g. a window surface of `target_size` pixels) and
    /// submits the frame so far, ready for the view to be presented.
    pub fn present(
        &mut self,
        view: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        target_size: (f32, f32),
        layers: &[Present],
    ) {
        self.draw_layers(view, format, target_size, layers);
        self.submit();
    }

    fn draw_layers(
        &mut self,
        view: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        target_size: (f32, f32),
        layers: &[Present],
    ) {
        self.pipeline(format, BlendMode::Normal);
        for layer in layers {
            if let Present::Fill(rgba, _) = layer
                && !self.fills.contains_key(rgba)
            {
                let slot = self.solid(*rgba);
                self.fills.insert(*rgba, slot);
            }
        }
        let quads: Vec<Quad<'_>> = layers
            .iter()
            .filter_map(|layer| {
                let (slot, draw) = match layer {
                    Present::Fill(rgba, rect) => (
                        self.fills.get(rgba)?,
                        Draw::stretched(SourceId::default(), *rect),
                    ),
                    Present::Canvas(canvas, rect, clip) => {
                        let slot = self.canvases.get(canvas)?;
                        let draw = match clip {
                            Some(clip) => {
                                Draw::new(SourceId::default(), clipped(*rect, *clip, slot.size())?)
                            }
                            None => Draw::stretched(SourceId::default(), *rect),
                        };
                        (slot, draw)
                    }
                    Present::Overlay(id, rect) => (
                        self.overlays.get(id)?,
                        Draw::stretched(SourceId::default(), *rect),
                    ),
                };
                Some(Quad {
                    bind_group: &slot.bind_group,
                    vertices: quad(&draw, stretched(slot), target_size),
                    mode: BlendMode::Normal,
                    raw: false,
                })
            })
            .collect();
        self.encode(&Target::View(view, format), &quads, Some(CLEAR));
    }

    /// Encodes `quads` in order, one render pass per run of quads writing the same view.
    fn encode(&self, target: &Target<'_>, quads: &[Quad<'_>], clear: Option<wgpu::Color>) {
        let vertices: Vec<Vertex> = quads.iter().flat_map(|q| q.vertices).collect();
        let data: &[u8] = bytemuck::cast_slice(&vertices);
        let region = (!data.is_empty()).then(|| {
            let (buffer, start) = self.vertices.borrow_mut().push(data);
            (buffer, start..start + data.len() as u64)
        });
        let mut frame = self.frame.borrow_mut();
        let encoder = frame.encoder();
        let mut runs: Vec<(bool, std::ops::Range<usize>)> = Vec::new();
        for (index, q) in quads.iter().enumerate() {
            let raw = q.raw && matches!(target, Target::Slot(_));
            match runs.last_mut() {
                Some((last, range)) if *last == raw => range.end = index + 1,
                _ => runs.push((raw, index..index + 1)),
            }
        }
        if runs.is_empty() {
            runs.push((false, 0..0));
        }
        let mut load = clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear);
        for (raw, range) in runs {
            let (view, format) = match target {
                Target::Slot(slot) => (slot.view(raw), slot.format(raw)),
                Target::View(view, format) => ((*view).clone(), *format),
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            load = wgpu::LoadOp::Load;
            if let Some((buffer, range)) = &region {
                pass.set_vertex_buffer(0, buffer.slice(range.clone()));
            }
            for index in range {
                let q = &quads[index];
                let Some(pipeline) = self.pipelines.get(&(format, q.mode)) else {
                    continue;
                };
                let first = u32::try_from(index * 6).unwrap_or(u32::MAX);
                pass.set_pipeline(pipeline);
                pass.set_bind_group(0, q.bind_group, &[]);
                pass.draw(first..first + 6, 0..1);
            }
        }
    }

    fn pipeline(&mut self, format: wgpu::TextureFormat, mode: BlendMode) {
        if self.pipelines.contains_key(&(format, mode)) {
            return;
        }
        let attributes = wgpu::vertex_attr_array![
            0 => Float32x2,
            1 => Float32x2,
            2 => Float32,
            3 => Float32,
            4 => Float32x4,
            5 => Float32
        ];
        let pipeline = pipeline(
            &self.gpu,
            &pipeline_layout(&self.gpu, &self.layout),
            &self.shader,
            FRAGMENT_ENTRY,
            (format, Some(blend_state(mode))),
            &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &attributes,
            })],
        );
        self.pipelines.insert((format, mode), pipeline);
    }

    fn slot(&self, size: (u32, u32), usage: wgpu::TextureUsages) -> TextureSlot {
        self.slot_as(size, usage, CANVAS_FORMAT)
    }

    fn slot_as(
        &self,
        size: (u32, u32),
        usage: wgpu::TextureUsages,
        format: wgpu::TextureFormat,
    ) -> TextureSlot {
        TextureSlot::new(&self.gpu, &self.layout, &self.sampler, size, usage, format)
    }
}

/// The picture entering `source`'s filters: its deinterlaced frame or the frame itself.
fn input<'a>(
    sources: &'a HashMap<SourceId, TextureSlot>,
    deinterlacers: &'a HashMap<SourceId, Deinterlacer>,
    source: SourceId,
) -> Option<&'a TextureSlot> {
    let uploaded = sources.get(&source)?;
    Some(
        deinterlacers
            .get(&source)
            .and_then(|d| d.output.as_ref())
            .unwrap_or(uploaded),
    )
}

#[allow(
    clippy::cast_precision_loss,
    reason = "texture sizes are far below 2^24"
)]
fn float_size(size: (u32, u32)) -> (f32, f32) {
    (size.0 as f32, size.1 as f32)
}

fn whole(size: (f32, f32)) -> crate::layout::Rect {
    crate::layout::Rect {
        x: 0.0,
        y: 0.0,
        width: size.0,
        height: size.1,
    }
}

/// A canvas or fill sampled whole.
fn stretched(slot: &TextureSlot) -> QuadSource {
    QuadSource {
        size: slot.size(),
        texture: slot.size(),
        premultiplied: false,
    }
}

fn upload_usage() -> wgpu::TextureUsages {
    wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_DST
        | wgpu::TextureUsages::COPY_SRC
}
