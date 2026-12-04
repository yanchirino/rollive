use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use rollive_content::Animation;
use rollive_media::{Frame, encoded_alpha};
use rollive_scene::ImageSettings;

/// How often a shown image checks whether its file changed.
pub const IMAGE_CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// What an image source asks of the canvas this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageChange {
    Show(Frame),
    Clear,
}

/// One image source: decoded when shown, reloaded when its file changes and, with
/// `unload_when_hidden`, freed while hidden. An animated GIF plays from its first frame each
/// time the source becomes active.
#[derive(Debug)]
pub struct ImageContent {
    settings: ImageSettings,
    modified: Option<SystemTime>,
    checked: Option<Instant>,
    animation: Option<Animation>,
    failed: bool,
    shown_frame: Option<usize>,
    started: Instant,
    active: bool,
}

impl ImageContent {
    pub fn new(settings: ImageSettings, now: Instant) -> Self {
        Self {
            settings,
            modified: None,
            checked: None,
            animation: None,
            failed: false,
            shown_frame: None,
            started: now,
            active: false,
        }
    }

    pub fn settings(&self) -> &ImageSettings {
        &self.settings
    }

    pub fn update(&mut self, showing: bool, active: bool, now: Instant) -> Option<ImageChange> {
        if active && !self.active {
            self.started = now;
            self.shown_frame = None;
        }
        self.active = active;
        if self.settings.unload_when_hidden && !showing {
            self.checked = None;
            self.failed = false;
            if self.animation.take().is_some() {
                self.shown_frame = None;
                return Some(ImageChange::Clear);
            }
            return None;
        }
        let due = self
            .checked
            .is_none_or(|at| now.saturating_duration_since(at) >= IMAGE_CHECK_INTERVAL);
        if due && (showing || self.checked.is_none()) {
            self.checked = Some(now);
            let modified = std::fs::metadata(&self.settings.path)
                .and_then(|m| m.modified())
                .ok();
            let changed = self.modified != modified;
            self.modified = modified;
            if changed || (self.animation.is_none() && !self.failed) {
                self.load(now);
                self.failed = self.animation.is_none();
            }
        }
        let animation = self.animation.as_ref()?;
        if !showing && self.shown_frame.is_some() {
            return None;
        }
        let elapsed = u64::try_from(now.saturating_duration_since(self.started).as_millis())
            .unwrap_or(u64::MAX);
        let index = animation.frame_at(elapsed);
        if self.shown_frame == Some(index) {
            return None;
        }
        self.shown_frame = Some(index);
        animation
            .frames
            .get(index)
            .map(|(frame, _)| ImageChange::Show(frame.clone()))
    }

    fn load(&mut self, now: Instant) {
        self.shown_frame = None;
        self.started = now;
        self.animation =
            Animation::load(Path::new(&self.settings.path))
                .ok()
                .map(|mut animation| {
                    if !self.settings.linear_alpha {
                        for (frame, _) in &mut animation.frames {
                            encoded_alpha(&mut frame.rgba);
                        }
                    }
                    animation
                });
    }
}
