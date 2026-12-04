use std::path::Path;

use rollive_media::Lut;

use crate::cube::load_cube;
use crate::error::ContentError;
use crate::png_lut::load_png_lut;

const CUBE_EXTENSION: &str = "cube";

/// Reads a colour table from a `.cube` file or, for any other extension, a `.png` image.
pub fn load_lut(path: &Path) -> Result<Lut, ContentError> {
    let cube = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(CUBE_EXTENSION));
    if cube {
        load_cube(path)
    } else {
        load_png_lut(path)
    }
}
