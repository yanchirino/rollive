use crate::collection::SceneCollection;
use crate::error::{Result, SceneError};
use crate::scene_id::SceneId;
use crate::scene_kind::SceneKind;

/// The scene each canvas has on air.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Programs {
    pub main: SceneId,
    pub vertical: Option<SceneId>,
}

impl SceneCollection {
    pub fn programs(&self) -> Programs {
        Programs {
            main: self.program,
            vertical: self.vertical.map(|v| v.program),
        }
    }

    /// What both canvases show once `id` is on air on its own; while linked the scene in the
    /// same row of the other canvas's list follows.
    pub fn programs_with(&self, id: SceneId) -> Result<Programs> {
        let mut programs = self.programs();
        let follower = self.linked_scene(id);
        match self.scene(id)?.kind {
            SceneKind::Scene => {
                programs.main = id;
                programs.vertical = follower.or(programs.vertical);
            }
            SceneKind::Vertical if self.vertical.is_some() => {
                programs.vertical = Some(id);
                programs.main = follower.unwrap_or(programs.main);
            }
            SceneKind::Vertical => return Err(SceneError::NoVertical),
            SceneKind::Group => return Err(SceneError::SceneNotFound),
        }
        Ok(programs)
    }

    /// Like [`Self::programs_with`] for a take from the preview: a vertical canvas that is unlinked,
    /// or cued to a scene without a main one in its row, takes its own preview along.
    pub fn programs_taking(&self, id: SceneId) -> Result<Programs> {
        let mut programs = self.programs_with(id)?;
        let own = self
            .vertical
            .and_then(|v| v.preview)
            .filter(|cued| self.linked_scene(*cued).is_none());
        if self.scene(id)?.kind == SceneKind::Scene {
            programs.vertical = own.or(programs.vertical);
        }
        Ok(programs)
    }

    pub fn put_on_air(&mut self, programs: Programs) -> Result<()> {
        self.scene(programs.main)?;
        if let Some(scene) = programs.vertical {
            self.scene(scene)?;
            self.vertical_mut()?.program = scene;
        }
        self.program = programs.main;
        self.black = false;
        Ok(())
    }

    /// Puts what `programs` had on air in the previews; scenes gone since then are left out.
    pub fn cue(&mut self, programs: Programs) {
        if self.scene(programs.main).is_ok() {
            self.preview = Some(programs.main);
        }
        let vertical = programs.vertical.filter(|id| self.scene(*id).is_ok());
        if let (Some(canvas), Some(scene)) = (&mut self.vertical, vertical) {
            canvas.preview = Some(scene);
        }
    }

    /// The scene in the same row of the other canvas's list, while the canvases are linked.
    pub(crate) fn linked_scene(&self, id: SceneId) -> Option<SceneId> {
        self.vertical.filter(|v| v.linked)?;
        let scene = self.scene(id).ok()?;
        let other = match scene.kind {
            SceneKind::Scene => SceneKind::Vertical,
            SceneKind::Vertical => SceneKind::Scene,
            SceneKind::Group => return None,
        };
        let rows = |kind| self.scenes.iter().filter(move |s| s.kind == kind);
        let row = rows(scene.kind).position(|s| s.id == id)?;
        rows(other).nth(row).map(|s| s.id)
    }
}
