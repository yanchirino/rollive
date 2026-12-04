use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rollive_content::{Decoded, MediaDecoder};
use rollive_media::Frame;
use rollive_media::units::STEREO;
use rollive_scene::MediaSettings;

use crate::media::audio_start;

/// Decoded pictures and sound held by one preloaded stinger, clip and matte together; a clip
/// that would need more streams from disk instead.
pub const PRELOAD_BUDGET_BYTES: usize = 1 << 30;

/// A whole media file decoded into memory: every picture with the millisecond it shows at, and
/// its sound as one interleaved stereo run at the delivery rate from the start.
#[derive(Debug, Default, PartialEq)]
pub struct PreloadedClip {
    pub frames: Vec<(u64, Frame)>,
    pub audio: Vec<f32>,
}

impl PreloadedClip {
    /// Decodes `path` while it fits in `budget` bytes; `None` when it does not, cannot be read or
    /// `stop` is raised.
    pub fn decode(settings: &MediaSettings, budget: usize, stop: &AtomicBool) -> Option<Self> {
        let mut decoder = MediaDecoder::open(settings, Arc::new(AtomicBool::new(false))).ok()?;
        let mut clip = Self::default();
        while let Some(step) = decoder.next_step() {
            if stop.load(Ordering::Relaxed) {
                return None;
            }
            match step {
                Decoded::Video { at_ms, frame } => {
                    clip.frames.push((u64::try_from(at_ms).unwrap_or(0), frame));
                }
                Decoded::Audio { at_ms, samples } => clip.place_audio(at_ms, &samples),
            }
            if clip.bytes() > budget {
                return None;
            }
        }
        clip.frames.sort_by_key(|(at, _)| *at);
        Some(clip)
    }

    pub fn bytes(&self) -> usize {
        let pictures: usize = self.frames.iter().map(|(_, f)| f.rgba.len()).sum();
        pictures + self.audio.len() * size_of::<f32>()
    }

    fn place_audio(&mut self, at_ms: i64, samples: &[f32]) {
        let end = self.audio.len();
        let at = audio_start(
            u64::try_from(at_ms).unwrap_or(0),
            Some((end / STEREO) as u64),
        );
        let start = usize::try_from(at)
            .unwrap_or(usize::MAX)
            .saturating_mul(STEREO);
        if start > end {
            self.audio.resize(start, 0.0);
        }
        self.audio.truncate(start);
        self.audio.extend_from_slice(samples);
    }
}
