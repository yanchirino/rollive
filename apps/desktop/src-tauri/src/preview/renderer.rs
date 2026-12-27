use std::collections::HashMap;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use rollive_ext::{Chain, ExtJob, ExtWorker};
use rollive_guest::media::FEED_SIZE;
use rollive_media::VideoFrame;
use rollive_output::{EncoderPool, KeyedPicture, PictureKey};
use rollive_realtime::LatencyActivity;
use rollive_render::{
    Canvas, Compositor, FrameClock, Gpu, GpuError, ItemFades, PlaneTarget, Readout,
};
use rollive_scene::{SceneCollection, SceneId, SourceId, SourceKind};
use rollive_setup::{AppPrefs, ColorSettings, FrameRate, OutputCanvas, Setup};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use super::capture_manager::CaptureManager;
use super::capture_targets::capture_targets;
use super::content_cache::ContentCache;
use super::frame_plan::{FramePlan, plan};
use super::idle_rate::tick_rate;
use super::layout::PreviewLayout;
use super::pixels_in::PixelsIn;
use super::presented::Presented;
use super::preview_handle::PreviewHandle;
use super::projector_surfaces::ProjectorSurfaces;
use super::render_meter::RenderMeter;
use super::source_filters::SourceFilters;
use super::surface::{configure_surface, present_surface};
use super::switch::Switch;
use super::switch_steps::SwitchSteps;
use super::transition_handle::TransitionHandle;
use super::visible_sources::VisibleSources;
use crate::browser::BrowserHub;
use crate::encoding::mix_settings;
use crate::ext::ExtCatalog;
use crate::guests::{GuestHub, guest_sources};
use crate::media::{MediaHub, StatusThrottle};
use crate::projector::{
    LabelTexts, MultiviewLook, ProjectorHub, label_layers, projector_labels, projector_layout,
};
use crate::recording::RecordingHandle;
use crate::replay::{ReplayHandle, replay_target};
use crate::setups::SetupFeed;
use crate::setups::support::SetupState;
use crate::shared::{AppEvent, lock};
use crate::virtual_camera::VirtualCameraHandle;

/// Attaches a GPU surface beneath the transparent webview and renders on a dedicated thread.
pub fn start(
    app: AppHandle,
    window: &WebviewWindow,
    recording: RecordingHandle,
    guests: GuestHub,
    replay: ReplayHandle,
    pool: EncoderPool,
) -> Result<PreviewHandle, GpuError> {
    let size = window.inner_size().map_or((1, 1), |s| (s.width, s.height));
    let instance = wgpu::Instance::default();
    let surface = instance.create_surface(window.clone())?;
    let projectors = app.state::<ProjectorHub>().inner().clone();
    projectors.set_instance(instance.clone());
    let gpu = Gpu::new(instance, Some(&surface))?;
    app.state::<BrowserHub>().attach_gpu(&gpu);
    let config = configure_surface(&surface, &gpu, size).ok_or(GpuError::Unsupported)?;
    let handle = PreviewHandle::default();
    handle.resize(size);
    let shared = handle.clone();
    let media = app.state::<MediaHub>().inner().clone();
    thread::spawn(move || {
        rollive_realtime::raise_thread_priority();
        let mut renderer = Renderer {
            app,
            shared,
            recording,
            guests,
            replay,
            pool,
            projectors,
            media,
            surface,
            config,
            compositor: Compositor::new(gpu, (1, 1)),
            content: ContentCache::new(),
            captures: CaptureManager::default(),
            last_program: None,
            switch: Switch::default(),
            filters: SourceFilters::default(),
            extensions: ExtWorker::new(),
            started: Instant::now(),
            statuses: StatusThrottle::default(),
            rate: FrameRate::default(),
            clock: FrameClock::new(FrameRate::default(), Instant::now()),
            lagged: 0,
            meter: RenderMeter::default(),
            readback: None,
            fades: ItemFades::default(),
            windows: ProjectorSurfaces::default(),
            labels: LabelTexts::default(),
            activity: LatencyActivity::default(),
            idle: true,
            presented: None,
        };
        loop {
            renderer.frame();
        }
    });
    Ok(handle)
}

/// The render thread's state, carried from one frame to the next.
struct Renderer {
    app: AppHandle,
    shared: PreviewHandle,
    recording: RecordingHandle,
    guests: GuestHub,
    replay: ReplayHandle,
    pool: EncoderPool,
    projectors: ProjectorHub,
    media: MediaHub,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    compositor: Compositor,
    content: ContentCache,
    captures: CaptureManager,
    last_program: Option<SceneId>,
    switch: Switch,
    filters: SourceFilters,
    extensions: ExtWorker,
    started: Instant,
    statuses: StatusThrottle,
    rate: FrameRate,
    clock: FrameClock,
    lagged: u64,
    meter: RenderMeter,
    readback: Option<Duration>,
    fades: ItemFades,
    windows: ProjectorSurfaces,
    labels: LabelTexts,
    activity: LatencyActivity,
    idle: bool,
    presented: Option<Presented>,
}

impl Renderer {
    fn frame(&mut self) {
        thread::sleep(self.clock.tick(Instant::now()));
        let frame_start = Instant::now();
        let (layout, size) = self.shared.snapshot();
        self.resize(size);
        let (setup, prefs) = self.app.state::<SetupFeed>().snapshot();
        let reconfigured = self.windows.sync(&self.projectors, &self.compositor);
        let shown = match setup {
            Some(setup) => self.render(&setup, &prefs, &layout),
            None => Vec::new(),
        };
        let presented = Presented {
            revision: self.compositor.revision(),
            size,
            layout,
            projectors: shown,
        };
        if reconfigured || !self.idle || self.presented.as_ref() != Some(&presented) {
            if !present_surface(
                &mut self.compositor,
                &self.surface,
                &self.config,
                &presented.layout.layers,
            ) {
                self.presented = None;
                self.compositor.end_frame();
                return;
            }
            self.windows
                .present(&mut self.compositor, &presented.projectors);
            self.presented = Some(presented);
        }
        self.compositor.end_frame();
        if self.shared.set_source_sizes(self.compositor.source_sizes()) {
            let _ = self
                .app
                .emit(AppEvent::SourceSizes.name(), self.shared.source_sizes());
        }
        self.meter
            .frame(frame_start, frame_start.elapsed(), self.readback.take());
        self.shared
            .set_render_stats(self.meter.stats(self.clock.rendered(), self.clock.lagged()));
    }

    fn resize(&mut self, size: (u32, u32)) {
        if (self.config.width, self.config.height) != size && size.0 > 0 && size.1 > 0 {
            (self.config.width, self.config.height) = size;
            self.surface
                .configure(&self.compositor.gpu().device, &self.config);
        }
    }

    /// Renders every canvas of the setup and hands the program out; the projector layouts to
    /// present come back.
    fn render(
        &mut self,
        setup: &Setup,
        prefs: &AppPrefs,
        layout: &PreviewLayout,
    ) -> Vec<(String, PreviewLayout)> {
        let recording_now = self.recording.is_active();
        self.replay.sync(&self.pool, replay_target(setup));
        self.activity.set_active(self.pool.is_active());
        self.idle = !self.pool.is_active()
            && !recording_now
            && !self.replay.is_active()
            && self.guests.feed_targets().is_empty()
            && !self.app.state::<VirtualCameraHandle>().is_on();
        let steps = self.advance_switch(setup);
        self.fades.update(&setup.scenes, self.started.elapsed());
        let mut shown = projector_layouts(setup, prefs, &self.projectors);
        let frame = self.plan_frame(setup, layout, &shown, &steps);
        let visible = VisibleSources::new(&setup.scenes, &frame);
        self.upload_sources(setup, prefs, recording_now, &visible);
        self.upload_players(setup);
        self.filters.apply(
            &mut self.compositor,
            &setup.scenes,
            self.started.elapsed(),
            |id| visible.contains(id),
        );
        mark_cut(&self.recording, &mut self.last_program, &setup.scenes);
        self.render_canvases(&frame);
        self.switch
            .finish(&mut self.compositor, &steps, setup, Instant::now());
        self.readback = deliver(&mut self.compositor, setup, &self.guests, &self.pool);
        add_labels(
            &mut self.compositor,
            &mut self.labels,
            setup,
            prefs,
            &self.projectors,
            &mut shown,
        );
        shown
    }

    fn advance_switch(&mut self, setup: &Setup) -> SwitchSteps {
        let transition = self.shared.transition();
        let shared = &self.shared;
        let steps = self
            .switch
            .advance(setup, transition, Instant::now(), || shared.source_sizes());
        if let Some(id) = self.switch.take_unreadable()
            && transition.mark_unreadable(id)
        {
            let _ = self
                .app
                .emit(AppEvent::StingerState.name(), transition.unreadable());
        }
        publish_transition(&self.app, transition, steps.is_running());
        self.switch
            .publish_audio(transition, steps.main.as_ref(), Instant::now());
        steps
    }

    /// Plans the frame and follows its rate and canvas size.
    fn plan_frame(
        &mut self,
        setup: &Setup,
        layout: &PreviewLayout,
        shown: &[(String, PreviewLayout)],
        steps: &SwitchSteps,
    ) -> FramePlan {
        let others: Vec<PreviewLayout> = shown.iter().map(|(_, l)| l.clone()).collect();
        let frame = plan(
            setup,
            &layout.with(&others),
            self.pool.is_active(),
            steps,
            &self.fades,
        );
        let rate = tick_rate(frame.rate, self.idle);
        if rate != self.rate {
            self.rate = rate;
            self.clock = FrameClock::new(self.rate, Instant::now());
            self.lagged = 0;
        }
        self.pool.skip_frames(self.clock.lagged() - self.lagged);
        self.lagged = self.clock.lagged();
        self.compositor.set_output_color(&setup.video.color);
        self.compositor.resize(frame.base);
        frame
    }

    /// Uploads the pictures of content and extension sources, and of the capture and guest
    /// sources that are visible or recorded on their own.
    fn upload_sources(
        &mut self,
        setup: &Setup,
        prefs: &AppPrefs,
        recording_now: bool,
        visible: &VisibleSources,
    ) {
        let changes = self.content.changes(&setup.scenes, Instant::now());
        self.compositor.retain_sources(&changes.alive);
        for id in changes.clears {
            self.compositor.clear_source(id);
        }
        for (id, frame) in self.extensions.take() {
            self.compositor
                .set_pixels(id, (frame.width, frame.height), &frame.rgba);
        }
        let mut job = ExtJob {
            extensions: self
                .app
                .state::<ExtCatalog>()
                .enabled(&prefs.disabled_extensions),
            chains: extension_chains(&setup.scenes),
            sources: extension_sources(&setup.scenes, visible),
            now: self.started.elapsed(),
            ..ExtJob::default()
        };
        let mut pixels_in = PixelsIn {
            compositor: &mut self.compositor,
            job: &mut job,
        };
        for (id, pixels) in changes.uploads {
            pixels_in.upload(id, pixels);
        }
        for (id, rgba, size) in changes.colors {
            pixels_in.color(id, rgba, size);
        }
        sync_captures(
            &self.app,
            &self.shared,
            &mut self.captures,
            &setup.scenes,
            setup.video.frame_rate(),
        );
        let iso = recording_now.then(|| self.recording.iso_color()).flatten();
        let captured = self
            .captures
            .frames(|id| iso.is_some() || visible.contains(id));
        let frames = self
            .filters
            .delay(captured, &setup.scenes, self.started.elapsed());
        let mut iso_sources = Vec::new();
        for (id, pixels) in frames {
            if iso.is_some() {
                iso_sources.push(id);
            }
            pixels_in.upload_frame(id, &pixels);
        }
        let guest_frames = guest_frames(&setup.scenes, &self.guests, visible);
        for (id, pixels) in self
            .filters
            .delay(guest_frames, &setup.scenes, self.started.elapsed())
        {
            pixels_in.upload_frame(id, &pixels);
        }
        self.extensions.submit(job);
        match iso {
            Some(color) => record_iso(
                &mut self.compositor,
                &self.recording,
                &setup.scenes,
                &color,
                &iso_sources,
            ),
            None => self.compositor.clear_source_mixes(),
        }
    }

    /// Uploads the pictures of media sources, slideshows and browser pages.
    fn upload_players(&mut self, setup: &Setup) {
        let now = Instant::now();
        self.media.sync(&setup.scenes, now);
        for (id, change) in self.media.frames(&setup.scenes, now) {
            change.apply(&mut self.compositor, id);
        }
        if let Some(changed) = self
            .statuses
            .changed(self.media.statuses(Instant::now()), Instant::now())
        {
            let _ = self.app.emit(AppEvent::MediaStatus.name(), changed);
        }
        let pages = self.app.state::<BrowserHub>();
        pages.sync(&setup.scenes, setup.video.frame_rate().as_f64());
        crate::chat_overlay::draw_changed(&self.app, &setup.scenes);
        for (id, change) in pages.frames() {
            change.apply(&mut self.compositor, id);
        }
    }

    fn render_canvases(&mut self, frame: &FramePlan) {
        let sized: Vec<Canvas> = frame.sizes.iter().map(|(c, _)| *c).collect();
        self.compositor.retain_canvases(&sized);
        for (canvas, size) in &frame.sizes {
            self.compositor.size_canvas(*canvas, *size);
        }
        self.compositor.render_nested(&frame.nested);
        for (canvas, draws) in &frame.canvases {
            self.compositor.render(*canvas, draws);
        }
    }
}

fn projector_layouts(
    setup: &Setup,
    prefs: &AppPrefs,
    projectors: &ProjectorHub,
) -> Vec<(String, PreviewLayout)> {
    let look = MultiviewLook::from(prefs);
    projectors
        .views()
        .into_iter()
        .filter(|view| view.shown)
        .map(|view| {
            let layout = projector_layout(setup, view.kind, view.size, &look);
            (view.label, layout)
        })
        .collect()
}

/// Draws the multiview labels over the projector windows, uploading new label pictures.
fn add_labels(
    compositor: &mut Compositor,
    labels: &mut LabelTexts,
    setup: &Setup,
    prefs: &AppPrefs,
    projectors: &ProjectorHub,
    shown: &mut [(String, PreviewLayout)],
) {
    let look = MultiviewLook::from(prefs);
    let tiles = projectors.tile_labels();
    let mut used: Vec<String> = Vec::new();
    for view in projectors.views() {
        let Some((_, layout)) = shown.iter_mut().find(|(label, _)| *label == view.label) else {
            continue;
        };
        for spot in projector_labels(setup, view.kind, view.size, &look, &tiles) {
            let Some((id, size, picture)) = labels.get(&spot.text) else {
                continue;
            };
            if let Some(picture) = picture {
                compositor.set_overlay(id, size, &picture.rgba);
            }
            layout.layers.extend(label_layers(spot.cell, id, size));
            used.push(spot.text);
        }
    }
    let texts: Vec<&str> = used.iter().map(String::as_str).collect();
    compositor.retain_overlays(&labels.retain(&texts));
}

fn sync_captures(
    app: &AppHandle,
    shared: &PreviewHandle,
    captures: &mut CaptureManager,
    scenes: &SceneCollection,
    rate: FrameRate,
) {
    for source in shared.take_restarts() {
        captures.restart(source);
    }
    captures.sync(&capture_targets(scenes, rate), Instant::now());
    if shared.set_capture_audio(captures.audio_buffers()) {
        let _ = app.emit(
            AppEvent::CaptureAudio.name(),
            shared.capture_audio_sources(),
        );
    }
    if shared.set_stopped(captures.stopped()) {
        let _ = app.emit(AppEvent::CaptureState.name(), shared.stopped());
    }
    let denied = rollive_capture::screen_denied();
    if shared.set_screen_denied(denied) {
        let _ = app.emit(AppEvent::ScreenDenied.name(), denied);
    }
}

fn publish_transition(app: &AppHandle, transition: &TransitionHandle, transitioning: bool) {
    if !transition.set_transitioning(transitioning) {
        return;
    }
    let _ = app.emit(AppEvent::TransitionState.name(), transitioning);
    if transitioning {
        return;
    }
    let swapped = lock(&app.state::<SetupState>()).finish_transition();
    if let Ok(Some(setup)) = swapped {
        let _ = app.emit(AppEvent::SetupChanged.name(), &setup);
    }
}

/// Extension sources some view shows, the only ones worth drawing.
fn extension_sources(
    scenes: &SceneCollection,
    visible: &VisibleSources,
) -> Vec<(SourceId, rollive_scene::ExtensionConfig)> {
    scenes
        .all_sources()
        .filter(|s| visible.contains(s.id))
        .filter_map(|s| match &s.kind {
            SourceKind::Extension(config) => Some((s.id, config.clone())),
            _ => None,
        })
        .collect()
}

fn extension_chains(scenes: &SceneCollection) -> HashMap<SourceId, Chain> {
    scenes
        .all_sources()
        .map(|s| (s.id, s.extension_filters()))
        .filter(|(_, chain)| !chain.is_empty())
        .collect()
}

fn guest_frames(
    scenes: &SceneCollection,
    guests: &GuestHub,
    visible: &VisibleSources,
) -> Vec<(SourceId, Arc<VideoFrame>)> {
    guest_sources(scenes, &guests.room())
        .into_iter()
        .filter(|(id, _)| visible.contains(*id))
        .filter_map(|(id, guest)| {
            Some((id, Arc::new(VideoFrame::from(guests.media().frame(guest)?))))
        })
        .collect()
}

/// Logs a cut in the recording whenever the program scene changes while recording.
fn mark_cut(recording: &RecordingHandle, last: &mut Option<SceneId>, scenes: &SceneCollection) {
    if !recording.is_active() {
        *last = None;
    } else if *last != Some(scenes.program) {
        *last = Some(scenes.program);
        if let Ok(scene) = scenes.scene(scenes.program) {
            recording.cut(scene.name.clone());
        }
    }
}

fn canvas_of(key: PictureKey) -> Canvas {
    match key.canvas {
        OutputCanvas::Main => Canvas::Program,
        OutputCanvas::Vertical => Canvas::Vertical,
    }
}

/// Hands the program to the guests' return feeds and, like the vertical canvas, to every output
/// through the shared encoders; how long the program took to reach them comes back.
fn deliver(
    compositor: &mut Compositor,
    setup: &Setup,
    guests: &GuestHub,
    pool: &EncoderPool,
) -> Option<Duration> {
    let feeds = guests.feed_targets();
    if !feeds.is_empty()
        && let Some(program) = compositor.return_feed(Canvas::Program, FEED_SIZE)
    {
        let program = Arc::new(program);
        for guest in feeds {
            guests.media().return_feed(guest, Arc::clone(&program));
        }
    }
    let keys = if pool.is_active() {
        pool.picture_keys()
    } else {
        Vec::new()
    };
    let mixes: Vec<_> = keys
        .iter()
        .map(|key| (canvas_of(*key), mix_settings(setup, *key)))
        .collect();
    compositor.retain_output_mixes(&mixes);
    let started = Instant::now();
    let mut ready = false;
    let mut pictures = Vec::with_capacity(keys.len());
    for (key, (canvas, settings)) in keys.into_iter().zip(&mixes) {
        let target = if pool.reads_surfaces(key) {
            PlaneTarget::Surface
        } else {
            PlaneTarget::Readback
        };
        compositor.set_plane_target(*canvas, settings, target);
        match compositor.mix_output(*canvas, settings) {
            Some(Readout::Frame(frame)) => pictures.extend(KeyedPicture::new(key, frame)),
            #[cfg(target_os = "macos")]
            Some(Readout::Surface(frame)) => pictures.extend(KeyedPicture::new(key, frame)),
            Some(Readout::Skipped) => {}
            None => continue,
        }
        ready = true;
    }
    if !ready {
        return None;
    }
    let delivered = !pictures.is_empty();
    pool.push_video(pictures);
    delivered.then(|| started.elapsed())
}

/// Converts each ISO source's new picture on the GPU and hands its recording the one converted
/// on the source's previous picture.
fn record_iso(
    compositor: &mut Compositor,
    recording: &RecordingHandle,
    scenes: &SceneCollection,
    color: &ColorSettings,
    sources: &[SourceId],
) {
    for id in sources {
        if let Ok(source) = scenes.source(*id) {
            match compositor.mix_source(*id, color) {
                Some(Readout::Frame(frame)) => recording.push_iso_video(*id, &source.name, frame),
                Some(Readout::Skipped) => recording.skip_iso_video(*id),
                _ => {}
            }
        }
    }
}
