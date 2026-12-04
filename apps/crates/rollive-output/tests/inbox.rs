mod support;

use rollive_output::{EncoderPool, Inbox, InboxItem, PoolEvent, Track};
use support::{pump, request, video, x264};

const SIZE: (u32, u32) = (64, 36);
/// A few frames at the tests' 30 fps.
const TIGHT_MS: u64 = 200;
const FRAMES: u32 = 60;

fn message(item: Option<InboxItem<u32>>) -> Option<u32> {
    match item? {
        InboxItem::Message(value) => Some(value),
        InboxItem::Event(_) => None,
    }
}

fn video_packets(items: Vec<InboxItem<u32>>) -> usize {
    items
        .into_iter()
        .filter(|item| {
            matches!(item, InboxItem::Event(PoolEvent::Packet(p)) if p.track == Track::Video)
        })
        .count()
}

#[test]
fn messages_arrive_in_order_until_the_poster_leaves() {
    let inbox = Inbox::new(TIGHT_MS);
    let poster = inbox.poster();
    assert_eq!(poster.queued_ms(), 0);
    poster.post(1).unwrap();
    poster.post(2).unwrap();
    drop(poster);
    assert_eq!(message(inbox.recv()), Some(1));
    assert_eq!(message(inbox.recv()), Some(2));
    assert!(inbox.recv().is_none());
}

#[test]
fn messages_come_back_once_the_reader_is_gone() {
    let inbox = Inbox::<u32>::new(TIGHT_MS);
    let poster = inbox.poster();
    drop(inbox);
    assert_eq!(poster.post(7), Err(7));
}

#[test]
fn a_full_inbox_holds_up_its_encoder_without_losing_packets() {
    let pool = EncoderPool::default();
    let inbox = Inbox::<u32>::new(TIGHT_MS);
    let poster = inbox.poster();
    let subscription = pool
        .subscribe(
            &request(Some(video(SIZE.0, SIZE.1, x264(500))), Vec::new()),
            &inbox,
        )
        .unwrap();
    pump(&pool, SIZE, FRAMES, 0);
    assert!(inbox.is_stalled() && poster.is_stalled());
    assert!(poster.queued_ms() >= TIGHT_MS, "{}", poster.queued_ms());
    let held = video_packets(inbox.drain());
    assert!(held < FRAMES as usize / 2, "{held}");
    assert!(!inbox.is_stalled());
    assert_eq!(poster.queued_ms(), 0);
    drop(subscription);
    let received = held + video_packets(inbox.drain());
    let stats = pool.stats();
    assert!(stats.skipped_frames > 0);
    assert_eq!(received as u64, stats.total_frames - stats.skipped_frames);
}
