use crate::pixel_format::chroma_size;
use crate::unit_to_byte::unit_to_byte;
use crate::units::OPAQUE;
use crate::ycbcr_matrix::NV12_TO_RGB;

/// Opaque RGBA8 of a tight NV12 frame of `width` × `height`; each chroma sample covers its 2×2
/// block of luma.
pub fn nv12_to_rgba(nv12: &[u8], width: u32, height: u32) -> Vec<u8> {
    let chroma_width = chroma_size(width, height).0 as usize;
    let (width, height) = (width as usize, height as usize);
    let (luma, chroma) = nv12.split_at(width * height);
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let c = 2 * ((y / 2) * chroma_width + x / 2);
            let ycbcr = [luma[y * width + x], chroma[c], chroma[c + 1]]
                .map(|v| f32::from(v) / f32::from(OPAQUE));
            for row in NV12_TO_RGB {
                let value = row[0] * ycbcr[0] + row[1] * ycbcr[1] + row[2] * ycbcr[2] + row[3];
                rgba.push(unit_to_byte(value));
            }
            rgba.push(OPAQUE);
        }
    }
    rgba
}
