use ffmpeg_next::format::Pixel;
use ffmpeg_next::frame;
use ffmpeg_next::software::scaling;
use ffmpeg_next::util::color;
use rollive_media::Frame;
use rollive_media::units::BYTES_PER_PIXEL;
use rollive_scene::MediaColorRange;

use crate::color_details::set_color_details;

/// Source format, size and range, then the output size, that a built scaler serves.
type ScalerKey = (Pixel, u32, u32, bool, (u32, u32));

/// Turns decoded pictures into RGBA frames, rebuilding its scaler when their format changes.
#[allow(missing_debug_implementations, reason = "libav scaler is not Debug")]
#[derive(Default)]
pub struct VideoConverter {
    range: MediaColorRange,
    scaler: Option<(ScalerKey, scaling::Context)>,
}

impl VideoConverter {
    pub fn new(range: MediaColorRange) -> Self {
        Self {
            range,
            scaler: None,
        }
    }

    pub fn convert(&mut self, decoded: &frame::Video) -> Option<Frame> {
        self.convert_to(decoded, (decoded.width(), decoded.height()))
    }

    /// Like [`Self::convert`], scaled to `size`.
    pub fn convert_to(&mut self, decoded: &frame::Video, size: (u32, u32)) -> Option<Frame> {
        let (format, width, height) = (decoded.format(), decoded.width(), decoded.height());
        let full = match self.range {
            MediaColorRange::Auto => decoded.color_range() == color::Range::JPEG,
            MediaColorRange::Partial => false,
            MediaColorRange::Full => true,
        };
        let key = (format, width, height, full, size);
        let stale = self.scaler.as_ref().is_none_or(|(k, _)| *k != key);
        if stale {
            let mut scaler = scaling::Context::get(
                format,
                width,
                height,
                Pixel::RGBA,
                size.0,
                size.1,
                scaling::Flags::BILINEAR,
            )
            .ok()?;
            set_color_details(&mut scaler, decoded.color_space(), full);
            self.scaler = Some((key, scaler));
        }
        let (_, scaler) = self.scaler.as_mut()?;
        let (width, height) = size;
        let mut rgba = frame::Video::empty();
        scaler.run(decoded, &mut rgba).ok()?;
        let row = width as usize * BYTES_PER_PIXEL;
        let pixels = rgba
            .data(0)
            .chunks(rgba.stride(0))
            .take(height as usize)
            .flat_map(|line| &line[..row])
            .copied()
            .collect();
        Some(Frame {
            width,
            height,
            rgba: pixels,
        })
    }
}
