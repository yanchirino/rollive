use std::f32::consts::FRAC_PI_2;

const DEAD_ZONE: f32 = 0.01;

/// Sine-law pan: -1 keeps only the left channel, 1 only the right. Near center the signal is left
/// untouched, so a centered source keeps unity gain instead of the law's −3 dB.
pub fn apply_balance(stereo: &mut [f32], balance: f32) {
    let pan = f32::midpoint(balance.clamp(-1.0, 1.0), 1.0);
    if (pan - 0.5).abs() <= DEAD_ZONE {
        return;
    }
    let (left, right) = (((1.0 - pan) * FRAC_PI_2).sin(), (pan * FRAC_PI_2).sin());
    for frame in stereo.as_chunks_mut::<2>().0 {
        frame[0] *= left;
        frame[1] *= right;
    }
}
