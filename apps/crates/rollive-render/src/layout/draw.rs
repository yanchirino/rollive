use rollive_scene::{
    Affine, BlendMethod, BlendMode, Bounds, ScaleFilter, SceneItem, SourceId, Transform,
};

use super::rect::Rect;

/// One item to draw: its source laid out by `transform` once the source's pixel size is known,
/// then mapped by `parent` (a group's matrix) at `alpha`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Draw {
    pub source: SourceId,
    pub transform: Transform,
    pub parent: Affine,
    pub alpha: f32,
    pub scale_filter: ScaleFilter,
    pub blend_mode: BlendMode,
    pub blend_method: BlendMethod,
}

impl Draw {
    /// `source` laid out by `transform` with default compositing.
    pub fn new(source: SourceId, transform: Transform) -> Self {
        Self {
            source,
            transform,
            parent: Affine::IDENTITY,
            alpha: 1.0,
            scale_filter: ScaleFilter::default(),
            blend_mode: BlendMode::default(),
            blend_method: BlendMethod::default(),
        }
    }

    /// `item` inside a parent mapped by `parent`, at `alpha`.
    pub fn item(item: &SceneItem, parent: Affine, alpha: f32) -> Self {
        Self {
            parent,
            alpha,
            scale_filter: item.scale_filter,
            blend_mode: item.blend_mode,
            blend_method: item.blend_method,
            ..Self::new(item.source, item.transform)
        }
    }

    /// `source` stretched over `rect`, regardless of its proportions.
    pub fn stretched(source: SourceId, rect: Rect) -> Self {
        Self::new(
            source,
            Transform {
                x: rect.x,
                y: rect.y,
                bounds: Bounds::Stretch,
                ..Transform::fill(rect.width, rect.height)
            },
        )
    }
}
