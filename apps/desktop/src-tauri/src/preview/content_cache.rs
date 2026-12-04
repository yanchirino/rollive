use std::collections::HashMap;
use std::time::Instant;

use rollive_content::{Frame, TextRenderer};
use rollive_scene::{Activity, SceneCollection, SourceId, SourceKind};

use super::image_content::{ImageChange, ImageContent};
use super::text_content::TextContent;

/// Pixels to upload this frame, colours to set, sources to blank and the sources that still
/// exist.
#[derive(Debug, Default, PartialEq)]
pub struct ContentChanges {
    pub uploads: Vec<(SourceId, Frame)>,
    /// Packed `0xRRGGBBAA` colour and the size the source stands for.
    pub colors: Vec<(SourceId, u32, (u32, u32))>,
    pub clears: Vec<SourceId>,
    pub alive: Vec<SourceId>,
}

/// Produces the pixels of colour, image and text sources only when they change.
#[allow(missing_debug_implementations, reason = "holds the font database")]
pub struct ContentCache {
    colors: HashMap<SourceId, SourceKind>,
    images: HashMap<SourceId, ImageContent>,
    texts: HashMap<SourceId, TextContent>,
    text: TextRenderer,
}

impl ContentCache {
    pub fn new() -> Self {
        Self {
            colors: HashMap::new(),
            images: HashMap::new(),
            texts: HashMap::new(),
            text: TextRenderer::new(),
        }
    }

    pub fn changes(&mut self, collection: &SceneCollection, now: Instant) -> ContentChanges {
        let mut changes = ContentChanges::default();
        let activity = Activity::of(collection);
        for source in collection.all_sources() {
            changes.alive.push(source.id);
            match &source.kind {
                SourceKind::Color {
                    rgba,
                    width,
                    height,
                } => {
                    if self.colors.get(&source.id) != Some(&source.kind) {
                        self.colors.insert(source.id, source.kind.clone());
                        changes.colors.push((source.id, *rgba, (*width, *height)));
                    }
                }
                SourceKind::Image(settings) => {
                    let image = self
                        .images
                        .entry(source.id)
                        .or_insert_with(|| ImageContent::new(settings.clone(), now));
                    if image.settings() != settings {
                        *image = ImageContent::new(settings.clone(), now);
                    }
                    let showing = activity.is_showing(source.id);
                    match image.update(showing, activity.is_active(source.id), now) {
                        Some(ImageChange::Show(frame)) => changes.uploads.push((source.id, frame)),
                        Some(ImageChange::Clear) => changes.clears.push(source.id),
                        None => {}
                    }
                }
                SourceKind::Text(settings) => {
                    let text = self
                        .texts
                        .entry(source.id)
                        .or_insert_with(|| TextContent::new(settings.clone()));
                    if text.settings() != settings {
                        *text = TextContent::new(settings.clone());
                    }
                    match text.update(&mut self.text) {
                        Some(Some(frame)) => changes.uploads.push((source.id, frame)),
                        Some(None) => changes.clears.push(source.id),
                        None => {}
                    }
                }
                _ => {}
            }
        }
        let kind_is = |id: &SourceId, wanted: fn(&SourceKind) -> bool| {
            collection.source(*id).is_ok_and(|s| wanted(&s.kind))
        };
        self.colors
            .retain(|id, _| kind_is(id, |k| matches!(k, SourceKind::Color { .. })));
        self.images
            .retain(|id, _| kind_is(id, |k| matches!(k, SourceKind::Image(_))));
        self.texts
            .retain(|id, _| kind_is(id, |k| matches!(k, SourceKind::Text(_))));
        changes
    }
}

impl Default for ContentCache {
    fn default() -> Self {
        Self::new()
    }
}
