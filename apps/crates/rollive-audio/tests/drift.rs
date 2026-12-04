use rollive_audio::{DriftCompensator, SourceResampler, TICK_FRAMES};
use rollive_media::AudioBlock;

const RATE: u32 = 48_000;
const TICKS_PER_HOUR: usize = 3600 * RATE as usize / TICK_FRAMES;

/// Fill of a device whose clock runs `ppm` parts per million off the engine's, over an hour.
fn fills_over_an_hour(ppm: f64) -> Vec<f64> {
    let mut drift = DriftCompensator::default();
    #[allow(clippy::cast_precision_loss)]
    let played = TICK_FRAMES as f64 * (1.0 + ppm / 1e6);
    let mut queued = 0.0_f64;
    (0..TICKS_PER_HOUR)
        .map(|_| {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let delta = drift.delta(queued as usize, TICK_FRAMES, RATE);
            #[allow(clippy::cast_precision_loss)]
            let pushed = TICK_FRAMES as f64 + f64::from(delta);
            queued = (queued + pushed - played).max(0.0);
            queued
        })
        .collect()
}

#[test]
fn monitor_latency_stays_put_for_an_hour_on_a_drifting_device() {
    for ppm in [-1000.0, -100.0, 0.0, 100.0, 1000.0] {
        let fills = fills_over_an_hour(ppm);
        let settled = &fills[fills.len() / 10..];
        let (low, high) = settled
            .iter()
            .fold((f64::MAX, 0.0_f64), |(l, h), f| (l.min(*f), h.max(*f)));
        assert!(low > 1000.0 && high < 2000.0, "{ppm} ppm: {low}..{high}");
    }
}

#[test]
fn stretching_adds_or_drops_frames_continuously() {
    let block = AudioBlock {
        samples: vec![0.25; TICK_FRAMES * 2],
        channels: 2,
        sample_rate: RATE,
    };
    let frames = |delta: i32| {
        let mut resampler = SourceResampler::default();
        (0..100)
            .map(|_| resampler.process_stretched(&block, RATE, delta).len() / 2)
            .sum::<usize>()
    };
    let plain = frames(0);
    assert!(plain.abs_diff(100 * TICK_FRAMES) < 64, "{plain}");
    assert!(frames(5).abs_diff(plain + 500) < 16);
    assert!(frames(-5).abs_diff(plain - 500) < 16);
}
