use std::path::Path;

use rollive_media::{Lut, LutDim, f16, srgb_to_linear};

use crate::error::ContentError;

const SIZE_1D: &str = "LUT_1D_SIZE";
const SIZE_3D: &str = "LUT_3D_SIZE";
const DOMAIN_MIN: &str = "DOMAIN_MIN";
const DOMAIN_MAX: &str = "DOMAIN_MAX";

/// Reads an Adobe/Resolve `.cube` file, 1D or 3D; a 1D size wins when both are declared.
pub fn load_cube(path: &Path) -> Result<Lut, ContentError> {
    let text = std::fs::read_to_string(path)?;
    let mut size_1d = 0;
    let mut size_3d = 0;
    let mut domain_min = [0.0; 3];
    let mut domain_max = [1.0; 3];
    let mut entries = Vec::new();
    for line in text.lines().map(str::trim) {
        let Some(rgb) = triple(line) else {
            if !entries.is_empty() {
                continue;
            }
            if let Some(value) = line.strip_prefix(SIZE_1D) {
                size_1d = value.trim().parse().map_err(|_| ContentError::BadLut)?;
            } else if let Some(value) = line.strip_prefix(SIZE_3D) {
                size_3d = value.trim().parse().map_err(|_| ContentError::BadLut)?;
            } else if let Some(rgb) = line.strip_prefix(DOMAIN_MIN).and_then(triple) {
                domain_min = rgb;
            } else if let Some(rgb) = line.strip_prefix(DOMAIN_MAX).and_then(triple) {
                domain_max = rgb;
            }
            continue;
        };
        entries.push(rgb);
    }
    if domain_min.iter().zip(domain_max).any(|(lo, hi)| *lo >= hi) {
        return Err(ContentError::BadLut);
    }
    let (dim, size) = if size_1d > 0 {
        (LutDim::D1, size_1d)
    } else {
        (LutDim::D3, size_3d)
    };
    let count = match dim {
        LutDim::D1 => usize::try_from(size).unwrap_or(0),
        LutDim::D3 => usize::try_from(size).unwrap_or(0).pow(3),
    };
    if size == 0 || entries.len() < count {
        return Err(ContentError::BadLut);
    }
    let texels = entries[..count]
        .iter()
        .flat_map(|rgb| {
            let [r, g, b] = rgb.map(|c| f16::from_f32(srgb_to_linear(c)));
            [r, g, b, f16::ONE]
        })
        .collect();
    Ok(Lut {
        dim,
        size,
        domain_min,
        domain_max,
        texels,
    })
}

/// A line that starts with three numbers, as table rows and domain bounds do.
fn triple(line: &str) -> Option<[f32; 3]> {
    let mut values = line.split_whitespace().map(str::parse::<f32>);
    match (values.next(), values.next(), values.next()) {
        (Some(Ok(r)), Some(Ok(g)), Some(Ok(b))) => Some([r, g, b]),
        _ => None,
    }
}
