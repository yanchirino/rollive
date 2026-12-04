use rollive_audio::{Buffering, SourceBuffers, SourceResampler, TICK_FRAMES, mix};
use rollive_media::AudioBlock;
use rollive_scene::SourceId;

#[allow(clippy::cast_possible_wrap)]
const TICK: i64 = TICK_FRAMES as i64;

fn block(samples: Vec<f32>, channels: u16, sample_rate: u32) -> AudioBlock {
    AudioBlock {
        samples,
        channels,
        sample_rate,
    }
}

#[allow(clippy::cast_precision_loss)]
fn sine(frames: usize, from: usize, rate: f32) -> Vec<f32> {
    (from..from + frames)
        .map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / rate).sin())
        .collect()
}

#[test]
fn resampling_is_continuous_across_irregular_blocks_and_keeps_duration() {
    let mut resampler = SourceResampler::default();
    let mut out = Vec::new();
    let mut read = 0;
    for size in [441, 100, 1000, 7, 2862].iter().cycle().take(50) {
        out.extend(resampler.process(&block(sine(*size, read, 44_100.0), 1, 44_100), 48_000));
        read += size;
    }
    let expected = read * 48_000 / 44_100;
    let frames = out.len() / 2;
    assert!(
        frames <= expected && expected - frames < 64,
        "{frames} vs {expected}"
    );
    let left: Vec<f32> = out.as_chunks::<2>().0.iter().map(|f| f[0]).collect();
    let jump = left
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    assert!(jump < 0.06 * 1.42, "click of {jump}");
}

#[test]
fn stereo_at_the_engine_rate_passes_through_and_empty_stays_empty() {
    let mut resampler = SourceResampler::default();
    assert_eq!(
        resampler.process(&block(vec![0.5, 0.25], 2, 48_000), 48_000),
        [0.5, 0.25]
    );
    assert_eq!(
        resampler
            .process(&block(Vec::new(), 1, 44_100), 48_000)
            .len(),
        0
    );
    let up = resampler.process(&block(vec![0.25; 4800], 1, 48_000), 48_000);
    assert_eq!(up.len() % 2, 0);
}

#[test]
fn buffers_align_sources_and_drop_what_is_late() {
    let id = SourceId::new();
    let mut buffers = SourceBuffers::new(0);
    buffers.set_limits(Buffering::new(true));
    assert_eq!(buffers.ticks(), 1);
    buffers.push(id, 3 * TICK, &vec![0.5; TICK_FRAMES * 4]);
    let first = buffers.tick(3 * TICK);
    assert_eq!(first[0].1, vec![0.5; TICK_FRAMES * 2]);
    let second = buffers.tick(4 * TICK);
    assert_eq!(second[0].1, vec![0.5; TICK_FRAMES * 2]);
    assert_eq!(buffers.tick(5 * TICK)[0].1, vec![0.0; TICK_FRAMES * 2]);
    buffers.push(id, 8 * TICK, &vec![0.25; TICK_FRAMES]);
    let partial = &buffers.tick(9 * TICK)[0].1;
    assert_eq!(partial[..TICK_FRAMES], vec![0.0; TICK_FRAMES]);
    assert_eq!(partial[TICK_FRAMES..], vec![0.25; TICK_FRAMES]);
    buffers.retain(|_| false);
    assert_eq!(buffers.tick(10 * TICK).len(), 0);
}

#[test]
fn late_audio_grows_the_buffer_up_to_its_limit() {
    let id = SourceId::new();
    let mut buffers = SourceBuffers::new(0);
    buffers.tick(10 * TICK);
    buffers.push(id, 10 * TICK, &vec![0.5; TICK_FRAMES * 6]);
    assert_eq!(buffers.ticks(), 3);
    assert_eq!(buffers.tick(11 * TICK)[0].1, vec![0.5; TICK_FRAMES * 2]);
    buffers.set_limits(Buffering {
        max_ticks: 2,
        fixed: false,
    });
    assert_eq!(buffers.ticks(), 2);
    buffers.push(id, 0, &vec![0.5; TICK_FRAMES * 40]);
    assert_eq!(buffers.ticks(), 2);
}

#[test]
fn mixing_pads_and_clamps() {
    assert_eq!(mix(&[vec![0.5, 0.5, 0.5], vec![0.8]]), [1.0, 0.5, 0.5]);
    assert_eq!(mix(&[]).len(), 0);
}

fn feed_on_time(
    buffers: &mut SourceBuffers,
    id: SourceId,
    ticks: std::ops::Range<i64>,
) -> Vec<f32> {
    let mut mixed = Vec::new();
    for tick in ticks {
        buffers.push(id, tick * TICK, &vec![0.5; TICK_FRAMES * 2]);
        mixed.extend(buffers.tick(tick * TICK).remove(0).1);
    }
    mixed
}

#[test]
fn buffering_added_for_one_late_arrival_is_given_back_without_gaps() {
    let id = SourceId::new();
    let mut buffers = SourceBuffers::new(0);
    feed_on_time(&mut buffers, id, 1..10);
    assert_eq!(buffers.ticks(), 0);
    buffers.push(id, 9 * TICK, &vec![0.5; TICK_FRAMES * 6]);
    assert_eq!(buffers.ticks(), 3);
    let settle = i64::from(48_000 * 10 / 1024);
    let mixed = feed_on_time(&mut buffers, id, 10..10 + settle);
    assert_eq!(buffers.ticks(), 3);
    assert!(mixed.iter().all(|s| (s - 0.5).abs() < 1e-6));
    let mixed = feed_on_time(&mut buffers, id, 10 + settle..20 + settle);
    assert_eq!(buffers.ticks(), 0);
    assert!(mixed.iter().all(|s| (s - 0.5).abs() < 1e-6));
}

#[test]
fn buffering_a_steadily_late_source_needs_is_kept() {
    let id = SourceId::new();
    let mut buffers = SourceBuffers::new(0);
    buffers.tick(0);
    for tick in 1..1500 {
        buffers.push(id, (tick - 2) * TICK, &vec![0.5; TICK_FRAMES * 2]);
        buffers.tick(tick * TICK);
    }
    assert_eq!(buffers.ticks(), 2);
}
