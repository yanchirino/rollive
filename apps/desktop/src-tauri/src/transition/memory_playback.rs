use std::sync::Arc;
use std::time::Instant;

use rollive_media::units::{AUDIO_RATE, STEREO};

use super::preloaded_clip::PreloadedClip;
use crate::media::MediaFrame;

const NS_PER_MS: u128 = 1_000_000;
const NS_PER_SECOND: u128 = 1_000_000_000;

/// Plays a clip held in memory from `started`, without touching the disk.
#[derive(Debug)]
pub struct MemoryPlayback {
    clip: Arc<PreloadedClip>,
    started: Instant,
    shown: Option<usize>,
    audio_cursor: usize,
}

impl MemoryPlayback {
    pub fn new(clip: Arc<PreloadedClip>, started: Instant) -> Self {
        Self {
            clip,
            started,
            shown: None,
            audio_cursor: 0,
        }
    }

    /// The picture due at `now`, when it differs from the one shown.
    pub fn video(&mut self, now: Instant) -> Option<MediaFrame> {
        let position = now.saturating_duration_since(self.started).as_nanos() / NS_PER_MS;
        let position = u64::try_from(position).unwrap_or(u64::MAX);
        let due = self.clip.frames.partition_point(|(at, _)| *at <= position);
        let index = due.checked_sub(1)?;
        if self.shown == Some(index) {
            return None;
        }
        self.shown = Some(index);
        Some(MediaFrame::Show(self.clip.frames[index].1.clone()))
    }

    /// The sound played since the last call.
    pub fn audio(&mut self, now: Instant) -> Vec<f32> {
        let elapsed = now.saturating_duration_since(self.started).as_nanos();
        let frames = elapsed * u128::from(AUDIO_RATE) / NS_PER_SECOND;
        let target = usize::try_from(frames)
            .unwrap_or(usize::MAX)
            .saturating_mul(STEREO)
            .min(self.clip.audio.len());
        let from = self.audio_cursor.min(target);
        self.audio_cursor = target;
        self.clip.audio[from..target].to_vec()
    }
}
