/// Folds interleaved stereo to the same signal on both sides.
pub fn apply_mono(stereo: &mut [f32]) {
    for frame in stereo.as_chunks_mut::<2>().0 {
        let mid = f32::midpoint(frame[0], frame[1]);
        frame.fill(mid);
    }
}
