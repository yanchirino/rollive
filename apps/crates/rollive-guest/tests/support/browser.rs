use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

use str0m::change::{SdpAnswer, SdpPendingOffer};
use str0m::format::{Codec, PayloadParams};
use str0m::media::{Direction, Frequency, MediaKind, MediaTime, Mid};
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, Input, Output, Rtc, RtcConfig};

pub const LOOPBACK: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
const LIMIT: Duration = Duration::from_secs(30);
/// One media packet per side per turn, at the real 20 ms audio cadence: writing one on every
/// loop pass floods both peers faster than they read, starving them on slow runners.
const TURN: Duration = Duration::from_millis(20);

/// Plays the guest browser: offers audio and video, streams packets and records what returns.
pub struct Browser {
    rtc: Rtc,
    socket: UdpSocket,
    audio: Mid,
    video: Mid,
    pending: Option<SdpPendingOffer>,
}

impl Browser {
    pub fn offer() -> (String, Self) {
        let socket = UdpSocket::bind((LOOPBACK, 0)).unwrap();
        let mut rtc = RtcConfig::new().build(Instant::now());
        rtc.add_local_candidate(Candidate::host(socket.local_addr().unwrap(), "udp").unwrap());
        let mut change = rtc.sdp_api();
        let audio = change.add_media(MediaKind::Audio, Direction::SendRecv, None, None, None);
        let video = change.add_media(MediaKind::Video, Direction::SendRecv, None, None, None);
        let (offer, pending) = change.apply().unwrap();
        let browser = Self {
            rtc,
            socket,
            audio,
            video,
            pending: Some(pending),
        };
        (offer.to_sdp_string(), browser)
    }

    pub fn accept(&mut self, answer: &str) {
        let answer = SdpAnswer::from_sdp_string(answer).unwrap();
        let pending = self.pending.take().unwrap();
        self.rtc.sdp_api().accept_answer(pending, answer).unwrap();
    }

    fn write(&mut self, mid: Mid, codec: Codec, frequency: Frequency, data: &[u8], tick: u64) {
        let Some(writer) = self.rtc.writer(mid) else {
            return;
        };
        let Some(pt) = writer
            .payload_params()
            .find(|p| p.spec().codec == codec)
            .map(PayloadParams::pt)
        else {
            return;
        };
        let _ = writer.write(
            pt,
            Instant::now(),
            MediaTime::new(tick, frequency),
            data.to_vec(),
        );
    }

    fn write_turn(&mut self, turn: u64, video: &[Vec<u8>], audio: &[Vec<u8>]) {
        let index = usize::try_from(turn).unwrap();
        let (a, v) = (self.audio, self.video);
        if let Some(packet) = audio.get(index % audio.len().max(1)) {
            self.write(
                a,
                Codec::Opus,
                Frequency::FORTY_EIGHT_KHZ,
                packet,
                turn * 960,
            );
        }
        if let Some(packet) = video.get(index % video.len().max(1)) {
            self.write(v, Codec::Vp8, Frequency::NINETY_KHZ, packet, turn * 3000);
        }
    }

    /// Streams `video` and `audio` packets once connected, calling `tick` every turn, until
    /// `done` holds for the codecs received back or time runs out.
    pub fn pump(
        &mut self,
        video: &[Vec<u8>],
        audio: &[Vec<u8>],
        mut tick: impl FnMut(bool),
        done: impl Fn(&[Codec]) -> bool,
    ) -> Vec<Codec> {
        let mut received = Vec::new();
        let (mut connected, mut turn, mut buffer) = (false, 0_u64, vec![0; 2000]);
        let start = Instant::now();
        let mut next_turn = start;
        while start.elapsed() < LIMIT && !done(&received) {
            if Instant::now() >= next_turn {
                next_turn = Instant::now() + TURN;
                tick(connected);
                if connected {
                    turn += 1;
                    self.write_turn(turn, video, audio);
                }
            }
            let deadline = match self.rtc.poll_output().unwrap() {
                Output::Timeout(deadline) => deadline,
                Output::Transmit(t) => {
                    self.socket.send_to(&t.contents, t.destination).unwrap();
                    continue;
                }
                Output::Event(Event::Connected) => {
                    connected = true;
                    continue;
                }
                Output::Event(Event::MediaData(data)) => {
                    received.push(data.params.spec().codec);
                    continue;
                }
                Output::Event(_) => continue,
            };
            let wait = deadline.saturating_duration_since(Instant::now());
            let wait = wait.clamp(Duration::from_millis(1), Duration::from_millis(20));
            self.socket.set_read_timeout(Some(wait)).unwrap();
            if let Ok((size, source)) = self.socket.recv_from(&mut buffer) {
                let contents = buffer[..size].try_into().unwrap();
                let destination = self.socket.local_addr().unwrap();
                let receive = Receive {
                    proto: Protocol::Udp,
                    source,
                    destination,
                    contents,
                };
                self.rtc
                    .handle_input(Input::Receive(Instant::now(), receive))
                    .unwrap();
            } else {
                self.rtc
                    .handle_input(Input::Timeout(Instant::now()))
                    .unwrap();
            }
        }
        received
    }
}
