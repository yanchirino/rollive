mod support;

use std::sync::Arc;
use std::time::Duration;

use rollive_guest::media::{GuestMedia, Outgoing};
use support::browser::{Browser, LOOPBACK};
use support::encode::{encode_opus, encode_vp8};
use uuid::Uuid;

#[test]
fn decoded_guest_media_is_available_until_disconnect() {
    let media = GuestMedia::default();
    let guest = Uuid::new_v4();
    let (offer, mut browser) = Browser::offer();
    browser.accept(&media.connect(guest, &offer, LOOPBACK).unwrap());
    let (video, audio) = (encode_vp8(64, 48), encode_opus());
    let mut heard = Vec::new();
    let program = Arc::new(rollive_media::Frame {
        width: 64,
        height: 36,
        rgba: vec![90; 64 * 36 * 4],
    });
    let mut last = std::time::Instant::now();
    let received = browser.pump(
        &video,
        &audio,
        |connected| {
            heard.extend(media.take_audio(guest));
            // Real time, like the audio engine and the renderer: one 20 ms block per turn.
            if connected && last.elapsed() >= Duration::from_millis(20) {
                last = std::time::Instant::now();
                media.mix_minus(guest, vec![0.0; 960 * 2]);
                media.return_feed(guest, Arc::clone(&program));
            }
        },
        |received| {
            media.frame(guest).is_some()
                && received.contains(&str0m::format::Codec::Opus)
                && received.contains(&str0m::format::Codec::Vp8)
        },
    );
    assert!(received.contains(&str0m::format::Codec::Vp8));
    heard.extend(media.take_audio(guest));
    let frame = media.frame(guest).unwrap();
    assert_eq!((frame.width, frame.height), (64, 48));
    assert_ne!(heard.len(), 0);
    assert_eq!(media.guests(), [guest]);
    media.send(
        guest,
        Outgoing::Audio {
            data: audio[0].clone(),
            duration: Duration::from_millis(20),
        },
    );
    media.disconnect(guest);
    std::thread::sleep(Duration::from_millis(50));
    assert!(media.frame(guest).is_none());
    assert!(!media.is_connected(guest));
    assert!(media.connect(guest, "bad", LOOPBACK).is_err());
}
