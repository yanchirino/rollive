use std::time::Duration;

use rollive_capture::{Watch, to_stereo, watch};

fn stereo(input: &[f32], channels: u16, downmix: bool, map: &[i32]) -> Vec<f32> {
    to_stereo(input, channels, downmix, map).collect()
}

#[test]
fn downmix_turns_any_layout_into_stereo() {
    assert_eq!(stereo(&[0.5, 0.25], 1, true, &[]), [0.5, 0.5, 0.25, 0.25]);
    assert_eq!(stereo(&[0.1, 0.2], 2, true, &[]), [0.1, 0.2]);
    let surround = [0.2, 0.4, 0.6, 0.8];
    assert_eq!(stereo(&surround, 4, true, &[]), [0.4, 0.6]);
}

#[test]
fn the_channel_map_picks_each_side_or_silence() {
    let frame = [0.1, 0.2, 0.3];
    assert_eq!(stereo(&frame, 3, false, &[2, 0]), [0.3, 0.1]);
    assert_eq!(stereo(&frame, 3, false, &[-1, 7]), [0.0, 0.0]);
    assert_eq!(stereo(&frame, 3, false, &[]), [0.1, 0.2]);
    assert_eq!(stereo(&[0.9], 1, false, &[]), [0.9, 0.9]);
}

#[test]
fn devices_follow_the_default_quickly_and_retry_failures_calmly() {
    assert_eq!(watch(true, "mic", Some("mic"), false), Watch::Keep);
    assert_eq!(
        watch(true, "mic", Some("usb"), false),
        Watch::ReopenAfter(Duration::from_millis(300))
    );
    assert_eq!(watch(false, "mic", Some("usb"), false), Watch::Keep);
    assert_eq!(
        watch(false, "mic", Some("mic"), true),
        Watch::ReopenAfter(Duration::from_millis(2000))
    );
    assert_eq!(
        watch(true, "", None, false),
        Watch::ReopenAfter(Duration::from_millis(300))
    );
}
