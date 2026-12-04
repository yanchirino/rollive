use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use str0m::change::SdpOffer;
use str0m::format::Codec;
use str0m::media::{Frequency, MediaKind, MediaTime, Mid};
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, IceConnectionState, Input, Output, Rtc, RtcConfig, RtcError};

use rollive_media::units::MICROS_PER_SECOND;

use super::outgoing::Outgoing;
use super::peer_event::{PeerEvent, VideoCodec};

const DATAGRAM: usize = 2000;
/// Upper bound on how long the loop sleeps, so outgoing media and stop requests are seen promptly.
const TICK: Duration = Duration::from_millis(10);

/// One guest's WebRTC session on its own UDP socket and thread.
#[derive(Debug)]
pub struct Peer {
    events: Receiver<PeerEvent>,
    outgoing: Sender<Outgoing>,
    stop: Arc<AtomicBool>,
}

impl Peer {
    /// Accepts the guest's offer and returns the answer to send back plus the running peer.
    pub fn answer(offer: &str, host: IpAddr) -> Result<(String, Self), RtcError> {
        let offer = SdpOffer::from_sdp_string(offer)?;
        let socket = UdpSocket::bind(SocketAddr::new(host, 0))?;
        let mut rtc = RtcConfig::new().build(Instant::now());
        rtc.add_local_candidate(Candidate::host(socket.local_addr()?, "udp")?);
        let answer = rtc.sdp_api().accept_offer(offer)?.to_sdp_string();
        let (events_in, events) = mpsc::channel();
        let (outgoing, outgoing_in) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        thread::spawn(move || {
            let _ = run(&mut rtc, &socket, &events_in, &outgoing_in, &stopped);
            let _ = events_in.send(PeerEvent::Closed);
        });
        Ok((
            answer,
            Self {
                events,
                outgoing,
                stop,
            },
        ))
    }

    pub fn events(&self) -> Vec<PeerEvent> {
        self.events.try_iter().collect()
    }

    pub fn send(&self, media: Outgoing) {
        let _ = self.outgoing.send(media);
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn run(
    rtc: &mut Rtc,
    socket: &UdpSocket,
    events: &Sender<PeerEvent>,
    outgoing: &Receiver<Outgoing>,
    stop: &AtomicBool,
) -> Result<(), RtcError> {
    let mut clock = MediaClock::default();
    let mut buffer = vec![0; DATAGRAM];
    while rtc.is_alive() && !stop.load(Ordering::Relaxed) {
        loop {
            match outgoing.try_recv() {
                Ok(media) => clock.write(rtc, media),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        let deadline = match rtc.poll_output()? {
            Output::Timeout(deadline) => deadline,
            Output::Transmit(transmit) => {
                socket.send_to(&transmit.contents, transmit.destination)?;
                continue;
            }
            Output::Event(event) => {
                if let Event::MediaAdded(added) = &event {
                    clock.added(added.kind, added.mid);
                }
                if forward(event, events).is_none() {
                    return Ok(());
                }
                continue;
            }
        };
        let wait = deadline.saturating_duration_since(Instant::now()).min(TICK);
        if wait.is_zero() {
            rtc.handle_input(Input::Timeout(Instant::now()))?;
            continue;
        }
        socket.set_read_timeout(Some(wait))?;
        match socket.recv_from(&mut buffer) {
            Ok((size, source)) => {
                let Ok(contents) = buffer[..size].try_into() else {
                    continue;
                };
                let receive = Receive {
                    proto: Protocol::Udp,
                    source,
                    destination: socket.local_addr()?,
                    contents,
                };
                rtc.handle_input(Input::Receive(Instant::now(), receive))?;
            }
            Err(_) => rtc.handle_input(Input::Timeout(Instant::now()))?,
        }
    }
    Ok(())
}

/// `None` when the session ended.
fn forward(event: Event, events: &Sender<PeerEvent>) -> Option<()> {
    let message = match event {
        Event::IceConnectionStateChange(IceConnectionState::Disconnected) => return None,
        Event::Connected => PeerEvent::Connected,
        Event::MediaData(data) => match data.params.spec().codec {
            Codec::Opus => PeerEvent::Audio(data.data.to_vec()),
            Codec::Vp8 => video(VideoCodec::Vp8, data.data.to_vec()),
            Codec::Vp9 => video(VideoCodec::Vp9, data.data.to_vec()),
            Codec::H264 => video(VideoCodec::H264, data.data.to_vec()),
            _ => return Some(()),
        },
        _ => return Some(()),
    };
    events.send(message).ok()
}

fn video(codec: VideoCodec, data: Vec<u8>) -> PeerEvent {
    PeerEvent::Video { codec, data }
}

/// RTP timestamps for what the studio sends, advanced by each packet's duration.
#[derive(Debug, Default)]
struct MediaClock {
    audio: u64,
    video: u64,
    audio_mid: Option<Mid>,
    video_mid: Option<Mid>,
}

impl MediaClock {
    fn added(&mut self, kind: MediaKind, mid: Mid) {
        if kind == MediaKind::Audio {
            self.audio_mid = Some(mid);
        } else {
            self.video_mid = Some(mid);
        }
    }

    fn write(&mut self, rtc: &mut Rtc, media: Outgoing) {
        let (kind, codec, frequency, data, duration) = match media {
            Outgoing::Audio { data, duration } => (
                MediaKind::Audio,
                Codec::Opus,
                Frequency::FORTY_EIGHT_KHZ,
                data,
                duration,
            ),
            Outgoing::Video { data, duration } => (
                MediaKind::Video,
                Codec::Vp8,
                Frequency::NINETY_KHZ,
                data,
                duration,
            ),
        };
        let (elapsed, mid) = if kind == MediaKind::Audio {
            (&mut self.audio, self.audio_mid)
        } else {
            (&mut self.video, self.video_mid)
        };
        let time = MediaTime::new(*elapsed, frequency);
        let ticks = duration.as_micros() * u128::from(frequency.get())
            / u128::from(MICROS_PER_SECOND.cast_unsigned());
        *elapsed += u64::try_from(ticks).unwrap_or(u64::MAX);
        let Some(mid) = mid else { return };
        let Some(writer) = rtc.writer(mid) else {
            return;
        };
        let Some(pt) = writer
            .payload_params()
            .find(|p| p.spec().codec == codec)
            .map(str0m::format::PayloadParams::pt)
        else {
            return;
        };
        let _ = writer.write(pt, Instant::now(), time, data);
    }
}
