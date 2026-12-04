use rollive_scene::item_matrix;

use super::draw::Draw;
use super::kernel::Kernel;

/// Vertex of a textured quad in normalized device coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Default, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub alpha: f32,
    /// 1 when the texture already holds premultiplied colour, as rendered scenes do.
    pub premultiplied: f32,
    /// Texture size in `xy` and its reciprocal in `zw`, for the resampling kernels.
    pub texels: [f32; 4],
    /// `Kernel` code.
    pub kernel: f32,
}

/// What a quad samples: the layout size of its source and the texture behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadSource {
    /// Pixel size the layout uses; a colour's 1×1 texture stands for its configured size.
    pub size: (u32, u32),
    pub texture: (u32, u32),
    pub premultiplied: bool,
}

/// Two triangles drawing `draw` into a `target` of that many pixels.
#[allow(
    clippy::cast_precision_loss,
    reason = "texture sizes are far below 2^24"
)]
pub fn quad(draw: &Draw, source: QuadSource, target: (f32, f32)) -> [Vertex; 6] {
    let layout = item_matrix(&draw.transform, source.size);
    let matrix = layout.draw.then(draw.parent);
    let (w, h) = (
        source.texture.0.max(1) as f32,
        source.texture.1.max(1) as f32,
    );
    let kernel = Kernel::for_item(draw.scale_filter, layout.output_scale);
    let [u0, v0, u1, v1] = layout.uv;
    let (cw, ch) = layout.content;
    let corner = |x: f32, y: f32, u: f32, v: f32| {
        let (px, py) = matrix.apply((x, y));
        Vertex {
            position: [px / target.0 * 2.0 - 1.0, 1.0 - py / target.1 * 2.0],
            uv: [u, v],
            alpha: draw.alpha,
            premultiplied: if source.premultiplied { 1.0 } else { 0.0 },
            texels: [w, h, 1.0 / w, 1.0 / h],
            kernel: kernel.code(),
        }
    };
    let tl = corner(0.0, 0.0, u0, v0);
    let tr = corner(cw, 0.0, u1, v0);
    let bl = corner(0.0, ch, u0, v1);
    let br = corner(cw, ch, u1, v1);
    [tl, bl, tr, tr, bl, br]
}
