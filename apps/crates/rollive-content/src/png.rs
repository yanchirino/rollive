use std::io::Cursor;

use image::{ImageFormat, RgbaImage};
use rollive_media::Frame;

use crate::error::ContentError;

pub fn encode_png(frame: &Frame) -> Result<Vec<u8>, ContentError> {
    let image = RgbaImage::from_raw(frame.width, frame.height, frame.rgba.clone())
        .ok_or(ContentError::BadFrame)?;
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png)?;
    Ok(bytes.into_inner())
}
