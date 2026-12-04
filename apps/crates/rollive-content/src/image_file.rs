use std::path::Path;

use crate::error::ContentError;
use rollive_media::Frame;

pub fn load_image(path: &Path) -> Result<Frame, ContentError> {
    let image = image::open(path)?.into_rgba8();
    Ok(Frame {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    })
}
