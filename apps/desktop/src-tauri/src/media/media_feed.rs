use std::collections::VecDeque;

use rollive_media::Frame;

/// Whether the input is open, and what it holds once it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FeedState {
    #[default]
    Opening,
    Open {
        duration_ms: Option<u64>,
        has_video: bool,
        has_audio: bool,
        seekable: bool,
    },
    Failed,
}

/// What the decode thread has ready ahead of the clock, on one continuous timeline: looping
/// carries the timestamps on past the end so loops have no gap. Audio is placed by sample at
/// the delivery rate.
#[derive(Debug, Default)]
pub struct MediaFeed {
    pub state: FeedState,
    /// Counts successful opens; a network input that reconnects starts a new timeline.
    pub connection: u64,
    /// Bumped by every seek; steps decoded for an older one are dropped.
    pub generation: u64,
    pub video: VecDeque<(u64, Frame)>,
    pub audio: VecDeque<(u64, Vec<f32>)>,
    /// How far the consumers have played, so decoding stays a little ahead.
    pub played_ms: u64,
    /// Where the media ends on the timeline, once decoding reached the end without looping.
    pub end_ms: Option<u64>,
    /// The length of one loop, once known.
    pub loop_ms: Option<u64>,
}
