use rollive_render::{Canvas, Present, Rect};

use super::focus::Focus;
use super::layer::{Layer, LayerKind};

/// Native layers to paint, scaled to physical pixels.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreviewLayout {
    pub layers: Vec<Present>,
    /// What the properties dialog previews, if it is open.
    pub focus: Option<Focus>,
}

impl PreviewLayout {
    pub fn from_layers(layers: &[Layer], scale: f32) -> Self {
        let presents = layers
            .iter()
            .map(|layer| {
                let scaled = |x: f32, y: f32, width: f32, height: f32| Rect {
                    x: x * scale,
                    y: y * scale,
                    width: width * scale,
                    height: height * scale,
                };
                let rect = scaled(layer.x, layer.y, layer.width, layer.height);
                let clip = layer.clip.map(|c| scaled(c.x, c.y, c.width, c.height));
                let canvas = |canvas| Present::Canvas(canvas, rect, clip);
                match layer.kind {
                    LayerKind::Fill { rgba } => Present::Fill(rgba, rect),
                    LayerKind::Program => canvas(Canvas::Program),
                    LayerKind::Preview => canvas(Canvas::Preview),
                    LayerKind::Vertical => canvas(Canvas::Vertical),
                    LayerKind::VerticalPreview => canvas(Canvas::VerticalPreview),
                    LayerKind::Focus { .. } | LayerKind::Scene { .. } => canvas(Canvas::Focus),
                    LayerKind::SceneCanvas { scene } => canvas(Canvas::Scene(scene)),
                    LayerKind::SourceCanvas { source } => canvas(Canvas::Source(source)),
                }
            })
            .collect();
        let focus = layers.iter().find_map(|layer| match layer.kind {
            LayerKind::Focus { source } => Some(Focus::Source(source)),
            LayerKind::Scene { scene } => Some(Focus::Scene(scene)),
            _ => None,
        });
        Self {
            layers: presents,
            focus,
        }
    }

    pub fn shows(&self, canvas: Canvas) -> bool {
        self.layers
            .iter()
            .any(|l| matches!(l, Present::Canvas(c, ..) if *c == canvas))
    }

    /// The same layers without those painting `canvas`.
    #[must_use]
    pub fn without(&self, canvas: Canvas) -> Self {
        let mut kept = self.clone();
        kept.layers
            .retain(|l| !matches!(l, Present::Canvas(c, ..) if *c == canvas));
        kept
    }

    /// The scene and source canvases shown, each at the largest size it is painted, in pixels.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "layer sizes are positive and far below u32::MAX"
    )]
    pub fn sized_canvases(&self) -> Vec<(Canvas, (u32, u32))> {
        let mut sized: Vec<(Canvas, (u32, u32))> = Vec::new();
        for layer in &self.layers {
            let Present::Canvas(canvas, rect, _) = layer else {
                continue;
            };
            if !canvas.follows_view() {
                continue;
            }
            let size = (rect.width.ceil() as u32, rect.height.ceil() as u32);
            match sized.iter_mut().find(|(c, _)| c == canvas) {
                Some((_, kept)) => *kept = (kept.0.max(size.0), kept.1.max(size.1)),
                None => sized.push((*canvas, size)),
            }
        }
        sized
    }

    /// Everything `others` paint as well, for one plan of every window; the focus stays ours.
    #[must_use]
    pub fn with(&self, others: &[Self]) -> Self {
        let mut merged = self.clone();
        for other in others {
            merged.layers.extend(other.layers.iter().copied());
        }
        merged
    }
}
