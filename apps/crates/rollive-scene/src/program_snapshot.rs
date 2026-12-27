use crate::collection::SceneCollection;
use crate::error::Result;
use crate::scene::Scene;
use crate::scene_id::SceneId;
use crate::source::Source;
use crate::source_id::SourceId;

impl SceneCollection {
    /// Freezes the scene each canvas has on air into its snapshot; with `copy_sources`, duplicable
    /// sources get private copies too, so editing their properties leaves the programs alone.
    pub fn snapshot_program(&mut self, copy_sources: bool) -> Result<()> {
        let programs = self.programs();
        self.snapshot_sources.clear();
        let mut copies = Vec::new();
        self.program_snapshot = Some(self.frozen(programs.main, copy_sources, &mut copies)?);
        self.vertical_snapshot = programs
            .vertical
            .map(|id| self.frozen(id, copy_sources, &mut copies))
            .transpose()?;
        Ok(())
    }

    /// `copies` pairs the sources copied so far with their copies, so both canvases share one.
    fn frozen(
        &mut self,
        id: SceneId,
        copy_sources: bool,
        copies: &mut Vec<(SourceId, SourceId)>,
    ) -> Result<Scene> {
        let mut snapshot = self.scene(id)?.clone();
        if !copy_sources {
            return Ok(snapshot);
        }
        for item in &mut snapshot.items {
            if let Some((_, copy)) = copies.iter().find(|(original, _)| *original == item.source) {
                item.source = *copy;
                continue;
            }
            let Some(original) = self.sources.iter().find(|s| s.id == item.source) else {
                continue;
            };
            if original.kind.is_duplicable() {
                let copy = Source {
                    id: SourceId::new(),
                    ..original.clone()
                };
                copies.push((original.id, copy.id));
                item.source = copy.id;
                self.snapshot_sources.push(copy);
            }
        }
        Ok(snapshot)
    }

    pub fn clear_snapshot(&mut self) {
        self.program_snapshot = None;
        self.vertical_snapshot = None;
        self.snapshot_sources.clear();
    }
}
