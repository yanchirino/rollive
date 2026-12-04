use std::time::Instant;

use rollive_scene::MediaState;

/// The one position a media source plays at, shared by its video and its audio. It runs at
/// wall-clock pace; the playback speed is already in the decoded timestamps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackClock {
    state: MediaState,
    anchor: Instant,
    anchor_ms: u64,
}

impl PlaybackClock {
    /// A stopped clock at the start.
    pub fn new(now: Instant) -> Self {
        Self {
            state: MediaState::Stopped,
            anchor: now,
            anchor_ms: 0,
        }
    }

    pub fn state(&self) -> MediaState {
        self.state
    }

    /// Milliseconds since the start of the timeline at `now`.
    pub fn position(&self, now: Instant) -> u64 {
        if self.state != MediaState::Playing {
            return self.anchor_ms;
        }
        let elapsed = now.saturating_duration_since(self.anchor).as_millis();
        self.anchor_ms
            .saturating_add(u64::try_from(elapsed).unwrap_or(u64::MAX))
    }

    pub fn play(&mut self, now: Instant) {
        if self.state != MediaState::Playing {
            self.anchor = now;
            self.state = MediaState::Playing;
        }
    }

    pub fn pause(&mut self, now: Instant) {
        if self.state == MediaState::Playing {
            self.anchor_ms = self.position(now);
            self.anchor = now;
            self.state = MediaState::Paused;
        }
    }

    /// Moves to `ms`, keeping whether it plays.
    pub fn seek(&mut self, ms: u64, now: Instant) {
        self.anchor_ms = ms;
        self.anchor = now;
    }

    /// Holds still at `ms`, paused.
    pub fn pause_at(&mut self, ms: u64, now: Instant) {
        self.seek(ms, now);
        self.state = MediaState::Paused;
    }

    pub fn restart(&mut self, now: Instant) {
        self.seek(0, now);
        self.state = MediaState::Playing;
    }

    pub fn stop(&mut self, now: Instant) {
        self.seek(0, now);
        self.state = MediaState::Stopped;
    }

    /// Freezes at `ms`, the end of the media.
    pub fn end(&mut self, ms: u64, now: Instant) {
        self.seek(ms, now);
        self.state = MediaState::Ended;
    }

    pub fn fail(&mut self, now: Instant) {
        self.seek(0, now);
        self.state = MediaState::Error;
    }
}
