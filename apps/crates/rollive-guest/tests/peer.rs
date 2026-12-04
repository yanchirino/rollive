mod support;

use std::cell::RefCell;
use std::time::Duration;

use rollive_guest::media::{Outgoing, Peer, PeerEvent, VideoCodec, host_address};
use str0m::format::Codec;
use support::browser::{Browser, LOOPBACK};

/// A valid Opus TOC byte plus padding: enough for depacketizing, nobody decodes it here.
const OPUS: [u8; 3] = [0xf8, 0xff, 0xfe];
const VP8: [u8; 10] = [0x10, 0x02, 0x00, 0x9d, 0x01, 0x2a, 0x02, 0x00, 0x02, 0x00];

#[test]
fn guest_media_reaches_the_studio_and_back() {
    let (offer, mut browser) = Browser::offer();
    let (answer, peer) = Peer::answer(&offer, LOOPBACK).unwrap();
    browser.accept(&answer);
    let events = RefCell::new(Vec::new());
    let received = browser.pump(
        &[VP8.to_vec()],
        &[OPUS.to_vec()],
        |connected| {
            events.borrow_mut().extend(peer.events());
            if connected {
                let duration = Duration::from_millis(20);
                peer.send(Outgoing::Audio {
                    data: OPUS.to_vec(),
                    duration,
                });
            }
        },
        |received| {
            let events = events.borrow();
            received.contains(&Codec::Opus)
                && events.iter().any(|e| matches!(e, PeerEvent::Audio(_)))
                && events.iter().any(|e| matches!(e, PeerEvent::Video { .. }))
        },
    );
    let events = events.into_inner();
    assert!(events.contains(&PeerEvent::Connected));
    assert!(events.contains(&PeerEvent::Audio(OPUS.to_vec())));
    assert!(events.iter().any(|e| matches!(
        e,
        PeerEvent::Video {
            codec: VideoCodec::Vp8,
            ..
        }
    )));
    assert!(received.contains(&Codec::Opus));
    peer.send(Outgoing::Video {
        data: VP8.to_vec(),
        duration: Duration::from_millis(33),
    });
}

#[test]
fn malformed_offers_are_rejected() {
    assert!(Peer::answer("not sdp", LOOPBACK).is_err());
}

#[test]
fn host_address_is_ipv4() {
    assert!(host_address().is_ipv4());
}
