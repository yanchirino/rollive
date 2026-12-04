use std::time::Instant;

use super::memory_playback::MemoryPlayback;
use crate::media::{MediaFrame, MediaPlayer};

/// Where a playing stinger file comes from: decoded as it plays, or from memory.
#[derive(Debug)]
pub enum ClipSource {
    Streamed(MediaPlayer),
    Memory(MemoryPlayback),
}

impl ClipSource {
    pub fn play(&mut self, now: Instant) {
        if let Self::Streamed(player) = self {
            player.set_active(true, now);
        }
    }

    pub fn video(&mut self, now: Instant) -> Option<MediaFrame> {
        match self {
            Self::Streamed(player) => {
                player.tick(now);
                player.video(now)
            }
            Self::Memory(playback) => playback.video(now),
        }
    }

    pub fn audio(&mut self, now: Instant) -> Vec<f32> {
        match self {
            Self::Streamed(player) => player.audio(now),
            Self::Memory(playback) => playback.audio(now),
        }
    }
}
