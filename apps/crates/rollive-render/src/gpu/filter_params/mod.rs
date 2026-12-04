mod chroma_key;
mod color_correction;
mod color_key;
mod crop_pad;
mod curves;
mod deinterlace;
mod filter_pass;
mod hdr_tonemap;
mod image_mask;
mod key_adjust;
mod key_color;
mod luma_key;
mod lut;
mod packed_color;
mod pass_inputs;
mod scale;
mod scroll;
mod sdr_on_hdr;
mod sharpen;

use rollive_scene::FilterKind;

pub use deinterlace::pass as deinterlace_pass;
pub use filter_pass::FilterPass;
pub use lut::LutShape;
pub use packed_color::{CHANNEL_MAX, encoded_rgb};
pub use pass_inputs::PassInputs;
pub use scroll::advance as advance_scroll;

/// The shader pass `kind` runs on a picture, or `None` when it runs none (audio effects,
/// delays, filters without a GPU path yet, a LUT or mask whose file is not loaded, or an HDR
/// filter on an 8-bit canvas).
pub fn filter_pass(kind: &FilterKind, inputs: &PassInputs) -> Option<FilterPass> {
    let size = inputs.size;
    match kind {
        FilterKind::ColorCorrection { .. } => color_correction::pass(kind, size),
        FilterKind::ChromaKey { .. } => chroma_key::pass(kind, size),
        FilterKind::ColorKey { .. } => color_key::pass(kind, size),
        FilterKind::LumaKey { .. } => luma_key::pass(kind, size),
        FilterKind::Lut { .. } => lut::pass(kind, size, inputs.lut),
        FilterKind::CropPad { .. } => crop_pad::pass(kind, size),
        FilterKind::Scale { .. } => scale::pass(kind, size, inputs.canvas),
        FilterKind::Sharpen { .. } => sharpen::pass(kind, size),
        FilterKind::ImageMask { .. } => image_mask::pass(kind, size, inputs.mask),
        FilterKind::Scroll { .. } => scroll::pass(kind, size, inputs.scroll),
        FilterKind::HdrTonemap { .. } => hdr_tonemap::pass(kind, size, inputs.hdr_white_nits?),
        FilterKind::SdrOnHdr { .. } => sdr_on_hdr::pass(kind, size, inputs.hdr_white_nits?),
        _ => None,
    }
}
