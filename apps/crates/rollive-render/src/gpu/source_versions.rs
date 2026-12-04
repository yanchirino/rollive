use std::collections::HashMap;

use rollive_scene::SourceId;

/// Per-source counters from one shared sequence, so a removed source that comes back never
/// repeats a value: the input moves with every new upload and the picture with every change
/// to what the scene draws for the source.
#[derive(Debug, Default)]
pub struct SourceVersions {
    next: u64,
    inputs: HashMap<SourceId, u64>,
    pictures: HashMap<SourceId, u64>,
}

impl SourceVersions {
    pub fn input_changed(&mut self, source: SourceId) {
        self.next += 1;
        self.inputs.insert(source, self.next);
        self.pictures.insert(source, self.next);
    }

    pub fn picture_changed(&mut self, source: SourceId) {
        self.next += 1;
        self.pictures.insert(source, self.next);
    }

    pub fn input(&self, source: SourceId) -> u64 {
        self.inputs.get(&source).copied().unwrap_or_default()
    }

    pub fn picture(&self, source: SourceId) -> u64 {
        self.pictures.get(&source).copied().unwrap_or_default()
    }

    pub fn retain(&mut self, alive: &[SourceId]) {
        self.inputs.retain(|id, _| alive.contains(id));
        self.pictures.retain(|id, _| alive.contains(id));
    }
}
