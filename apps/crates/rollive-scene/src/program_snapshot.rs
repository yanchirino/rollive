use crate::collection::SceneCollection;
use crate::error::Result;
use crate::source::Source;
use crate::source_id::SourceId;

impl SceneCollection {
    /// Freezes the scene on air into the program snapshot; with `copy_sources`, duplicable
    /// sources get private copies too, so editing their properties leaves the program alone.
    pub fn snapshot_program(&mut self, copy_sources: bool) -> Result<()> {
        let mut snapshot = self.scene(self.program)?.clone();
        self.snapshot_sources.clear();
        if copy_sources {
            for item in &mut snapshot.items {
                let Some(original) = self.sources.iter().find(|s| s.id == item.source) else {
                    continue;
                };
                if original.kind.is_duplicable() {
                    let copy = Source {
                        id: SourceId::new(),
                        ..original.clone()
                    };
                    item.source = copy.id;
                    self.snapshot_sources.push(copy);
                }
            }
        }
        self.program_snapshot = Some(snapshot);
        Ok(())
    }

    pub fn clear_snapshot(&mut self) {
        self.program_snapshot = None;
        self.snapshot_sources.clear();
    }
}
