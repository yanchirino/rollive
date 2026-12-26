use rollive_scene::{SceneId, SourceId};
use serde::Deserialize;

use super::layer_clip::LayerClip;

/// What the webview leaves transparent at a rectangle for the native layer to paint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum LayerKind {
    /// Solid packed `0xRRGGBBAA` colour, read by the webview from its design tokens.
    Fill {
        rgba: u32,
    },
    Program,
    Preview,
    Vertical,
    VerticalPreview,
    Focus {
        source: SourceId,
    },
    /// A whole scene, as the transform dialog shows the item it edits.
    Scene {
        scene: SceneId,
    },
    /// A scene's own live picture, as a multiview cell shows it.
    SceneCanvas {
        scene: SceneId,
    },
    /// One source's own live picture, as a projector shows it.
    SourceCanvas {
        source: SourceId,
    },
}

/// A rectangle in CSS pixels reported by the webview, painted in list order.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, rename = "PreviewLayer"))]
pub struct Layer {
    pub kind: LayerKind,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub clip: Option<LayerClip>,
}
