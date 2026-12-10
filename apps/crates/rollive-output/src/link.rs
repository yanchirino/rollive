use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use rollive_media::units::MICROS_PER_MS;

use crate::delay_queue::DelayQueue;
use crate::endpoint::{ConnectError, LinkEndpoint, connect};
use crate::link_options::LinkOptions;
use crate::link_status::LinkStatus;
use crate::lock::lock;
use crate::muxer::Muxer;
use crate::packet_queue::PacketQueue;
use crate::reconnect::Reconnect;
use crate::stream_spec::{StreamSpec, has_video};
use crate::track_packet::TrackPacket;

const IDLE: Duration = Duration::from_millis(100);

/// One destination on its own thread, so a slow or dead server never stalls the others.
#[derive(Debug)]
pub struct Link {
    queue: Arc<Outbox>,
    status: Arc<Mutex<LinkStatus>>,
    worker: Option<JoinHandle<()>>,
}

/// The destination's packet queues plus the signal its writer thread waits on.
#[derive(Debug)]
struct Outbox {
    queue: Mutex<Pending>,
    ready: Condvar,
    start: Instant,
}

#[derive(Debug)]
struct Pending {
    delayed: Option<DelayQueue>,
    packets: PacketQueue,
    /// Until the first connection nothing is queued, so connecting is not counted as drops.
    connected: bool,
    reconnecting: bool,
    closed: bool,
}

impl Outbox {
    fn now_ms(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

impl Link {
    pub fn open(endpoint: LinkEndpoint, specs: Vec<StreamSpec>, options: LinkOptions) -> Self {
        let queue = Arc::new(Outbox {
            queue: Mutex::new(Pending {
                delayed: options
                    .delay
                    .enabled
                    .then(|| DelayQueue::new(options.delay)),
                packets: PacketQueue::new(options.thresholds),
                connected: false,
                reconnecting: false,
                closed: false,
            }),
            ready: Condvar::new(),
            start: Instant::now(),
        });
        let status = Arc::new(Mutex::new(LinkStatus::default()));
        let (outbox, shared) = (Arc::clone(&queue), Arc::clone(&status));
        let reconnect = Reconnect::with_random_jitter(options.reconnect);
        let worker = thread::spawn(move || run(&endpoint, &specs, &outbox, &shared, reconnect));
        Self {
            queue,
            status,
            worker: Some(worker),
        }
    }

    pub fn send(&self, packet: &TrackPacket) {
        let now = self.queue.now_ms();
        let mut pending = lock(&self.queue.queue);
        let connected = pending.connected;
        match pending.delayed.as_mut() {
            Some(delayed) => delayed.push(packet.clone(), now),
            None if connected => pending.packets.push(packet.clone()),
            None => return,
        }
        let mut status = lock(&self.status);
        status.dropped_packets = pending.packets.dropped();
        status.congestion = pending.packets.congestion();
        status.buffered_ms =
            u32::try_from(pending.packets.buffered_us() / MICROS_PER_MS).unwrap_or(u32::MAX);
        self.queue.ready.notify_one();
    }

    pub fn status(&self) -> LinkStatus {
        lock(&self.status).clone()
    }

    pub fn close(mut self) {
        lock(&self.queue.queue).closed = true;
        self.queue.ready.notify_one();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// The next packet to write, waiting up to `IDLE` (or until a delayed packet is due); `Err`
/// once the link is closed and drained.
fn next(outbox: &Outbox) -> Result<Option<TrackPacket>, ()> {
    let mut pending = lock(&outbox.queue);
    release(&mut pending, outbox.now_ms());
    if pending.packets.is_empty() && !pending.closed {
        let wait = pending
            .delayed
            .as_ref()
            .and_then(|d| d.due_in_ms(outbox.now_ms()))
            .map_or(IDLE, |ms| IDLE.min(Duration::from_millis(ms)));
        pending = outbox
            .ready
            .wait_timeout(pending, wait)
            .unwrap_or_else(PoisonError::into_inner)
            .0;
        release(&mut pending, outbox.now_ms());
    }
    match pending.packets.pop() {
        Some(packet) => Ok(Some(packet)),
        None if pending.closed => Err(()),
        None => Ok(None),
    }
}

/// Moves delayed packets that are due into the send queue.
fn release(pending: &mut Pending, now_ms: u64) {
    let reconnecting = pending.reconnecting;
    let Pending {
        delayed, packets, ..
    } = pending;
    if let Some(delayed) = delayed {
        while let Some(packet) = delayed.pop(now_ms, reconnecting) {
            packets.push(packet);
        }
    }
}

fn run(
    endpoint: &LinkEndpoint,
    specs: &[StreamSpec],
    outbox: &Outbox,
    status: &Mutex<LinkStatus>,
    mut reconnect: Reconnect,
) {
    let has_video = has_video(specs);
    let mut muxer: Option<Muxer> = None;
    // Decoders can only join at a keyframe, so after every (re)connect video waits for one.
    let mut awaiting_key = has_video;
    loop {
        if muxer.is_none() && reconnect.should_retry(outbox.now_ms()) {
            match connect(endpoint, specs) {
                Ok(opened) => {
                    muxer = Some(opened);
                    lock(&outbox.queue).connected = true;
                    reconnect.connected();
                    awaiting_key = has_video;
                }
                Err(ConnectError::Permanent) => reconnect.give_up(),
                Err(ConnectError::Transient) => reconnect.dropped(outbox.now_ms()),
            }
            publish(status, outbox, reconnect);
        }
        let packet = match next(outbox) {
            Ok(Some(packet)) => packet,
            Ok(None) => continue,
            Err(()) => break,
        };
        let Some(active) = muxer.as_mut() else {
            continue;
        };
        if awaiting_key {
            if !packet.is_video_key() {
                continue;
            }
            awaiting_key = false;
        }
        let size = packet.packet.size() as u64;
        if active.write(&packet).is_ok() {
            let mut status = lock(status);
            status.bytes_sent += size;
            status.sent_packets += 1;
        } else {
            muxer = None;
            reconnect.dropped(outbox.now_ms());
            publish(status, outbox, reconnect);
        }
    }
    if let Some(active) = muxer {
        let _ = active.finish();
    }
}

fn publish(status: &Mutex<LinkStatus>, outbox: &Outbox, reconnect: Reconnect) {
    lock(&outbox.queue).reconnecting = reconnect.reconnecting();
    let mut status = lock(status);
    status.state = reconnect.state();
    status.attempt = reconnect.attempt();
}
