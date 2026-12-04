use rollive_media::units::{BYTES_PER_PIXEL, OPAQUE};
use rollive_media::{Frame, VideoPlanes, srgb_to_linear};
use rollive_setup::{ColorFormat, ColorSettings};

use super::super::filter_params::CHANNEL_MAX;
use super::color_matrix::ColorMatrix;
use super::p010_shift::P010_SHIFT;
use super::transfer::Transfer;

/// Converts sRGB-encoded RGBA pixels into `color`'s planes on the CPU, the way the GPU output
/// mix converts the canvas: chroma blocks average the values before the transfer curve.
pub fn rgba_to_planes(frame: &Frame, color: &ColorSettings) -> VideoPlanes {
    let (width, height) = (frame.width, frame.height);
    let hdr = color.space.is_hdr();
    let transfer = Transfer::for_output(color.space, hdr);
    let pixel = |x: u32, y: u32| -> [f64; 3] {
        let at = (y.min(height - 1) * width + x.min(width - 1)) as usize * BYTES_PER_PIXEL;
        let encoded = [0, 1, 2].map(|c| f32::from(frame.rgba[at + c]) / CHANNEL_MAX);
        if hdr {
            encoded.map(srgb_to_linear)
        } else {
            encoded
        }
        .map(f64::from)
    };
    let (white, peak) = (
        f64::from(color.sdr_white_nits),
        f64::from(color.hdr_peak_nits),
    );
    let signal = |x: u32, y: u32, (sx, sy): (u32, u32)| {
        let mut sum = [0.0; 3];
        for dy in 0..sy {
            for dx in 0..sx {
                let p = pixel(x * sx + dx, y * sy + dy);
                (0..3).for_each(|c| sum[c] += p[c]);
            }
        }
        let count = f64::from(sx * sy);
        transfer.apply(sum.map(|v| v / count), white, peak)
    };
    let bits = color.format.bit_depth();
    let matrix = ColorMatrix::new(color.space, color.range, bits);
    let max = f64::from((1_u32 << bits) - 1);
    let shift = if color.format == ColorFormat::P010 {
        P010_SHIFT
    } else {
        0
    };
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to the sample range first"
    )]
    let quantize = |v: f64| ((v.clamp(0.0, 1.0) * max + 0.5).floor() as u32) << shift;
    let shapes = color.format.planes(width, height);
    let planes = shapes
        .iter()
        .enumerate()
        .map(|(index, shape)| {
            let sub = (width / shape.width.max(1), height / shape.height.max(1));
            let sub = (sub.0.max(1), sub.1.max(1));
            let mut out = Vec::with_capacity(shape.len());
            for y in 0..shape.height {
                for x in 0..shape.width {
                    let rgb = signal(x, y, sub);
                    let samples: Vec<u32> = match (color.format, index, shape.channels) {
                        (ColorFormat::Rgb, _, _) => {
                            vec![
                                quantize(rgb[2]),
                                quantize(rgb[1]),
                                quantize(rgb[0]),
                                u32::from(OPAQUE),
                            ]
                        }
                        (_, 0, _) => vec![quantize(matrix.apply(0, rgb))],
                        (_, _, 2) => vec![
                            quantize(matrix.apply(1, rgb)),
                            quantize(matrix.apply(2, rgb)),
                        ],
                        (_, row, _) => vec![quantize(matrix.apply(row, rgb))],
                    };
                    for sample in samples {
                        if shape.bytes_per_channel == 2 {
                            out.extend_from_slice(
                                &u16::try_from(sample).unwrap_or(u16::MAX).to_le_bytes(),
                            );
                        } else {
                            out.push(u8::try_from(sample).unwrap_or(u8::MAX));
                        }
                    }
                }
            }
            out
        })
        .collect();
    VideoPlanes {
        width,
        height,
        planes,
    }
}
