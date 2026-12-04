use ffmpeg_next::color::{Primaries, Range, Space, TransferCharacteristic};
use ffmpeg_next::format::Pixel;
use rollive_setup::{ColorFormat, ColorRange, ColorSettings, ColorSpace};

/// The pixel format and the colour description the encoded stream declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ColorTags {
    pub pixel: Pixel,
    pub space: Space,
    pub range: Range,
    pub primaries: Primaries,
    pub transfer: TransferCharacteristic,
}

impl ColorTags {
    pub fn of(color: &ColorSettings) -> Self {
        let pixel = match color.format {
            ColorFormat::Nv12 => Pixel::NV12,
            ColorFormat::I420 => Pixel::YUV420P,
            ColorFormat::I444 => Pixel::YUV444P,
            ColorFormat::P010 => Pixel::P010LE,
            ColorFormat::I010 => Pixel::YUV420P10LE,
            ColorFormat::P216 => Pixel::P216LE,
            ColorFormat::P416 => Pixel::P416LE,
            ColorFormat::Rgb => Pixel::BGRA,
        };
        let (space, primaries, transfer) = match color.space {
            ColorSpace::Bt601 => (
                Space::SMPTE170M,
                Primaries::SMPTE170M,
                TransferCharacteristic::SMPTE170M,
            ),
            ColorSpace::Bt709 => (
                Space::BT709,
                Primaries::BT709,
                TransferCharacteristic::BT709,
            ),
            ColorSpace::Srgb => (
                Space::BT709,
                Primaries::BT709,
                TransferCharacteristic::IEC61966_2_1,
            ),
            ColorSpace::Bt2100Pq => (
                Space::BT2020NCL,
                Primaries::BT2020,
                TransferCharacteristic::SMPTE2084,
            ),
            ColorSpace::Bt2100Hlg => (
                Space::BT2020NCL,
                Primaries::BT2020,
                TransferCharacteristic::ARIB_STD_B67,
            ),
        };
        let range = match color.range {
            ColorRange::Partial => Range::MPEG,
            ColorRange::Full => Range::JPEG,
        };
        Self {
            pixel,
            space,
            range,
            primaries,
            transfer,
        }
    }
}
