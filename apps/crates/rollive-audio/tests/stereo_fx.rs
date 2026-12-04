use rollive_audio::{apply_balance, apply_mono};

#[test]
fn mono_folds_both_sides() {
    let mut samples = [1.0, 0.0, 0.2, 0.4];
    apply_mono(&mut samples);
    assert_eq!(samples[..2], [0.5, 0.5]);
    assert!((samples[2] - 0.3).abs() < 1e-6 && (samples[3] - 0.3).abs() < 1e-6);
}

#[test]
fn balance_follows_the_sine_law_outside_the_center_dead_zone() {
    let close = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5;
    let pan = |balance| {
        let mut samples = [1.0, 1.0];
        apply_balance(&mut samples, balance);
        samples
    };
    assert_eq!(pan(0.0), [1.0, 1.0]);
    assert_eq!(pan(0.02), [1.0, 1.0]);
    let quarter = (std::f32::consts::FRAC_PI_4 * 0.5).sin();
    let three = (std::f32::consts::FRAC_PI_4 * 1.5).sin();
    assert!(close(pan(0.5), [quarter, three]));
    assert!(close(pan(-3.0), [1.0, 0.0]));
    assert!(close(pan(1.0), [0.0, 1.0]));
    let mut panned_then_mono = [0.0, 1.0];
    apply_balance(&mut panned_then_mono, 1.0);
    apply_mono(&mut panned_then_mono);
    assert!(close(panned_then_mono, [0.5, 0.5]));
}
