use rollive_scene::{SceneId, SourceId};

/// Offscreen canvases: the fixed ones are rendered every frame at the setup's base resolution,
/// scenes and sources only while something shows them, at the size they are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Canvas {
    Program,
    Preview,
    /// The scene leaving program during a transition.
    Outgoing,
    /// The scene entering program during a transition.
    Incoming,
    /// One source on its own, as the properties dialog previews it.
    Focus,
    /// A whole scene, as a multiview cell or a projector shows it.
    Scene(SceneId),
    /// One source on its own, as a projector shows it.
    Source(SourceId),
}

impl Canvas {
    /// Fixed canvases always exist; the others come and go with what shows them.
    pub fn fixed(self) -> bool {
        !matches!(self, Self::Scene(_) | Self::Source(_))
    }
}
