/// Sums interleaved tracks sample by sample, padding shorter ones with silence and clamping to ±1.
pub fn mix(tracks: &[Vec<f32>]) -> Vec<f32> {
    let len = tracks.iter().map(Vec::len).max().unwrap_or(0);
    let mut out = vec![0.0; len];
    for track in tracks {
        for (acc, sample) in out.iter_mut().zip(track) {
            *acc += sample;
        }
    }
    for sample in &mut out {
        *sample = sample.clamp(-1.0, 1.0);
    }
    out
}
