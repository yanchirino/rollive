use rollive_audio::mix;
use rollive_scene::SourceId;

/// Mix of the processed sources `include` accepts.
pub fn bus(processed: &[(SourceId, Vec<f32>)], include: impl Fn(SourceId) -> bool) -> Vec<f32> {
    let picked: Vec<Vec<f32>> = processed
        .iter()
        .filter(|(id, _)| include(*id))
        .map(|(_, samples)| samples.clone())
        .collect();
    mix(&picked)
}
