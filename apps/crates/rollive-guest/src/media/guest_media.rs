use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use rollive_media::Frame;
use rollive_media::units::{AUDIO_RATE, STEREO};
use str0m::RtcError;
use uuid::Uuid;

use super::decoder::{AudioDecoder, VideoDecoder};
use super::encoder::{FeedEncoder, OpusEncoder};
use super::outgoing::Outgoing;
use super::peer::Peer;
use super::peer_event::{PeerEvent, VideoCodec};

const POLL: Duration = Duration::from_millis(5);
/// Older audio is dropped if nobody drains it.
const MAX_AUDIO_SECONDS: usize = 2;
const MAX_AUDIO: usize = AUDIO_RATE as usize * STEREO * MAX_AUDIO_SECONDS;

#[derive(Debug, Default)]
struct Latest {
    frames: HashMap<Uuid, Frame>,
    audio: HashMap<Uuid, Vec<f32>>,
    connected: HashMap<Uuid, bool>,
}

enum Command {
    Add(Uuid, Peer),
    Drop(Uuid),
    Send(Uuid, Outgoing),
    Mix(Uuid, Vec<f32>),
    Feed(Uuid, Arc<Frame>),
}

/// Every guest's decoded media. Decoders own scalers, which are not `Send`, so all decoding
/// happens on one thread; other threads only read the latest results.
#[derive(Debug, Clone)]
pub struct GuestMedia {
    commands: Sender<Command>,
    latest: Arc<Mutex<Latest>>,
}

impl std::fmt::Debug for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Command")
    }
}

impl Default for GuestMedia {
    fn default() -> Self {
        Self::start()
    }
}

impl GuestMedia {
    pub fn start() -> Self {
        let (commands, inbox) = mpsc::channel();
        let latest = Arc::new(Mutex::new(Latest::default()));
        let shared = Arc::clone(&latest);
        thread::spawn(move || run(&inbox, &shared));
        Self { commands, latest }
    }

    /// Answers `offer` and starts receiving the guest's media.
    pub fn connect(&self, guest: Uuid, offer: &str, host: IpAddr) -> Result<String, RtcError> {
        let (answer, peer) = Peer::answer(offer, host)?;
        let _ = self.commands.send(Command::Add(guest, peer));
        Ok(answer)
    }

    pub fn disconnect(&self, guest: Uuid) {
        let _ = self.commands.send(Command::Drop(guest));
    }

    pub fn send(&self, guest: Uuid, media: Outgoing) {
        let _ = self.commands.send(Command::Send(guest, media));
    }

    /// Audio the guest should hear (the program without their own voice).
    pub fn mix_minus(&self, guest: Uuid, samples: Vec<f32>) {
        let _ = self.commands.send(Command::Mix(guest, samples));
    }

    /// The program picture the guest sees when their return feed is on.
    pub fn return_feed(&self, guest: Uuid, program: Arc<Frame>) {
        let _ = self.commands.send(Command::Feed(guest, program));
    }

    pub fn frame(&self, guest: Uuid) -> Option<Frame> {
        self.lock().frames.get(&guest).cloned()
    }

    pub fn take_audio(&self, guest: Uuid) -> Vec<f32> {
        self.lock().audio.remove(&guest).unwrap_or_default()
    }

    pub fn is_connected(&self, guest: Uuid) -> bool {
        self.lock().connected.get(&guest).copied().unwrap_or(false)
    }

    pub fn guests(&self) -> Vec<Uuid> {
        self.lock().connected.keys().copied().collect()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Latest> {
        self.latest.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Session {
    peer: Peer,
    video: Option<(VideoCodec, VideoDecoder)>,
    audio: Option<AudioDecoder>,
    mix: Option<OpusEncoder>,
    feed: Option<FeedEncoder>,
}

impl Session {
    fn send_mix(&mut self, samples: &[f32]) {
        if self.mix.is_none() {
            self.mix = OpusEncoder::new().ok();
        }
        let Some(encoder) = self.mix.as_mut() else {
            return;
        };
        for (data, duration) in encoder.encode(samples) {
            self.peer.send(Outgoing::Audio { data, duration });
        }
    }

    fn send_feed(&mut self, program: &Frame) {
        if self.feed.is_none() {
            self.feed = FeedEncoder::new().ok();
        }
        let Some(encoder) = self.feed.as_mut() else {
            return;
        };
        for (data, duration) in encoder.encode(program) {
            self.peer.send(Outgoing::Video { data, duration });
        }
    }
}

fn run(inbox: &Receiver<Command>, latest: &Mutex<Latest>) {
    let mut sessions: HashMap<Uuid, Session> = HashMap::new();
    loop {
        // Only the newest program picture per guest is worth encoding; older ones are stale.
        let mut feeds: HashMap<Uuid, Arc<Frame>> = HashMap::new();
        for command in inbox.try_iter() {
            match command {
                Command::Add(id, peer) => {
                    let session = Session {
                        peer,
                        video: None,
                        audio: AudioDecoder::new().ok(),
                        mix: None,
                        feed: None,
                    };
                    sessions.insert(id, session);
                    lock(latest).connected.insert(id, false);
                }
                Command::Drop(id) => forget(&mut sessions, latest, id),
                Command::Send(id, media) => {
                    if let Some(session) = sessions.get(&id) {
                        session.peer.send(media);
                    }
                }
                Command::Mix(id, samples) => {
                    if let Some(session) = sessions.get_mut(&id) {
                        session.send_mix(&samples);
                    }
                }
                Command::Feed(id, program) => {
                    feeds.insert(id, program);
                }
            }
        }
        for (id, program) in feeds {
            if let Some(session) = sessions.get_mut(&id) {
                session.send_feed(&program);
            }
        }
        let mut closed = Vec::new();
        for (id, session) in &mut sessions {
            for event in session.peer.events() {
                match event {
                    PeerEvent::Connected => {
                        lock(latest).connected.insert(*id, true);
                    }
                    PeerEvent::Video { codec, data } => {
                        if let Some(frame) = decode_video(session, codec, &data) {
                            lock(latest).frames.insert(*id, frame);
                        }
                    }
                    PeerEvent::Audio(data) => {
                        let samples = session.audio.as_mut().map(|d| d.decode(&data));
                        let mut latest = lock(latest);
                        let queue = latest.audio.entry(*id).or_default();
                        queue.extend(samples.unwrap_or_default());
                        let excess = queue.len().saturating_sub(MAX_AUDIO);
                        queue.drain(..excess);
                    }
                    PeerEvent::Closed => closed.push(*id),
                }
            }
        }
        for id in closed {
            forget(&mut sessions, latest, id);
        }
        thread::sleep(POLL);
    }
}

fn decode_video(session: &mut Session, codec: VideoCodec, data: &[u8]) -> Option<Frame> {
    if session
        .video
        .as_ref()
        .is_none_or(|(current, _)| *current != codec)
    {
        session.video = VideoDecoder::new(codec)
            .ok()
            .map(|decoder| (codec, decoder));
    }
    session.video.as_mut()?.1.decode(data)
}

fn forget(sessions: &mut HashMap<Uuid, Session>, latest: &Mutex<Latest>, id: Uuid) {
    sessions.remove(&id);
    let mut latest = lock(latest);
    latest.frames.remove(&id);
    latest.audio.remove(&id);
    latest.connected.remove(&id);
}

fn lock(latest: &Mutex<Latest>) -> std::sync::MutexGuard<'_, Latest> {
    latest.lock().unwrap_or_else(PoisonError::into_inner)
}
