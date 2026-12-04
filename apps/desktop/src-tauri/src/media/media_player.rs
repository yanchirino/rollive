use std::time::Instant;

use rollive_media::units::{STEREO, ms_to_frames};
use rollive_scene::{MediaCommand, MediaInput, MediaSettings, MediaState, MediaStatus, SourceId};

use super::decode_thread::DecodeThread;
use super::media_feed::FeedState;
use super::media_frame::MediaFrame;
use super::playback_clock::PlaybackClock;

/// One media source: a decode thread feeding pictures and sound that both play at the position
/// of one clock. It is active while on air.
#[derive(Debug)]
pub struct MediaPlayer {
    settings: MediaSettings,
    clock: PlaybackClock,
    thread: Option<DecodeThread>,
    active: bool,
    shown: bool,
    clear_pending: bool,
    audio_cursor: u64,
    connection: u64,
}

impl MediaPlayer {
    /// Opens the input unless it waits to be active, and plays it when it is active or does not
    /// restart on activation.
    pub fn new(settings: MediaSettings, active: bool, now: Instant) -> Self {
        let mut player = Self {
            settings,
            clock: PlaybackClock::new(now),
            thread: None,
            active,
            shown: false,
            clear_pending: false,
            audio_cursor: 0,
            connection: 0,
        };
        if !player.settings.close_when_inactive || active {
            player.open(now);
        }
        if !player.settings.restart_on_activate || active {
            player.start(now);
        }
        player
    }

    pub fn settings(&self) -> &MediaSettings {
        &self.settings
    }

    /// Whether moving to `next` needs the input opened again rather than adjusted in place.
    pub fn reopens_for(&self, next: &MediaSettings) -> bool {
        let adjustable = MediaSettings {
            looped: next.looped,
            restart_on_activate: next.restart_on_activate,
            clear_on_media_end: next.clear_on_media_end,
            close_when_inactive: next.close_when_inactive,
            ..self.settings.clone()
        };
        adjustable != *next
    }

    /// Takes settings that keep the input open.
    pub fn adjust(&mut self, next: MediaSettings, now: Instant) {
        let restart_looping = self.active
            && next.effective_looped()
            && !self.settings.effective_looped()
            && self.clock.state() == MediaState::Ended;
        if let Some(thread) = &self.thread {
            thread.set_looped(next.effective_looped());
        }
        self.settings = next;
        if restart_looping {
            self.start(now);
        }
    }

    pub fn set_active(&mut self, active: bool, now: Instant) {
        if active == self.active {
            return;
        }
        self.active = active;
        if active {
            if self.settings.restart_on_activate {
                self.start(now);
            } else {
                self.open(now);
            }
            return;
        }
        if self.settings.restart_on_activate && self.thread.is_some() {
            self.clock.stop(now);
            self.rewind();
            if self.settings.clear_on_media_end {
                self.clear_pending = true;
            }
        }
        self.close_if_idle();
    }

    pub fn command(&mut self, command: MediaCommand, now: Instant) {
        match (command, self.clock.state()) {
            (MediaCommand::Play | MediaCommand::PlayPause, MediaState::Paused) => {
                self.clock.play(now);
            }
            (MediaCommand::Pause | MediaCommand::PlayPause, MediaState::Playing) => {
                self.clock.pause(now);
            }
            (
                MediaCommand::Play | MediaCommand::PlayPause,
                MediaState::Stopped | MediaState::Ended | MediaState::Error,
            )
            | (MediaCommand::Restart, _) => self.start(now),
            (MediaCommand::Stop, _) => {
                self.clock.stop(now);
                self.rewind();
                self.clear_pending = true;
                self.close_if_idle();
            }
            (MediaCommand::Seek { ms }, _) => self.seek(ms, now),
            _ => {}
        }
    }

    /// Follows the decode thread: failures, reconnections and the end of the media.
    pub fn tick(&mut self, now: Instant) {
        let position = self.clock.position(now);
        let Some(thread) = &self.thread else {
            return;
        };
        let (state, connection, end) = {
            let mut feed = thread.feed();
            feed.played_ms = position;
            (feed.state, feed.connection, feed.end_ms)
        };
        let playing = self.clock.state() == MediaState::Playing;
        if state == FeedState::Failed && playing {
            self.clock.fail(now);
        }
        if connection > self.connection {
            let reconnected = self.connection > 0;
            self.connection = connection;
            if reconnected && matches!(self.clock.state(), MediaState::Ended | MediaState::Error) {
                self.clock.restart(now);
                self.audio_cursor = 0;
            } else if state != FeedState::Failed && self.clock.state() == MediaState::Error {
                self.clock.restart(now);
            }
        }
        if let Some(end) = end
            && playing
            && position >= end
        {
            self.clock.end(end, now);
            if self.settings.clear_on_media_end {
                self.clear_pending = true;
            }
            self.close_if_idle();
        }
    }

    /// The picture change due at `at`, which trails the clock by the source's async delay.
    pub fn video(&mut self, at: Instant) -> Option<MediaFrame> {
        if self.clear_pending {
            self.clear_pending = false;
            if self.shown {
                self.shown = false;
                return Some(MediaFrame::Clear);
            }
        }
        let showing = match self.clock.state() {
            MediaState::Playing | MediaState::Paused => true,
            MediaState::Ended => !self.settings.clear_on_media_end,
            MediaState::Stopped | MediaState::Error => false,
        };
        if !showing {
            return None;
        }
        let position = self.clock.position(at);
        let mut feed = self.thread.as_ref()?.feed();
        let mut chosen = None;
        while feed.video.front().is_some_and(|(ts, _)| *ts <= position) {
            chosen = feed.video.pop_front();
        }
        let (_, frame) = chosen?;
        self.shown = true;
        Some(MediaFrame::Show(frame))
    }

    /// Interleaved stereo at the delivery rate that played since the last call; empty when
    /// nothing plays.
    pub fn audio(&mut self, now: Instant) -> Vec<f32> {
        if self.clock.state() != MediaState::Playing {
            return Vec::new();
        }
        let target = ms_to_frames(self.clock.position(now));
        let Some(thread) = &self.thread else {
            return Vec::new();
        };
        let mut feed = thread.feed();
        let mut out = Vec::new();
        self.audio_cursor = self.audio_cursor.min(target);
        while let Some((start, samples)) = feed.audio.front() {
            let frames = (samples.len() / STEREO) as u64;
            let end = start + frames;
            if end <= self.audio_cursor {
                feed.audio.pop_front();
                continue;
            }
            if *start >= target {
                break;
            }
            let from = self.audio_cursor.max(*start);
            out.resize(out.len() + frames_to_samples(from - self.audio_cursor), 0.0);
            let until = end.min(target);
            let slice = frames_to_samples(from - start)..frames_to_samples(until - start);
            out.extend_from_slice(&samples[slice]);
            self.audio_cursor = until;
            if until == end {
                feed.audio.pop_front();
            } else {
                break;
            }
        }
        self.audio_cursor = target;
        out
    }

    pub fn status(&self, source: SourceId, now: Instant) -> MediaStatus {
        let (duration_ms, loop_ms) = self.thread.as_ref().map_or((None, None), |thread| {
            let feed = thread.feed();
            let duration = match feed.state {
                FeedState::Open { duration_ms, .. } => duration_ms,
                FeedState::Opening | FeedState::Failed => None,
            };
            (duration, feed.loop_ms)
        });
        let position = self.clock.position(now);
        let position = loop_ms.map_or(position, |length| position % length);
        MediaStatus {
            source,
            state: self.clock.state(),
            position_ms: duration_ms.map_or(position, |d| position.min(d)),
            duration_ms,
            slide: None,
        }
    }

    fn open(&mut self, now: Instant) {
        if self.thread.is_none() {
            let thread = DecodeThread::spawn(self.settings.clone());
            let position = self.clock.position(now);
            if position > 0 && self.settings.input.is_local() {
                thread.seek(position);
            }
            self.thread = Some(thread);
            self.connection = 0;
        }
    }

    /// Plays from the start; a live input that cannot rewind carries on where it is.
    fn start(&mut self, now: Instant) {
        self.open(now);
        if self.seekable() {
            self.rewind();
            self.clock.restart(now);
            self.audio_cursor = 0;
        } else {
            self.clock.play(now);
        }
    }

    fn seek(&mut self, ms: u64, now: Instant) {
        if !self.seekable() {
            return;
        }
        let Some(thread) = &self.thread else {
            return;
        };
        thread.seek(ms);
        if self.clock.state() == MediaState::Ended {
            self.clock.pause_at(ms, now);
        } else {
            self.clock.seek(ms, now);
        }
        self.audio_cursor = ms_to_frames(ms);
    }

    fn rewind(&self) {
        if self.seekable()
            && let Some(thread) = &self.thread
        {
            thread.seek(0);
        }
    }

    fn seekable(&self) -> bool {
        match &self.settings.input {
            MediaInput::LocalFile { .. } => true,
            MediaInput::Network { seekable, .. } => *seekable,
        }
    }

    fn close_if_idle(&mut self) {
        if self.settings.close_when_inactive
            && !self.active
            && self.clock.state() != MediaState::Playing
        {
            self.thread = None;
        }
    }
}

fn frames_to_samples(frames: u64) -> usize {
    usize::try_from(frames).unwrap_or(usize::MAX) * STEREO
}
