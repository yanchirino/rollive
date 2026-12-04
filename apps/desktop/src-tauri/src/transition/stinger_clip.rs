use std::path::Path;
use std::time::Instant;

use rollive_content::VideoClip;
use rollive_scene::{MediaSettings, StingerSettings};

use super::clip_source::ClipSource;
use super::memory_playback::MemoryPlayback;
use super::preload_job::{PreloadJob, Preloaded};
use crate::media::{MediaFrame, MediaPlayer};

/// Played past the clip's end so its last picture is seen before the transition ends.
const TAIL_MS: u64 = 250;
const NS_PER_MS: u64 = 1_000_000;

/// How a stinger's files get to play: players reading the disk, or a decoding into memory.
#[derive(Debug)]
enum Feed {
    /// Players opened ahead, until they start playing.
    Streamed(Option<Box<Players>>),
    Preloading(PreloadJob),
    Preloaded(Preloaded),
}

type Players = (ClipSource, Option<ClipSource>);

/// A stinger's clip, and its separate matte file if it has one. Picture and sound share one
/// clock. A preloaded stinger is decoded whole into memory and plays without the disk; while
/// the decoding is unfinished, or when it does not fit, it streams.
#[derive(Debug)]
pub struct StingerClip {
    settings: StingerSettings,
    feed: Feed,
    playing: Option<Players>,
    duration_ms: u64,
    point: f32,
}

fn length(path: &str) -> Option<(u64, u64)> {
    let clip = VideoClip::open(Path::new(path)).ok()?;
    let duration = clip.duration_ms()?;
    Some((duration, clip.frame_count().unwrap_or(0)))
}

fn player(settings: MediaSettings, now: Instant) -> ClipSource {
    ClipSource::Streamed(MediaPlayer::new(settings, false, now))
}

fn streamed(settings: &StingerSettings, now: Instant) -> Players {
    (
        player(settings.media(&settings.path), now),
        settings
            .separate_matte()
            .map(|path| player(settings.media(path), now)),
    )
}

impl StingerClip {
    /// Opens the clip ready to play; `None` when it, or its separate matte, cannot be read.
    pub fn open(settings: &StingerSettings, now: Instant) -> Option<Self> {
        let (clip_ms, frames) = length(&settings.path)?;
        let matte_ms = match settings.separate_matte() {
            Some(path) => length(path)?.0,
            None => 0,
        };
        let duration_ms = clip_ms.max(matte_ms) + TAIL_MS;
        let point = settings.point.fraction(duration_ms * NS_PER_MS, frames);
        let feed = if settings.preload {
            Feed::Preloading(PreloadJob::spawn(settings.clone()))
        } else {
            Feed::Streamed(Some(Box::new(streamed(settings, now))))
        };
        Some(Self {
            settings: settings.clone(),
            feed,
            playing: None,
            duration_ms,
            point,
        })
    }

    pub fn settings(&self) -> &StingerSettings {
        &self.settings
    }

    /// The clip's length plus its tail: how long the transition lasts.
    pub fn duration_ms(&self) -> u64 {
        self.duration_ms
    }

    /// When the scenes swap, as a fraction of the duration.
    pub fn point(&self) -> f32 {
        self.point
    }

    /// Another copy of this clip playing from the same memory, once it is preloaded.
    pub fn share(&mut self) -> Option<Self> {
        self.settle();
        let Feed::Preloaded(memory) = &self.feed else {
            return None;
        };
        Some(Self {
            settings: self.settings.clone(),
            feed: Feed::Preloaded(memory.clone()),
            playing: None,
            duration_ms: self.duration_ms,
            point: self.point,
        })
    }

    /// Plays from the start.
    pub fn play(&mut self, now: Instant) {
        self.settle();
        let (mut clip, mut matte) = match &mut self.feed {
            Feed::Preloaded(memory) => (
                ClipSource::Memory(MemoryPlayback::new(memory.clip.clone(), now)),
                memory
                    .matte
                    .clone()
                    .map(|m| ClipSource::Memory(MemoryPlayback::new(m, now))),
            ),
            Feed::Streamed(players) => players
                .take()
                .map_or_else(|| streamed(&self.settings, now), |p| *p),
            Feed::Preloading(_) => streamed(&self.settings, now),
        };
        clip.play(now);
        if let Some(matte) = &mut matte {
            matte.play(now);
        }
        self.playing = Some((clip, matte));
    }

    /// The clip's and the matte's picture changes due at `now`.
    pub fn pictures(&mut self, now: Instant) -> (Option<MediaFrame>, Option<MediaFrame>) {
        let Some((clip, matte)) = &mut self.playing else {
            return (None, None);
        };
        let matte = matte.as_mut().and_then(|m| m.video(now));
        (clip.video(now), matte)
    }

    /// The clip's sound since the last call; the matte file stays silent.
    pub fn audio(&mut self, now: Instant) -> Vec<f32> {
        self.playing
            .as_mut()
            .map_or_else(Vec::new, |(clip, _)| clip.audio(now))
    }

    fn settle(&mut self) {
        if let Feed::Preloading(job) = &mut self.feed
            && let Some(memory) = job.ready()
        {
            self.feed = Feed::Preloaded(memory);
        }
    }
}
