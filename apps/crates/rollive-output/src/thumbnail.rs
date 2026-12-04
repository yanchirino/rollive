use std::path::Path;

use ffmpeg_next::format::Pixel;
use ffmpeg_next::software::scaling;
use ffmpeg_next::{format, frame, media};

use crate::error::OutputError;
use crate::libav::init_libav;

/// First decodable video frame of `path`, scaled to `width` (height keeps the aspect ratio).
pub fn thumbnail(path: &Path, width: u32) -> Result<(u32, u32, Vec<u8>), OutputError> {
    init_libav()?;
    let mut input = format::input(path)?;
    let stream = input
        .streams()
        .best(media::Type::Video)
        .ok_or(OutputError::NoVideo)?;
    let index = stream.index();
    let mut decoder = ffmpeg_next::codec::context::Context::from_parameters(stream.parameters())?
        .decoder()
        .video()?;
    let height =
        (u64::from(decoder.height()) * u64::from(width) / u64::from(decoder.width().max(1))).max(1);
    let height = u32::try_from(height).unwrap_or(1);
    let mut scaler = scaling::Context::get(
        decoder.format(),
        decoder.width(),
        decoder.height(),
        Pixel::RGBA,
        width,
        height,
        scaling::Flags::BILINEAR,
    )?;
    let mut picture = frame::Video::empty();
    for (stream, packet) in input.packets() {
        if stream.index() != index {
            continue;
        }
        decoder.send_packet(&packet)?;
        if decoder.receive_frame(&mut picture).is_ok() {
            let mut rgba = frame::Video::empty();
            scaler.run(&picture, &mut rgba)?;
            let row = width as usize * 4;
            let stride = rgba.stride(0);
            let pixels = rgba
                .data(0)
                .chunks(stride)
                .take(height as usize)
                .flat_map(|l| l[..row].to_vec())
                .collect();
            return Ok((width, height, pixels));
        }
    }
    Err(OutputError::NoVideo)
}
