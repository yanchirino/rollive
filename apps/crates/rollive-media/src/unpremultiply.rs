use crate::units::OPAQUE;

/// Turns premultiplied RGBA8 pixels into straight alpha.
pub fn unpremultiply(rgba: &mut [u8]) {
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let alpha = pixel[3];
        if alpha == 0 || alpha == OPAQUE {
            continue;
        }
        for channel in &mut pixel[..3] {
            let straight =
                (u16::from(*channel) * u16::from(OPAQUE) + u16::from(alpha) / 2) / u16::from(alpha);
            *channel = u8::try_from(straight.min(u16::from(OPAQUE))).unwrap_or(OPAQUE);
        }
    }
}
