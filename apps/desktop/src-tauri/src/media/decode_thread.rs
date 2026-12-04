use crate::shared::lock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use rollive_content::{Decoded, MediaDecoder};
use rollive_media::units::{STEREO, frames_to_ms};
use rollive_scene::{MediaInput, MediaSettings};

use super::audio_placement::audio_start;
use super::control::Control;
use super::media_feed::{FeedState, MediaFeed};

const AHEAD_MS: u64 = 250;
/// Caps decoded pictures held at once, whatever the audio needs.
const MAX_VIDEO_FRAMES: usize = 12;
const IDLE: Duration = Duration::from_millis(10);

/// One media input decoded on its own thread into a shared feed. Dropping it stops the thread.
#[derive(Debug)]
pub struct DecodeThread {
    feed: Arc<Mutex<MediaFeed>>,
    controls: Sender<Control>,
    stop: Arc<AtomicBool>,
}

impl DecodeThread {
    pub fn spawn(settings: MediaSettings) -> Self {
        let feed = Arc::new(Mutex::new(MediaFeed::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let (controls, received) = mpsc::channel();
        let (shared, stopped) = (feed.clone(), stop.clone());
        thread::spawn(move || run(&settings, &shared, &received, &stopped));
        Self {
            feed,
            controls,
            stop,
        }
    }

    pub fn feed(&self) -> MutexGuard<'_, MediaFeed> {
        lock(&self.feed)
    }

    /// Drops what was decoded and continues decoding from `ms`.
    pub fn seek(&self, ms: u64) {
        let generation = {
            let mut feed = self.feed();
            feed.generation += 1;
            feed.video.clear();
            feed.audio.clear();
            feed.end_ms = None;
            feed.played_ms = ms;
            feed.generation
        };
        let _ = self.controls.send(Control::Seek { ms, generation });
    }

    pub fn set_looped(&self, looped: bool) {
        let _ = self.controls.send(Control::SetLooped(looped));
    }
}

impl Drop for DecodeThread {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Where decoding stands within one open input.
struct Session {
    decoder: MediaDecoder,
    generation: u64,
    offset_ms: u64,
    next_audio: Option<u64>,
    last_video: Option<u64>,
    last_end_ms: u64,
    ended: bool,
}

fn run(
    settings: &MediaSettings,
    feed: &Mutex<MediaFeed>,
    controls: &Receiver<Control>,
    stop: &Arc<AtomicBool>,
) {
    let mut looped = settings.effective_looped();
    let reconnect = match &settings.input {
        MediaInput::Network {
            reconnect_delay_sec,
            ..
        } => Some(Duration::from_secs(u64::from(*reconnect_delay_sec))),
        MediaInput::LocalFile { .. } => None,
    };
    while !stop.load(Ordering::Relaxed) {
        let Ok(decoder) = MediaDecoder::open(settings, stop.clone()) else {
            lock(feed).state = FeedState::Failed;
            let Some(delay) = reconnect else {
                // A broken local file stays broken until its settings change.
                while controls.recv().is_ok() {}
                return;
            };
            if !wait(controls, delay, &mut looped) {
                return;
            }
            continue;
        };
        let generation = {
            let mut shared = lock(feed);
            shared.state = FeedState::Open {
                duration_ms: decoder.duration_ms(),
                has_video: decoder.has_video(),
                has_audio: decoder.has_audio(),
                seekable: decoder.is_seekable(),
            };
            shared.connection += 1;
            shared.end_ms = None;
            shared.generation
        };
        let mut session = Session {
            decoder,
            generation,
            offset_ms: 0,
            next_audio: None,
            last_video: None,
            last_end_ms: 0,
            ended: false,
        };
        if !session.play(feed, controls, stop, &mut looped, reconnect.is_some()) {
            return;
        }
        let Some(delay) = reconnect else {
            return;
        };
        if !wait(controls, delay, &mut looped) {
            return;
        }
    }
}

/// Waits `delay` while still taking controls; `false` once the playing side is gone.
fn wait(controls: &Receiver<Control>, delay: Duration, looped: &mut bool) -> bool {
    let until = Instant::now() + delay;
    loop {
        match controls.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(Control::SetLooped(value)) => *looped = value,
            Ok(Control::Seek { .. }) => {}
            Err(RecvTimeoutError::Timeout) => return true,
            Err(RecvTimeoutError::Disconnected) => return false,
        }
    }
}

impl Session {
    /// Decodes until a network input ends (`true`, to reconnect) or the thread must stop.
    fn play(
        &mut self,
        feed: &Mutex<MediaFeed>,
        controls: &Receiver<Control>,
        stop: &AtomicBool,
        looped: &mut bool,
        network: bool,
    ) -> bool {
        loop {
            if stop.load(Ordering::Relaxed) {
                return false;
            }
            let control = if self.ended || full(&lock(feed)) {
                match controls.recv_timeout(IDLE) {
                    Ok(control) => Some(control),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return false,
                }
            } else {
                match controls.try_recv() {
                    Ok(control) => Some(control),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => return false,
                }
            };
            match control {
                Some(Control::Seek { ms, generation }) => self.seek(ms, generation),
                Some(Control::SetLooped(value)) => *looped = value,
                None if self.ended => {}
                None if full(&lock(feed)) => {}
                None => match self.decoder.next_step() {
                    Some(decoded) => self.push(decoded, feed),
                    None if *looped && !network => self.wrap(feed),
                    None => {
                        self.ended = true;
                        lock(feed).end_ms = Some(self.last_end_ms);
                        if network {
                            return true;
                        }
                    }
                },
            }
        }
    }

    fn seek(&mut self, ms: u64, generation: u64) {
        let _ = self.decoder.seek(ms);
        self.generation = generation;
        self.offset_ms = 0;
        self.next_audio = None;
        self.last_video = None;
        self.last_end_ms = ms;
        self.ended = false;
    }

    /// Starts the file over, carrying the timeline on by one loop.
    fn wrap(&mut self, feed: &Mutex<MediaFeed>) {
        let length = self
            .decoder
            .duration_ms()
            .unwrap_or(self.last_end_ms.saturating_sub(self.offset_ms))
            .max(1);
        if self.decoder.seek(0).is_err() {
            self.ended = true;
            lock(feed).end_ms = Some(self.last_end_ms);
            return;
        }
        self.offset_ms += length;
        self.last_video = None;
        lock(feed).loop_ms = Some(length);
    }

    fn push(&mut self, step: Decoded, feed: &Mutex<MediaFeed>) {
        let mut shared = lock(feed);
        if shared.generation != self.generation {
            return;
        }
        match step {
            Decoded::Video { at_ms, frame } => {
                let at = self.offset_ms + u64::try_from(at_ms).unwrap_or(0);
                let interval = self.last_video.map_or(0, |last| at.saturating_sub(last));
                self.last_video = Some(at);
                self.last_end_ms = self.last_end_ms.max(at + interval);
                shared.video.push_back((at, frame));
            }
            Decoded::Audio { at_ms, samples } => {
                let at = self.offset_ms + u64::try_from(at_ms).unwrap_or(0);
                let start = audio_start(at, self.next_audio);
                let end = start + (samples.len() / STEREO) as u64;
                self.next_audio = Some(end);
                self.last_end_ms = self.last_end_ms.max(frames_to_ms(end));
                shared.audio.push_back((start, samples));
            }
        }
    }
}

/// Every stream it holds is far enough ahead of playback, or pictures still to come hit their
/// cap. Pictures already due stay for consumers that show the source delayed.
fn full(feed: &MediaFeed) -> bool {
    let upcoming = feed
        .video
        .iter()
        .rev()
        .take_while(|(at, _)| *at > feed.played_ms)
        .count();
    if upcoming >= MAX_VIDEO_FRAMES {
        return true;
    }
    let FeedState::Open {
        has_video,
        has_audio,
        ..
    } = feed.state
    else {
        return false;
    };
    let wanted = feed.played_ms + AHEAD_MS;
    let video_ahead = feed.video.back().is_some_and(|(at, _)| *at > wanted);
    let audio_ahead = feed.audio.back().is_some_and(|(start, samples)| {
        frames_to_ms(start + (samples.len() / STEREO) as u64) > wanted
    });
    (!has_video || video_ahead) && (!has_audio || audio_ahead)
}
