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

    /// What both canvases show once `id` is on air on its own; while linked the scene of the same
    /// name follows on the other canvas.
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

    /// Like [`Self::programs_with`] for a take from the preview: an unlinked vertical canvas takes
    /// its own preview along with the main one.
    pub fn programs_taking(&self, id: SceneId) -> Result<Programs> {
        let mut programs = self.programs_with(id)?;
        if let Some(vertical) = &self.vertical
            && !vertical.linked
            && self.scene(id)?.kind == SceneKind::Scene
        {
            programs.vertical = vertical.preview.or(programs.vertical);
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

    /// The scene of the same name on the other canvas, while the canvases are linked.
    pub(crate) fn linked_scene(&self, id: SceneId) -> Option<SceneId> {
        self.vertical.filter(|v| v.linked)?;
        let scene = self.scene(id).ok()?;
        let other = match scene.kind {
            SceneKind::Scene => SceneKind::Vertical,
            SceneKind::Vertical => SceneKind::Scene,
            SceneKind::Group => return None,
        };
        self.scenes
            .iter()
            .find(|s| s.kind == other && s.name == scene.name)
            .map(|s| s.id)
    }
}
