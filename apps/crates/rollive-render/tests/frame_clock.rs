use std::time::{Duration, Instant};

use rollive_render::FrameClock;
use rollive_setup::FrameRate;

#[test]
fn waits_one_period_and_skips_missed_frames() {
    let start = Instant::now();
    let mut clock = FrameClock::new(FrameRate::new(50, 1), start);
    assert_eq!(clock.period(), Duration::from_millis(20));
    assert_eq!(clock.tick(start), Duration::from_millis(20));
    assert_eq!(
        clock.tick(start + Duration::from_millis(30)),
        Duration::from_millis(10)
    );
    assert_eq!(
        clock.tick(start + Duration::from_millis(200)),
        Duration::ZERO
    );
    assert_eq!(clock.lagged(), 7);
    assert_eq!(
        clock.tick(start + Duration::from_millis(205)),
        Duration::from_millis(15)
    );
    assert_eq!(clock.rendered(), 4);
}

#[test]
fn fractional_rates_never_drift() {
    let start = Instant::now();
    let rate = FrameRate::new(30_000, 1001);
    let mut clock = FrameClock::new(rate, start);
    assert_eq!(clock.rate(), rate);
    let mut now = start;
    for _ in 0..30_000 {
        now += clock.tick(now);
    }
    assert_eq!(now - start, Duration::from_secs(1001));
    assert_eq!(clock.lagged(), 0);
}

#[test]
fn zero_fps_is_clamped() {
    assert_eq!(
        FrameClock::new(FrameRate::new(0, 0), Instant::now()).period(),
        Duration::from_secs(1)
    );
}
