#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "synthetic test signals stay far below these limits"
)]

use std::f32::consts::PI;

use rollive_audio::{
    AudioFilter, Biquad, Curve, FADER_FLOOR_DB, FilterChain, amplitude_to_db, fader_to_db,
};
use rollive_scene::{
    Detector, ExpanderPreset, Filter, FilterId, FilterKind, FilterPreset, FilterType, SourceId,
    SuppressionMethod,
};

const RATE: u32 = 48_000;

fn sine(frequency: f32, amplitude: f32, seconds: f32) -> Vec<f32> {
    let frames = (RATE as f32 * seconds) as usize;
    (0..frames)
        .flat_map(|i| {
            let v = amplitude * (2.0 * PI * frequency * i as f32 / RATE as f32).sin();
            [v, v]
        })
        .collect()
}

/// Level of `frequency` in the left channel of the second half (after filters settle).
fn tone_db(stereo: &[f32], frequency: f32) -> f32 {
    let left: Vec<f32> = stereo.iter().step_by(2).copied().collect();
    let tail = &left[left.len() / 2..];
    let w = 2.0 * PI * frequency / RATE as f32;
    let (mut s1, mut s2) = (0.0_f32, 0.0_f32);
    for x in tail {
        let s = x + 2.0 * w.cos() * s1 - s2;
        s2 = s1;
        s1 = s;
    }
    let power = s1 * s1 + s2 * s2 - 2.0 * w.cos() * s1 * s2;
    amplitude_to_db(2.0 * power.sqrt() / tail.len() as f32)
}

fn run(kind: &FilterKind, mut stereo: Vec<f32>) -> Vec<f32> {
    AudioFilter::new(kind, RATE)
        .unwrap()
        .process(&mut stereo, &[]);
    stereo
}

fn peak_db(stereo: &[f32]) -> f32 {
    let tail = &stereo[stereo.len() / 2..];
    20.0 * tail.iter().fold(1e-12_f32, |m, s| m.max(s.abs())).log10()
}

#[test]
fn high_pass_removes_rumble_and_keeps_voice() {
    let kind = FilterKind::neutral(FilterType::HighPass);
    assert!(tone_db(&run(&kind, sine(25.0, 0.5, 1.0)), 25.0) < -15.0);
    assert!(
        (tone_db(&run(&kind, sine(1000.0, 0.5, 0.5)), 1000.0) - amplitude_to_db(0.5)).abs() < 0.5
    );
}

#[test]
fn equalizer_bands_boost_and_cut_their_range() {
    let eq = FilterKind::Equalizer {
        low_db: 6.0,
        mid_db: -6.0,
        high_db: 6.0,
    };
    let base = amplitude_to_db(0.1);
    assert!((tone_db(&run(&eq, sine(50.0, 0.1, 1.0)), 50.0) - base - 6.0).abs() < 1.0);
    let mid_only = FilterKind::Equalizer {
        low_db: 0.0,
        mid_db: -6.0,
        high_db: 0.0,
    };
    let mid = tone_db(&run(&mid_only, sine(2000.0, 0.1, 0.5)), 2000.0) - base;
    assert!((mid + 6.0).abs() < 1.5, "{mid}");
    assert!((tone_db(&run(&eq, sine(15000.0, 0.1, 0.5)), 15000.0) - base - 6.0).abs() < 1.0);
    let flat = FilterKind::neutral(FilterType::Equalizer);
    assert!((tone_db(&run(&flat, sine(1000.0, 0.1, 0.5)), 1000.0) - base).abs() < 0.2);
    let wild = FilterKind::Equalizer {
        low_db: 40.0,
        mid_db: 0.0,
        high_db: 0.0,
    };
    assert!(
        (tone_db(&run(&wild, sine(50.0, 0.01, 1.0)), 50.0) - amplitude_to_db(0.01) - 20.0).abs()
            < 1.0
    );
}

#[test]
fn compressor_reduces_level_above_threshold_and_adds_makeup() {
    let kind = FilterKind::Compressor {
        ratio: 4.0,
        threshold_db: -20.0,
        attack_ms: 1.0,
        release_ms: 50.0,
        output_gain_db: 3.0,
        sidechain: None,
    };
    assert!((peak_db(&run(&kind, sine(1000.0, 1.0, 0.5))) - -12.0).abs() < 1.0);
    let quiet = run(&kind, sine(1000.0, 0.01, 0.5));
    assert!((peak_db(&quiet) - (-40.0 + 3.0)).abs() < 0.5);
}

#[test]
fn gate_opens_closes_with_hysteresis_and_holds() {
    let gate = FilterKind::neutral(FilterType::NoiseGate);
    let closed = peak_db(&run(&gate, sine(1000.0, 0.001, 0.5)));
    assert!(closed <= -90.0, "{closed}");
    assert!((peak_db(&run(&gate, sine(1000.0, 0.5, 0.5))) - amplitude_to_db(0.5)).abs() < 0.5);
    let between = amplitude_to_amp(-29.0);
    assert!(peak_db(&run(&gate, sine(1000.0, between, 0.5))) <= -90.0);
    let mut opened = sine(1000.0, 0.5, 0.2);
    opened.extend(sine(1000.0, between, 0.5));
    let out = run(&gate, opened);
    assert!((peak_db(&out) - -29.0).abs() < 0.5);
    let quiet = amplitude_to_amp(-50.0);
    let mut burst = sine(1000.0, 0.5, 0.2);
    burst.extend(sine(1000.0, quiet, 1.0));
    let out = run(&gate, burst);
    let gain_at = |seconds: f32| {
        let frame = ((0.2 + seconds) * RATE as f32) as usize;
        let window = &out[frame * 2..(frame + 48) * 2];
        window.iter().fold(0.0_f32, |m, s| m.max(s.abs())) / quiet
    };
    assert!(gain_at(0.1) > 0.99, "held open: {}", gain_at(0.1));
    let (open, close) = (amplitude_to_amp(-26.0), amplitude_to_amp(-32.0));
    let decay = (0.5 - close) / (open - close) / 75.0;
    assert!(
        gain_at(decay + 0.15) > 0.99,
        "hold: {}",
        gain_at(decay + 0.15)
    );
    let release_mid = gain_at(decay + 0.2 + 0.075);
    assert!(
        (release_mid - 0.5).abs() < 0.1,
        "linear release: {release_mid}"
    );
    assert!(gain_at(decay + 0.4) < 1e-3);
}

fn expander(ratio: f32, detector: Detector) -> FilterKind {
    FilterKind::Expander {
        preset: ExpanderPreset::Expander,
        ratio,
        threshold_db: -40.0,
        attack_ms: 1.0,
        release_ms: 50.0,
        output_gain_db: 0.0,
        detector,
    }
}

#[test]
fn expander_pushes_quiet_audio_down_per_channel_to_its_floor() {
    let rms_below = run(
        &expander(2.0, Detector::Rms),
        sine(1000.0, amplitude_to_amp(-50.0), 0.5),
    );
    assert!(
        (peak_db(&rms_below) - -63.0).abs() < 1.0,
        "{}",
        peak_db(&rms_below)
    );
    let floored = run(
        &expander(10.0, Detector::Rms),
        sine(1000.0, amplitude_to_amp(-100.0), 0.5),
    );
    assert!(
        (peak_db(&floored) - -160.0).abs() < 1.0,
        "{}",
        peak_db(&floored)
    );
    let above = run(&expander(2.0, Detector::Peak), sine(1000.0, 0.5, 0.5));
    assert!((peak_db(&above) - amplitude_to_db(0.5)).abs() < 0.5);
    let mut split = sine(1000.0, 0.5, 0.5);
    let quiet = amplitude_to_amp(-50.0);
    split
        .iter_mut()
        .skip(1)
        .step_by(2)
        .for_each(|s| *s *= quiet / 0.5);
    let out = run(&expander(2.0, Detector::Rms), split);
    let channel = |c: usize| out.iter().skip(c).step_by(2).copied().collect::<Vec<_>>();
    assert!((peak_db(&channel(0)) - amplitude_to_db(0.5)).abs() < 0.5);
    assert!(peak_db(&channel(1)) < -60.0);
    assert_eq!(
        FilterKind::expander(ExpanderPreset::Gate),
        FilterKind::Expander {
            preset: ExpanderPreset::Gate,
            ratio: 10.0,
            threshold_db: -40.0,
            attack_ms: 10.0,
            release_ms: 125.0,
            output_gain_db: 0.0,
            detector: Detector::Rms,
        }
    );
}

#[test]
fn upward_compressor_lifts_quiet_audio_softly_around_the_knee() {
    let kind = |knee_db| FilterKind::UpwardCompressor {
        ratio: 0.5,
        threshold_db: -20.0,
        attack_ms: 1.0,
        release_ms: 50.0,
        output_gain_db: 0.0,
        knee_db,
        detector: Detector::Rms,
    };
    let lifted = run(&kind(10.0), sine(1000.0, amplitude_to_amp(-40.0), 0.5));
    assert!(
        (peak_db(&lifted) - -28.5).abs() < 1.0,
        "{}",
        peak_db(&lifted)
    );
    let at_threshold = amplitude_to_amp(-20.0 + 3.0103);
    let soft =
        peak_db(&run(&kind(10.0), sine(1000.0, at_threshold, 0.5))) - amplitude_to_db(at_threshold);
    let hard =
        peak_db(&run(&kind(0.0), sine(1000.0, at_threshold, 0.5))) - amplitude_to_db(at_threshold);
    assert!((soft - 0.625).abs() < 0.2, "{soft}");
    assert!(hard.abs() < 0.2, "{hard}");
    let loud = run(&kind(10.0), sine(1000.0, 0.5, 0.5));
    assert!((peak_db(&loud) - amplitude_to_db(0.5)).abs() < 0.2);
}

#[test]
fn sidechain_ducks_under_another_source_and_ignores_a_missing_one() {
    let host = SourceId::new();
    let kind = FilterKind::Compressor {
        ratio: 10.0,
        threshold_db: -30.0,
        attack_ms: 1.0,
        release_ms: 50.0,
        output_gain_db: 0.0,
        sidechain: Some(host),
    };
    let music = sine(440.0, 0.1, 0.5);
    let voice = sine(200.0, 0.8, 0.5);
    let mut ducked = music.clone();
    let mut filter = AudioFilter::new(&kind, RATE).unwrap();
    filter.process(&mut ducked, &[(host, voice)]);
    assert!(
        peak_db(&ducked) < amplitude_to_db(0.1) - 15.0,
        "{}",
        peak_db(&ducked)
    );
    let mut alone = music.clone();
    filter.process(&mut alone, &[]);
    let mut fresh = music;
    AudioFilter::new(&kind, RATE)
        .unwrap()
        .process(&mut fresh, &[(SourceId::new(), vec![1.0; 8])]);
    assert!((peak_db(&fresh) - amplitude_to_db(0.1)).abs() < 0.2);
}

fn amplitude_to_amp(db: f32) -> f32 {
    10_f32.powf(db / 20.0)
}

#[test]
fn limiter_never_passes_its_ceiling() {
    let kind = FilterKind::Limiter {
        threshold_db: -1.0,
        release_ms: 50.0,
    };
    let out = run(&kind, sine(220.0, 2.0, 0.5));
    let ceiling = amplitude_to_amp(-1.0) + 1e-4;
    assert!(out.iter().all(|s| s.abs() <= ceiling));
}

#[test]
fn exciter_adds_harmonics_only_to_the_highs() {
    let kind = FilterKind::Exciter {
        frequency: 3000.0,
        amount: 1.0,
    };
    let dry = sine(4000.0, 0.5, 0.5);
    let wet = run(&kind, dry.clone());
    assert!(tone_db(&wet, 8000.0) > tone_db(&dry, 8000.0) + 30.0);
    let low = sine(200.0, 0.5, 0.5);
    assert!((tone_db(&run(&kind, low.clone()), 200.0) - tone_db(&low, 200.0)).abs() < 0.5);
}

#[test]
fn bass_boost_lifts_lows_and_leaves_highs() {
    let FilterKind::BassBoost { .. } = FilterKind::neutral(FilterType::BassBoost) else {
        unreachable!();
    };
    let kind = FilterKind::BassBoost {
        frequency: 120.0,
        amount: 0.5,
        threshold_db: -30.0,
        ratio: 8.0,
        attack_ms: 5.0,
        release_ms: 120.0,
        makeup_db: 18.0,
    };
    let low = sine(60.0, 0.1, 1.0);
    assert!(tone_db(&run(&kind, low.clone()), 60.0) > tone_db(&low, 60.0) + 2.0);
    let high = sine(3000.0, 0.1, 0.5);
    assert!((tone_db(&run(&kind, high.clone()), 3000.0) - tone_db(&high, 3000.0)).abs() < 0.5);
}

#[test]
fn gain_and_polarity() {
    assert_eq!(run(&FilterKind::Polarity, vec![0.5, -0.25]), [-0.5, 0.25]);
    let louder = run(&FilterKind::Gain { db: 6.0206 }, vec![0.25, 0.25]);
    assert!((louder[0] - 0.5).abs() < 1e-4);
    assert!(AudioFilter::new(&FilterKind::neutral(FilterType::Sharpen), RATE).is_none());
}

#[test]
fn curves_and_biquad_edges() {
    let limit = Curve::Compress {
        threshold_db: -6.0,
        ratio: f32::INFINITY,
    };
    assert_eq!(limit.gain_db(0.0), -6.0);
    assert_eq!(limit.gain_db(-20.0), 0.0);
    let gate = Curve::Expand {
        threshold_db: -40.0,
        ratio: 40.0,
    };
    assert_eq!(gate.gain_db(-120.0), -90.0);
    let mut nyquist = Biquad::high_pass(1e9, RATE);
    let mut samples = sine(100.0, 0.5, 0.1);
    nyquist.process(&mut samples);
    assert!(samples.iter().all(|s| s.is_finite()));
}

fn filter(kind: FilterKind, enabled: bool) -> Filter {
    Filter {
        id: FilterId::new(),
        enabled,
        kind,
    }
}

#[test]
fn chain_runs_enabled_audio_filters_and_keeps_state() {
    let mut chain = FilterChain::default();
    assert!(chain.is_empty());
    let filters = [
        filter(FilterKind::Gain { db: 6.0206 }, true),
        filter(FilterKind::Polarity, false),
        filter(FilterKind::neutral(FilterType::Sharpen), true),
    ];
    chain.sync(&filters, RATE);
    assert_eq!(chain.len(), 1);
    let mut samples = vec![0.25, 0.25];
    chain.process(&mut samples, &[]);
    assert!((samples[0] - 0.5).abs() < 1e-4);
    let radio: Vec<Filter> = FilterPreset::RadioVoice
        .filters()
        .into_iter()
        .map(|k| filter(k, true))
        .collect();
    chain.sync(&radio, RATE);
    assert_eq!(chain.len(), radio.len());
    let mut voice = sine(180.0, 0.3, 1.0);
    voice
        .iter_mut()
        .zip(sine(2500.0, 0.1, 1.0))
        .for_each(|(a, b)| *a += b);
    chain.process(&mut voice, &[]);
    let ceiling = amplitude_to_amp(-1.0) + 1e-4;
    assert!(voice.iter().all(|s| s.abs() <= ceiling && s.is_finite()));
    assert!(tone_db(&voice, 5000.0) > -60.0);
    chain.sync(&radio, RATE);
    assert_eq!(chain.len(), radio.len());
}

#[test]
fn noise_suppression_keeps_block_length_and_removes_hiss() {
    for method in [
        SuppressionMethod::RnNoise,
        SuppressionMethod::Speex,
        SuppressionMethod::Nvidia,
    ] {
        suppresses(method);
    }
}

fn suppresses(method: SuppressionMethod) {
    // Low-passed noise, closer to room hum and fans than white noise, which RNNoise is not
    // trained to remove.
    let (mut seed, mut tone) = (1_u32, 0.0_f32);
    let mut hiss: Vec<f32> = (0..3 * RATE as usize)
        .flat_map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let white = (seed >> 8) as f32 / (1 << 24) as f32 - 0.5;
            tone += 0.05 * (white - tone);
            [tone * 0.2, tone * 0.2]
        })
        .collect();
    let before = rollive_audio::Level::measure(&hiss[hiss.len() / 2..], false).rms_db[0];
    let kind = FilterKind::NoiseSuppression {
        method,
        suppress_level_db: -30.0,
        intensity: 1.0,
    };
    let mut filter = AudioFilter::new(&kind, RATE).unwrap();
    let expected = hiss.len();
    for block in hiss.chunks_mut(1234) {
        filter.process(block, &[]);
    }
    assert_eq!(hiss.len(), expected);
    let after = rollive_audio::Level::measure(&hiss[hiss.len() * 2 / 3..], false).rms_db[0];
    assert!(after < before - 6.0, "{method:?}: {before} -> {after}");
}

fn monitor(device: &str, volume: f32) -> FilterKind {
    FilterKind::Monitor {
        device: device.into(),
        volume,
    }
}

#[test]
fn monitor_passes_audio_through_and_copies_it_at_its_volume() {
    let block = vec![0.5, -0.25, 0.125, 1.0];
    let mut full = AudioFilter::new(&monitor("", 100.0), RATE).unwrap();
    let mut out = block.clone();
    full.process(&mut out, &[]);
    assert_eq!(out, block);
    assert_eq!(full.tap(), Some(&block[..]));
    let mut silent = AudioFilter::new(&monitor("", 0.0), RATE).unwrap();
    let mut out = block.clone();
    silent.process(&mut out, &[]);
    assert_eq!(out, block);
    assert!(silent.tap().unwrap().iter().all(|s| *s == 0.0));
    let mut half = AudioFilter::new(&monitor("", 50.0), RATE).unwrap();
    half.process(&mut block.clone(), &[]);
    let gain = 10_f32.powf(fader_to_db(0.5) / 20.0);
    assert!((half.tap().unwrap()[0] - 0.5 * gain).abs() < 1e-6);
    assert!(gain > 0.0 && gain < 1.0);
    assert_eq!(
        AudioFilter::new(&FilterKind::Polarity, RATE).unwrap().tap(),
        None
    );
}

#[test]
fn fader_curve_runs_from_silence_to_unity() {
    assert_eq!(fader_to_db(1.0), 0.0);
    assert_eq!(fader_to_db(2.0), 0.0);
    assert_eq!(fader_to_db(0.0), FADER_FLOOR_DB);
    assert_eq!(fader_to_db(-1.0), FADER_FLOOR_DB);
    assert_eq!(fader_to_db(f32::NAN), FADER_FLOOR_DB);
    assert!(fader_to_db(0.5) > -20.0 && fader_to_db(0.5) < -5.0);
    assert!(fader_to_db(0.25) < fader_to_db(0.5) && fader_to_db(0.75) > fader_to_db(0.5));
}

#[test]
fn chain_taps_monitors_at_their_place_and_only_when_enabled() {
    let above = filter(monitor("headphones", 100.0), true);
    let below = filter(monitor("", 100.0), true);
    let off = filter(monitor("virtual", 100.0), false);
    let filters = [
        above.clone(),
        filter(FilterKind::Polarity, true),
        below.clone(),
        off,
    ];
    let mut chain = FilterChain::default();
    chain.sync(&filters, RATE);
    let mut samples = vec![0.5, 0.25];
    chain.process(&mut samples, &[]);
    assert_eq!(samples, [-0.5, -0.25]);
    let taps: Vec<_> = chain.taps().collect();
    assert_eq!(taps.len(), 2);
    assert_eq!(taps[0].filter, above.id);
    assert_eq!(taps[0].device, "headphones");
    assert_eq!(taps[0].stereo, [0.5, 0.25]);
    assert_eq!(taps[1].filter, below.id);
    assert_eq!(taps[1].device, "");
    assert_eq!(taps[1].stereo, [-0.5, -0.25]);
    chain.sync(&filters[1..], RATE);
    chain.process(&mut samples, &[]);
    let ids: Vec<FilterId> = chain.taps().map(|t| t.filter).collect();
    assert_eq!(ids, [below.id]);
    chain.sync(&filters[1..2], RATE);
    assert_eq!(chain.taps().count(), 0);
}
