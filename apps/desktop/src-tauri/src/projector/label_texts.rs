use std::collections::HashMap;

use rollive_content::TextRenderer;
use rollive_media::Frame;
use rollive_scene::{TextFont, TextSettings};

/// Pixel size labels are drawn at before being scaled into their cell.
const LABEL_FONT_SIZE: f32 = 64.0;
const LABEL_STYLE: &str = "Bold";

/// Label pictures by text, each under an overlay id of its own.
#[derive(Default)]
#[allow(
    missing_debug_implementations,
    reason = "the text renderer is not Debug"
)]
pub struct LabelTexts {
    renderer: Option<TextRenderer>,
    known: HashMap<String, (u64, (u32, u32))>,
    next: u64,
}

/// A label's overlay id and picture size, with the picture when it was just drawn.
pub type LabelText = (u64, (u32, u32), Option<Frame>);

impl LabelTexts {
    /// `text`'s overlay; the picture comes along only the first time, to be uploaded.
    pub fn get(&mut self, text: &str) -> Option<LabelText> {
        if let Some((id, size)) = self.known.get(text) {
            return Some((*id, *size, None));
        }
        let settings = TextSettings {
            font: TextFont {
                style: LABEL_STYLE.into(),
                size: LABEL_FONT_SIZE,
                ..TextFont::default()
            },
            ..TextSettings::manual(text)
        };
        let frame = self
            .renderer
            .get_or_insert_with(TextRenderer::new)
            .render(text, &settings)
            .ok()?;
        self.next += 1;
        let size = (frame.width, frame.height);
        self.known.insert(text.to_owned(), (self.next, size));
        Some((self.next, size, Some(frame)))
    }

    /// Forgets every label but `texts`; the overlay ids still in use.
    pub fn retain(&mut self, texts: &[&str]) -> Vec<u64> {
        self.known.retain(|text, _| texts.contains(&text.as_str()));
        self.known.values().map(|(id, _)| *id).collect()
    }
}
