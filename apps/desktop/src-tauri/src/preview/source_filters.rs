use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rollive_content::{load_image, load_lut};
use rollive_media::VideoFrame;
use rollive_render::Compositor;
use rollive_scene::{FilterKind, SceneCollection, Source, SourceId};

use super::async_delay::AsyncDelay;

/// Deinterlaces frame-delivering sources and runs each visible source through its enabled video
/// filters, loading LUT and mask files on first use, and holds live frames back for async delays.
#[derive(Debug, Default)]
pub struct SourceFilters {
    unreadable: HashSet<String>,
    delayed: AsyncDelay,
}

impl SourceFilters {
    pub fn apply(
        &mut self,
        compositor: &mut Compositor,
        scenes: &SceneCollection,
        now: Duration,
        visible: impl Fn(SourceId) -> bool,
    ) {
        for source in scenes.all_sources().filter(|s| visible(s.id)) {
            if source.kind.is_async_video() {
                compositor.deinterlace(source.id, source.deinterlace, now);
            }
            let kinds: Vec<&FilterKind> = source
                .filters
                .iter()
                .filter(|f| f.enabled && !f.kind.is_audio())
                .map(|f| &f.kind)
                .collect();
            for kind in &kinds {
                match kind {
                    FilterKind::Lut { path, .. } => self.load_lut(compositor, path),
                    FilterKind::ImageMask { path, .. } => self.load_mask(compositor, path),
                    _ => {}
                }
            }
            compositor.apply_filters(source.id, &kinds, now);
        }
    }

    /// Holds live frames that arrived at `now` back by their source's async delay; returns the
    /// frames due for upload.
    pub fn delay(
        &mut self,
        frames: Vec<(SourceId, Arc<VideoFrame>)>,
        scenes: &SceneCollection,
        now: Duration,
    ) -> Vec<(SourceId, Arc<VideoFrame>)> {
        self.delayed.retain(|id| scenes.source(id).is_ok());
        frames
            .into_iter()
            .filter_map(|(id, frame)| {
                let ms = scenes.source(id).map_or(0, Source::async_delay_ms);
                Some((id, self.delayed.delay(id, frame, ms, now)?))
            })
            .collect()
    }

    fn wanted(&self, path: &str, loaded: bool) -> bool {
        !path.is_empty() && !loaded && !self.unreadable.contains(path)
    }

    fn load_lut(&mut self, compositor: &mut Compositor, path: &str) {
        if !self.wanted(path, compositor.has_lut(path)) {
            return;
        }
        match load_lut(Path::new(path)) {
            Ok(lut) => compositor.set_lut(path, &lut),
            Err(_) => {
                self.unreadable.insert(path.to_string());
            }
        }
    }

    fn load_mask(&mut self, compositor: &mut Compositor, path: &str) {
        if !self.wanted(path, compositor.has_mask(path)) {
            return;
        }
        match load_image(Path::new(path)) {
            Ok(image) => compositor.set_mask(path, (image.width, image.height), &image.rgba),
            Err(_) => {
                self.unreadable.insert(path.to_string());
            }
        }
    }
}
