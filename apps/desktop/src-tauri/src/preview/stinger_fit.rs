#![allow(
    clippy::cast_precision_loss,
    reason = "canvas sizes are far below 2^24"
)]

use rollive_render::{Rect, TransitionEffect};
use rollive_scene::MatteLayout;

/// How a stinger made for the main canvas covers a canvas of another shape: cropped around its
/// centre instead of squeezed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StingerFit {
    size: (f32, f32),
    /// The parts of the stinger's width and height that stay on the canvas.
    kept: (f32, f32),
}

impl StingerFit {
    pub fn new(size: (u32, u32), main: (u32, u32)) -> Self {
        let [size, main] =
            [size, main].map(|(width, height)| (width.max(1) as f32, height.max(1) as f32));
        let ratio = (size.0 / size.1) / (main.0 / main.1);
        Self {
            size,
            kept: (ratio.min(1.0), ratio.recip().min(1.0)),
        }
    }

    /// `effect` reading only the kept part of a track matte.
    pub fn crop(&self, effect: TransitionEffect) -> TransitionEffect {
        match effect {
            TransitionEffect::Matte {
                matte,
                region: [x, y, width, height],
                invert,
            } => TransitionEffect::Matte {
                matte,
                region: [
                    x + width * (1.0 - self.kept.0) / 2.0,
                    y + height * (1.0 - self.kept.1) / 2.0,
                    width * self.kept.0,
                    height * self.kept.1,
                ],
                invert,
            },
            other => other,
        }
    }

    /// Where the clip is drawn. Side-by-side and stacked mattes are drawn twice as large so only
    /// the picture half lands on the canvas.
    pub fn clip_rect(&self, layout: Option<MatteLayout>) -> Rect {
        let (wide, tall) = layout.map_or((1, 1), MatteLayout::factors);
        let (width, height) = (self.size.0 / self.kept.0, self.size.1 / self.kept.1);
        Rect {
            x: (self.size.0 - width) / 2.0,
            y: (self.size.1 - height) / 2.0,
            width: width * wide as f32,
            height: height * tall as f32,
        }
    }
}
