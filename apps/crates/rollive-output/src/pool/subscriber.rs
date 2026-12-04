use std::sync::{Arc, Mutex};

use super::packet_sink::PacketSink;
use super::pool_event::PoolEvent;
use crate::encoded_packet::EncodedPacket;
use crate::lock::lock;
use crate::track::Track;
use crate::track_packet::TrackPacket;

/// One output reading an encoder: it files packets under its own track number, and a video
/// subscriber that joins late starts at the next keyframe.
pub struct Subscriber {
    pub id: u64,
    pub sink: Arc<dyn PacketSink>,
    pub track: Track,
    pub awaiting_key: bool,
}

impl std::fmt::Debug for Subscriber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscriber")
            .field("id", &self.id)
            .field("track", &self.track)
            .finish_non_exhaustive()
    }
}

/// Hands `packets` to every subscriber of one encoder, sharing each one between them. Sending
/// happens outside the lock, so an output whose queue is full holds up only this encoder.
pub fn deliver(subscribers: &Mutex<Vec<Subscriber>>, packets: Vec<EncodedPacket>) {
    if packets.is_empty() {
        return;
    }
    let packets: Vec<Arc<EncodedPacket>> = packets.into_iter().map(Arc::new).collect();
    let targets: Vec<(Arc<dyn PacketSink>, Track, usize)> = lock(subscribers)
        .iter_mut()
        .filter_map(|subscriber| {
            let from = if subscriber.awaiting_key {
                let key = packets.iter().position(|p| p.is_key())?;
                subscriber.awaiting_key = false;
                key
            } else {
                0
            };
            Some((Arc::clone(&subscriber.sink), subscriber.track, from))
        })
        .collect();
    for (sink, track, from) in targets {
        for packet in &packets[from..] {
            sink.send(PoolEvent::Packet(TrackPacket {
                track,
                packet: Arc::clone(packet),
            }));
        }
    }
}

/// Tells every subscriber the encoder stopped with `error`.
pub fn fail(subscribers: &Mutex<Vec<Subscriber>>, error: &str) {
    let sinks: Vec<_> = lock(subscribers)
        .iter()
        .map(|s| Arc::clone(&s.sink))
        .collect();
    for sink in sinks {
        sink.send(PoolEvent::Error(error.to_string()));
    }
}
