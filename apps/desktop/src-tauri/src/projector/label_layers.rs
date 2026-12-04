use rollive_render::{Present, Rect};

/// Translucent black behind the label text.
const BACKDROP: u32 = 0x0000_0033;
/// Text height as a fraction of the cell's height.
const TEXT_HEIGHT: f32 = 0.08;
/// Padding around the text and gap to the cell's bottom, as fractions of the cell's height.
const PADDING: f32 = 0.01;
const BOTTOM_GAP: f32 = 0.03;

/// The backdrop and the text of a label whose picture is `texture` pixels, centred at the
/// bottom of `cell`.
#[allow(clippy::cast_precision_loss, reason = "label pictures are small")]
pub fn label_layers(cell: Rect, overlay: u64, texture: (u32, u32)) -> [Present; 2] {
    let height = cell.height * TEXT_HEIGHT;
    let width = (height * texture.0 as f32 / texture.1.max(1) as f32).min(cell.width);
    let pad = cell.height * PADDING;
    let text = Rect {
        x: cell.x + (cell.width - width) / 2.0,
        y: cell.y + cell.height * (1.0 - BOTTOM_GAP) - height - pad,
        width,
        height,
    };
    let backdrop = Rect {
        x: text.x - pad,
        y: text.y - pad,
        width: text.width + 2.0 * pad,
        height: text.height + 2.0 * pad,
    };
    [
        Present::Fill(BACKDROP, backdrop),
        Present::Overlay(overlay, text),
    ]
}
