use rollive_audio::{Level, SILENCE_DB, amplitude_to_db, apply_gain, db_to_amplitude};

#[test]
fn only_minus_infinity_is_silence() {
    assert!((amplitude_to_db(1.0)).abs() < 1e-6);
    assert!((amplitude_to_db(0.5) + 6.0206).abs() < 1e-3);
    assert_eq!(amplitude_to_db(0.0), f32::NEG_INFINITY);
    assert!((amplitude_to_db(1e-9) + 180.0).abs() < 1e-3);
    assert!((db_to_amplitude(-6.0206) - 0.5).abs() < 1e-4);
    assert!((db_to_amplitude(SILENCE_DB) - 0.001).abs() < 1e-6);
    assert!(db_to_amplitude(-96.0) > 0.0);
    assert_eq!(db_to_amplitude(f32::NEG_INFINITY), 0.0);
    assert_eq!(db_to_amplitude(f32::NAN), 0.0);
}

#[test]
fn level_measures_each_channel_and_true_peak_finds_peaks_between_samples() {
    let level = Level::measure(&[0.5, -1.0, -0.5, 0.5], false);
    assert!((level.peak_db[0] - amplitude_to_db(0.5)).abs() < 1e-6);
    assert!(level.peak_db[1].abs() < 1e-6);
    assert!((level.rms_db[1] - amplitude_to_db((1.25_f32 / 2.0).sqrt())).abs() < 1e-4);
    assert_eq!(Level::measure(&[], true).peak_db, [SILENCE_DB; 2]);
    let between: Vec<f32> = [0.0, 0.7, 0.7, 0.0].iter().flat_map(|s| [*s, *s]).collect();
    let sample = Level::measure(&between, false).peak_db[0];
    let real = Level::measure(&between, true).peak_db[0];
    assert!(real > sample + 0.3, "{sample} -> {real}");
    assert_eq!(
        rollive_audio::channel_peaks(&[0.25, -0.5, -0.75, 0.1]),
        [0.75, 0.5]
    );
}

#[test]
fn gain_and_mute() {
    let mut samples = [0.5, -0.5];
    apply_gain(&mut samples, -6.0206, false);
    assert!((samples[0] - 0.25).abs() < 1e-4);
    apply_gain(&mut samples, 0.0, true);
    assert_eq!(samples, [0.0, 0.0]);
}
