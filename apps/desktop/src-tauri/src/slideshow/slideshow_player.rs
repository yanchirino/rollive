use std::time::Instant;

use rollive_scene::{MediaCommand, MediaStatus, SlidePosition, SlideshowSettings, SourceId};

use super::slide_composer::compose;
use super::slide_files::slide_files;
use super::slide_loader::SlideLoader;
use super::slide_view::SlideView;
use super::slideshow_state::SlideshowState;
use crate::media::MediaFrame;

/// One slideshow: its slide timing, its decoded slides and the picture they make.
#[derive(Debug)]
pub struct SlideshowPlayer {
    settings: SlideshowSettings,
    state: SlideshowState,
    loader: SlideLoader,
    active: bool,
    drawn: Option<SlideView>,
}

impl SlideshowPlayer {
    pub fn new(settings: SlideshowSettings, active: bool, now: Instant) -> Self {
        let files = slide_files(&settings.files);
        let mut state = SlideshowState::new(&settings, files.len(), now);
        if active {
            state.activate();
        }
        let loader = SlideLoader::new(files, (settings.width, settings.height));
        Self {
            settings,
            state,
            loader,
            active,
            drawn: None,
        }
    }

    pub fn settings(&self) -> &SlideshowSettings {
        &self.settings
    }

    pub fn state(&self) -> &SlideshowState {
        &self.state
    }

    pub fn set_active(&mut self, active: bool) {
        if active != self.active {
            self.active = active;
            if active {
                self.state.activate();
            } else {
                self.state.deactivate();
            }
        }
    }

    pub fn tick(&mut self, now: Instant) {
        self.state.tick(now);
    }

    pub fn command(&mut self, command: MediaCommand, now: Instant) {
        self.state.command(command, now);
    }

    /// The picture at `now` when it changed since the last call.
    pub fn video(&mut self, now: Instant) -> Option<MediaFrame> {
        let view = self.state.view(now);
        let also: Vec<usize> = view.from.into_iter().chain(view.to).collect();
        self.loader.keep_near(self.state.current(), &also);
        let arrived = self.loader.receive();
        if !arrived && self.drawn == Some(view) {
            return None;
        }
        self.drawn = Some(view);
        let size = (self.settings.width, self.settings.height);
        let loader = &self.loader;
        let frame = compose(view, self.settings.transition, size, &|i| loader.slide(i));
        Some(MediaFrame::Show(frame))
    }

    pub fn status(&self, source: SourceId) -> MediaStatus {
        MediaStatus {
            source,
            state: self.state.state(),
            position_ms: 0,
            duration_ms: None,
            slide: Some(SlidePosition {
                index: u32::try_from(self.state.current()).unwrap_or(u32::MAX),
                count: u32::try_from(self.state.count()).unwrap_or(u32::MAX),
            }),
        }
    }
}
