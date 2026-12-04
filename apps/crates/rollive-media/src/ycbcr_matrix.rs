/// BT.709 luma weights of red and blue.
const KR: f32 = 0.2126;
const KB: f32 = 0.0722;
const LUMA_OFFSET: f32 = 16.0 / 255.0;
const LUMA_SCALE: f32 = 255.0 / 219.0;
const CHROMA_SCALE: f32 = 255.0 / 224.0;
const CHROMA_MID: f32 = 128.0 / 255.0;

/// Rows turning 8-bit BT.709 video-range `(Y, Cb, Cr, 1)` (as 0…1 fractions) into non-linear
/// `R'G'B'`, the matrix of [`crate::PixelFormat::Nv12`].
pub const NV12_TO_RGB: [[f32; 4]; 3] = {
    let kg = 1.0 - KR - KB;
    let cr_r = 2.0 * (1.0 - KR) * CHROMA_SCALE;
    let cb_b = 2.0 * (1.0 - KB) * CHROMA_SCALE;
    let cb_g = -2.0 * KB * (1.0 - KB) / kg * CHROMA_SCALE;
    let cr_g = -2.0 * KR * (1.0 - KR) / kg * CHROMA_SCALE;
    let y = -LUMA_SCALE * LUMA_OFFSET;
    [
        [LUMA_SCALE, 0.0, cr_r, y - cr_r * CHROMA_MID],
        [LUMA_SCALE, cb_g, cr_g, y - (cb_g + cr_g) * CHROMA_MID],
        [LUMA_SCALE, cb_b, 0.0, y - cb_b * CHROMA_MID],
    ]
};
