use rollive_scene::{FilterId, FilterKind, FilterType, SceneCollection, SourceId};

/// Gives `source` an async delay filter of `ms`.
pub fn async_delay(scenes: &mut SceneCollection, source: SourceId, ms: u32) -> FilterId {
    let id = scenes.add_filter(source, FilterType::AsyncDelay).unwrap();
    let mut filter = scenes
        .source(source)
        .unwrap()
        .filters
        .iter()
        .find(|f| f.id == id)
        .unwrap()
        .clone();
    filter.kind = FilterKind::AsyncDelay { ms };
    scenes.update_filter(source, filter).unwrap();
    id
}
