use rollive_chat::ChatMessage;
use rollive_scene::{ChatOverlaySettings, FeaturedSettings, OverlayStyle, TextFont};
use serde::Serialize;

use super::chat_lines::chat_lines;
use super::featured_state::FeaturedState;
use super::message_html::message_html;

/// Everything an overlay page draws, sent whole on each change; the page keeps lines it already
/// shows by `key`, so they do not restart their animations.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayView {
    pub style: OverlayStyle,
    pub featured: bool,
    pub font: String,
    pub size: f32,
    /// Panel background for the chat, edge and timer colour for the featured message.
    pub color: String,
    /// Seconds before a chat line fades; 0 keeps it.
    pub fade_s: u32,
    pub lines: Vec<OverlayLine>,
    pub timer: Option<OverlayTimer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OverlayLine {
    pub key: String,
    pub html: String,
}

/// How much of the featured message's time is left, to draw its countdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayTimer {
    pub remaining_ms: u64,
    pub total_ms: u64,
}

impl OverlayView {
    pub fn chat(settings: &ChatOverlaySettings, messages: &[ChatMessage]) -> Self {
        Self {
            style: settings.style,
            featured: false,
            color: css_color(settings.background),
            fade_s: settings.fade_s,
            lines: chat_lines(messages, settings)
                .into_iter()
                .map(line)
                .collect(),
            timer: None,
            ..Self::font(&settings.font)
        }
    }

    pub fn featured(
        settings: &FeaturedSettings,
        state: &FeaturedState,
        total_ms: Option<u64>,
    ) -> Self {
        Self {
            style: settings.style,
            featured: true,
            color: css_color(settings.accent),
            fade_s: 0,
            lines: state.current.iter().map(line).collect(),
            timer: state
                .remaining_ms
                .zip(total_ms)
                .map(|(remaining_ms, total_ms)| OverlayTimer {
                    remaining_ms,
                    total_ms,
                }),
            ..Self::font(&settings.font)
        }
    }

    fn font(font: &TextFont) -> Self {
        Self {
            style: OverlayStyle::default(),
            featured: false,
            font: font.face.clone(),
            size: font.size,
            color: String::new(),
            fade_s: 0,
            lines: Vec::new(),
            timer: None,
        }
    }
}

fn line(message: &ChatMessage) -> OverlayLine {
    OverlayLine {
        key: format!("{}:{}", message.platform.slug(), message.id),
        html: message_html(message),
    }
}

/// `0xRRGGBBAA` as a CSS colour.
fn css_color(rgba: u32) -> String {
    let [r, g, b, a] = rgba.to_be_bytes();
    format!("rgba({r},{g},{b},{:.3})", f32::from(a) / 255.0)
}
