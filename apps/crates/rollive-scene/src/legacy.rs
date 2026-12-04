use crate::alignment::Alignment;
use crate::collection::SceneCollection;
use crate::source_size::SourceSize;

impl SceneCollection {
    /// Converts the items still waiting for their source's size to the current layout, keeping
    /// how they looked; returns whether any changed.
    #[allow(
        clippy::cast_precision_loss,
        reason = "source sizes are far below 2^24"
    )]
    pub fn resolve_legacy(&mut self, sizes: &[SourceSize]) -> bool {
        let mut changed = false;
        for item in self.scenes.iter_mut().flat_map(|s| s.items.iter_mut()) {
            let Some(pending) = item.transform.pending else {
                continue;
            };
            let Some(size) = sizes.iter().find(|s| s.source == item.source) else {
                continue;
            };
            let (w, h) = (size.width as f32, size.height as f32);
            let t = &mut item.transform;
            if pending.crop_in_box {
                let boxed = t.width > 0.0 && t.height > 0.0;
                let (kx, ky) = if boxed {
                    (w / t.width, h / t.height)
                } else {
                    (0.0, 0.0)
                };
                t.crop.left *= kx;
                t.crop.right *= kx;
                t.crop.top *= ky;
                t.crop.bottom *= ky;
            }
            if pending.rotated_around_center {
                let content = (
                    (w - t.crop.left - t.crop.right).max(0.0) * t.scale_x,
                    (h - t.crop.top - t.crop.bottom).max(0.0) * t.scale_y,
                );
                t.pos_align = Alignment::CENTER;
                t.x += content.0 / 2.0;
                t.y += content.1 / 2.0;
            }
            t.pending = None;
            changed = true;
        }
        changed
    }
}
