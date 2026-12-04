use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use rollive_media::{NativeSurface, PixelBufferPool, SurfaceFormat};
use rollive_setup::{ColorFormat, PlaneShape};

use super::super::device::Gpu;
use super::super::surface_import::import_plane;
use super::mix_settings::MixSettings;
use super::readout::Readout;
use super::surface_frame::SurfaceFrame;
use super::surface_miss::SurfaceMiss;

/// A frame whose planes went into a surface (`None` when the pool had none free) and whether
/// the GPU has finished drawing it.
type Drawn = (Option<SurfaceFrame>, Arc<AtomicBool>);

/// Encoder planes drawn into pooled `IOSurface`s, each handed out on the step after it was drawn
/// once the GPU has finished with it, so neither the render nor the encoder waits. A skipped
/// step or new settings start over, so the step after it comes back empty.
#[derive(Debug)]
pub struct LaggedSurfaces {
    gpu: Gpu,
    pool: Option<(MixSettings, Option<PixelBufferPool>)>,
    last: Option<(u64, MixSettings)>,
    drawn: VecDeque<Drawn>,
    unsubmitted: Vec<Arc<AtomicBool>>,
}

impl LaggedSurfaces {
    pub fn new(gpu: &Gpu) -> Self {
        Self {
            gpu: gpu.clone(),
            pool: None,
            last: None,
            drawn: VecDeque::new(),
            unsubmitted: Vec::new(),
        }
    }

    /// Starts `step` with `settings` and hands out the oldest frame once the GPU is done with it.
    pub fn begin(&mut self, step: u64, settings: MixSettings) -> Option<Readout> {
        let follows = self
            .last
            .is_some_and(|(last, previous)| last + 1 == step && previous == settings);
        self.last = Some((step, settings));
        if !follows {
            self.drawn.clear();
        }
        if self.drawn.is_empty() {
            return None;
        }
        self.gpu.device.poll(wgpu::PollType::Poll).ok()?;
        if !self.drawn.front()?.1.load(Ordering::Acquire) {
            return None;
        }
        let (frame, _) = self.drawn.pop_front()?;
        Some(frame.map_or(Readout::Skipped, Readout::Surface))
    }

    /// Render targets over a free surface's planes, laid out as `planes`, for this step's frame.
    pub fn targets(
        &mut self,
        settings: &MixSettings,
        planes: &[(PlaneShape, wgpu::TextureFormat)],
    ) -> Result<Vec<(PlaneShape, wgpu::Texture)>, SurfaceMiss> {
        let pool = self.pool(settings).ok_or(SurfaceMiss::Unavailable)?;
        let Some(buffer) = pool.buffer() else {
            self.drawn
                .push_back((None, Arc::new(AtomicBool::new(true))));
            return Err(SurfaceMiss::Exhausted);
        };
        let surface = NativeSurface::IoSurface(buffer);
        let targets = planes
            .iter()
            .enumerate()
            .map(|(index, (shape, format))| {
                let size = (shape.width, shape.height);
                let usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
                Some((
                    *shape,
                    import_plane(&self.gpu, &surface, index, size, *format, usage)?,
                ))
            })
            .collect::<Option<Vec<_>>>();
        let Some(targets) = targets else {
            self.pool = Some((*settings, None));
            return Err(SurfaceMiss::Unavailable);
        };
        let done = Arc::new(AtomicBool::new(false));
        self.unsubmitted.push(Arc::clone(&done));
        let frame = SurfaceFrame {
            surface,
            size: settings.output,
            rendered: Instant::now(),
        };
        self.drawn.push_back((Some(frame), done));
        Ok(targets)
    }

    /// Marks the frames drawn in the submit that just went out as done once the GPU finishes it.
    pub fn submitted(&mut self) {
        let flags = std::mem::take(&mut self.unsubmitted);
        if !flags.is_empty() {
            self.gpu.queue.on_submitted_work_done(move || {
                for flag in flags {
                    flag.store(true, Ordering::Release);
                }
            });
        }
    }

    /// The pool for `settings`, kept while the output size and format hold.
    fn pool(&mut self, settings: &MixSettings) -> Option<&PixelBufferPool> {
        let fits = self.pool.as_ref().is_some_and(|(made, _)| {
            made.output == settings.output && made.color.format == settings.color.format
        });
        if !fits {
            let pool = surface_format(settings)
                .and_then(|format| PixelBufferPool::new(settings.output, format));
            self.pool = Some((*settings, pool));
        }
        self.pool.as_ref()?.1.as_ref()
    }
}

fn surface_format(settings: &MixSettings) -> Option<SurfaceFormat> {
    if !settings.color.fits_surface() {
        return None;
    }
    match settings.color.format {
        ColorFormat::Nv12 => Some(SurfaceFormat::Nv12),
        ColorFormat::P010 => Some(SurfaceFormat::P010),
        _ => None,
    }
}
