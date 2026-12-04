use rollive_ext::ExtJob;
use rollive_media::{Frame, VideoFrame};
use rollive_render::Compositor;
use rollive_scene::SourceId;

/// Where CPU pictures enter the compositor; a source with extension filters goes to the
/// extension thread instead and comes back filtered on a later frame.
pub struct PixelsIn<'a> {
    pub compositor: &'a mut Compositor,
    pub job: &'a mut ExtJob,
}

impl PixelsIn<'_> {
    pub fn upload(&mut self, id: SourceId, frame: Frame) {
        if self.job.chains.contains_key(&id) {
            self.job.uploads.push((id, frame));
        } else {
            self.compositor
                .set_pixels(id, (frame.width, frame.height), &frame.rgba);
        }
    }

    /// Live frames reach extension filters as RGBA; otherwise the GPU takes them as captured.
    pub fn upload_frame(&mut self, id: SourceId, frame: &VideoFrame) {
        if self.job.chains.contains_key(&id) {
            if let Some(rgba) = frame.to_rgba() {
                self.job.uploads.push((id, rgba));
            }
        } else {
            self.compositor.set_frame(id, frame);
        }
    }

    pub fn color(&mut self, id: SourceId, rgba: u32, size: (u32, u32)) {
        self.compositor.set_color(id, rgba, size);
    }
}
