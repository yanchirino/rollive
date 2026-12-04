use std::path::Path;

use rollive_media::{Lut, LutDim, f16, srgb_to_linear};

use crate::error::ContentError;

/// Edge of the colour cube a `.png` table holds, laid out as 64×64 tiles, one per blue step.
const SIZE: u32 = 64;
const CHANNEL_MAX: f32 = 255.0;

/// Reads a `.png` colour table: the image holds `SIZE` tiles of `SIZE`×`SIZE` pixels, left to
/// right then top to bottom.
pub fn load_png_lut(path: &Path) -> Result<Lut, ContentError> {
    let image = image::open(path)?.into_rgba8();
    let (width, height) = image.dimensions();
    if width % SIZE != 0 || height % SIZE != 0 || width * height != SIZE.pow(3) {
        return Err(ContentError::BadLut);
    }
    let tiles = width / SIZE;
    let mut texels = Vec::with_capacity(SIZE.pow(3) as usize * 4);
    for z in 0..SIZE {
        let (left, top) = ((z % tiles) * SIZE, (z / tiles) * SIZE);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let [r, g, b, _] = image.get_pixel(left + x, top + y).0;
                texels.extend(
                    [r, g, b].map(|c| f16::from_f32(srgb_to_linear(f32::from(c) / CHANNEL_MAX))),
                );
                texels.push(f16::ONE);
            }
        }
    }
    Ok(Lut {
        dim: LutDim::D3,
        size: SIZE,
        domain_min: [0.0; 3],
        domain_max: [1.0; 3],
        texels,
    })
}
