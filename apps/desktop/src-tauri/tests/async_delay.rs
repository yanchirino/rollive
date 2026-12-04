use std::sync::Arc;
use std::time::Duration;

use rollive_desktop::preview::AsyncDelay;
use rollive_media::{Frame, VideoFrame};
use rollive_scene::SourceId;

fn frame(rgba: u32) -> Arc<VideoFrame> {
    Arc::new(Frame::solid(rgba).into())
}

#[test]
fn frames_wait_their_delay_and_skip_to_the_newest_due() {
    let mut delay = AsyncDelay::default();
    let cam = SourceId::new();
    let at = Duration::from_millis;
    assert_eq!(delay.delay(cam, frame(1), 100, at(0)), None);
    assert_eq!(delay.delay(cam, frame(2), 100, at(50)), None);
    assert_eq!(delay.delay(cam, frame(3), 100, at(60)), None);
    assert_eq!(delay.delay(cam, frame(4), 100, at(100)), Some(frame(1)));
    assert_eq!(delay.delay(cam, frame(5), 100, at(170)), Some(frame(3)));
    assert_eq!(delay.delay(cam, frame(6), 100, at(180)), None);
    assert_eq!(delay.delay(cam, frame(7), 0, at(190)), Some(frame(7)));
    assert_eq!(delay.delay(cam, frame(8), 100, at(200)), None);
    delay.retain(|_| false);
    assert_eq!(delay.delay(cam, frame(9), 100, at(400)), None);
}

#[test]
fn memory_frames_are_shared_while_waiting_and_passing() {
    let mut delay = AsyncDelay::default();
    let cam = SourceId::new();
    let at = Duration::from_millis;
    let shown = frame(1);
    let passed = delay.delay(cam, Arc::clone(&shown), 0, at(0)).unwrap();
    assert!(Arc::ptr_eq(&passed, &shown));
    assert_eq!(delay.delay(cam, Arc::clone(&shown), 10, at(0)), None);
    let held = delay.delay(cam, frame(2), 10, at(10)).unwrap();
    assert!(Arc::ptr_eq(&held, &shown));
}
