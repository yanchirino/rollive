use rollive_setup::{ColorRange, ColorSpace};

/// Rows turning non-linear `R'G'B'` (0…1) into Y, Cb and Cr as fractions of the largest code
/// value of a `bits`-deep sample; the fourth column is the offset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorMatrix {
    pub rows: [[f64; 4]; 3],
}

impl ColorMatrix {
    pub fn new(space: ColorSpace, range: ColorRange, bits: u32) -> Self {
        let (kr, kb) = space.luma_weights();
        let kg = 1.0 - kr - kb;
        let step = f64::from(1_u32 << (bits - 8));
        let max = f64::from((1_u32 << bits) - 1);
        let chroma_offset = f64::from(1_u32 << (bits - 1)) / max;
        let (y_scale, y_offset, c_scale) = match range {
            ColorRange::Full => (1.0, 0.0, 1.0),
            ColorRange::Partial => (219.0 * step / max, 16.0 * step / max, 224.0 * step / max),
        };
        let cb = 2.0 * (1.0 - kb);
        let cr = 2.0 * (1.0 - kr);
        Self {
            rows: [
                [kr * y_scale, kg * y_scale, kb * y_scale, y_offset],
                [
                    -kr / cb * c_scale,
                    -kg / cb * c_scale,
                    0.5 * c_scale,
                    chroma_offset,
                ],
                [
                    0.5 * c_scale,
                    -kg / cr * c_scale,
                    -kb / cr * c_scale,
                    chroma_offset,
                ],
            ],
        }
    }

    /// Applies row `row` to `rgb`.
    pub fn apply(&self, row: usize, rgb: [f64; 3]) -> f64 {
        let r = self.rows[row];
        r[0] * rgb[0] + r[1] * rgb[1] + r[2] * rgb[2] + r[3]
    }

    #[allow(clippy::cast_possible_truncation, reason = "shader uniforms are f32")]
    pub fn uniform_rows(&self) -> [[f32; 4]; 3] {
        self.rows.map(|row| row.map(|v| v as f32))
    }
}
