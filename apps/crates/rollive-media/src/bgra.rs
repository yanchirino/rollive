use crate::frame::Frame;

use crate::units::BYTES_PER_PIXEL;

/// Converts padded BGRA rows (as delivered by OS capture APIs) into a tight RGBA frame.
pub fn bgra_to_rgba(src: &[u8], width: u32, height: u32, stride: usize) -> Frame {
    let row = width as usize * BYTES_PER_PIXEL;
    let mut rgba = Vec::with_capacity(row * height as usize);
    for line in src.chunks(stride).take(height as usize) {
        let (pixels, _) = line[..row.min(line.len())].as_chunks::<BYTES_PER_PIXEL>();
        for [b, g, r, a] in pixels {
            rgba.extend_from_slice(&[*r, *g, *b, *a]);
        }
    }
    Frame {
        width,
        height,
        rgba,
    }
}
