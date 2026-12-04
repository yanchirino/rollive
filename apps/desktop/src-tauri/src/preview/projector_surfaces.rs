use std::collections::HashMap;

use rollive_render::Compositor;

use super::layout::PreviewLayout;
use super::surface::{configure_surface, present_surface};
use crate::projector::ProjectorHub;

/// The projector windows' surfaces, configured for their current size.
#[derive(Default)]
pub struct ProjectorSurfaces {
    surfaces: HashMap<String, (wgpu::Surface<'static>, Option<wgpu::SurfaceConfiguration>)>,
}

impl ProjectorSurfaces {
    /// Follows the opened, closed and resized projector windows; whether any changed comes back.
    pub fn sync(&mut self, hub: &ProjectorHub, compositor: &Compositor) -> bool {
        let mut changed = false;
        for label in hub.take_closed() {
            changed |= self.surfaces.remove(&label).is_some();
        }
        for (label, surface) in hub.take_surfaces() {
            self.surfaces.insert(label, (surface, None));
            changed = true;
        }
        for view in hub.views() {
            let Some((surface, config)) = self.surfaces.get_mut(&view.label) else {
                continue;
            };
            let (width, height) = (view.size.0.max(1), view.size.1.max(1));
            if config
                .as_ref()
                .is_some_and(|c| (c.width, c.height) == (width, height))
            {
                continue;
            }
            if let Some(fresh) = configure_surface(surface, compositor.gpu(), (width, height)) {
                *config = Some(fresh);
                changed = true;
            }
        }
        changed
    }

    pub fn present(&mut self, compositor: &mut Compositor, layouts: &[(String, PreviewLayout)]) {
        for (label, layout) in layouts {
            if let Some((surface, Some(config))) = self.surfaces.get(label) {
                present_surface(compositor, surface, config, &layout.layers);
            }
        }
    }
}
