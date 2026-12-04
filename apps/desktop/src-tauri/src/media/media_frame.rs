use rollive_media::Frame;
use rollive_render::Compositor;
use rollive_scene::SourceId;

/// A change to what a source shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaFrame {
    Show(Frame),
    /// A picture already on the GPU, in premultiplied 8-bit colour.
    ShowTexture(wgpu::Texture),
    /// Shows nothing until the next picture.
    Clear,
}

impl MediaFrame {
    /// Puts the change on `source`'s texture.
    pub fn apply(self, compositor: &mut Compositor, source: SourceId) {
        match self {
            Self::Show(frame) => {
                compositor.set_pixels(source, (frame.width, frame.height), &frame.rgba);
            }
            Self::ShowTexture(texture) => compositor.set_premultiplied(source, &texture),
            Self::Clear => compositor.clear_source(source),
        }
    }
}
