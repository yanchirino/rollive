use serde::{Deserialize, Serialize};

use crate::clamp_to::clamp_to;
use crate::slide_mode::SlideMode;
use crate::slide_playback::SlidePlayback;
use crate::slide_transition::SlideTransition;
use crate::slideshow_behavior::SlideshowBehavior;

/// Images shown one after another inside `width`×`height`; a folder in `files` stands for every
/// image in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct SlideshowSettings {
    pub files: Vec<String>,
    pub transition: SlideTransition,
    /// Within `SLIDE_TIME_MS_RANGE`.
    pub slide_time_ms: u32,
    /// Within `TRANSITION_MS_RANGE`.
    pub transition_ms: u32,
    pub mode: SlideMode,
    pub playback: SlidePlayback,
    /// With `Once`, fades to nothing after the last slide instead of staying on it.
    pub hide_when_done: bool,
    pub width: u32,
    pub height: u32,
    pub behavior: SlideshowBehavior,
}

pub const SLIDE_TIME_MS_RANGE: std::ops::RangeInclusive<u32> = 50..=3_600_000;
pub const TRANSITION_MS_RANGE: std::ops::RangeInclusive<u32> = 0..=3_600_000;
const SLIDESHOW_SIZE_RANGE: std::ops::RangeInclusive<u32> = 1..=8192;
const MIN_FADING_SLIDE_MS: u32 = 100;

impl SlideshowSettings {
    /// Time between slide changes: a cut changes after the slide time, any other transition
    /// after at least 100 ms of slide plus the transition.
    pub fn cycle_ms(&self) -> u32 {
        let slide = self.slide_time_ms.max(*SLIDE_TIME_MS_RANGE.start());
        if self.transition == SlideTransition::Cut {
            slide
        } else {
            slide
                .max(MIN_FADING_SLIDE_MS)
                .saturating_add(self.transition_ms)
        }
    }

    pub(crate) fn sanitized(self) -> Self {
        Self {
            slide_time_ms: clamp_to(self.slide_time_ms, &SLIDE_TIME_MS_RANGE),
            transition_ms: clamp_to(self.transition_ms, &TRANSITION_MS_RANGE),
            width: clamp_to(self.width, &SLIDESHOW_SIZE_RANGE),
            height: clamp_to(self.height, &SLIDESHOW_SIZE_RANGE),
            ..self
        }
    }
}

impl Default for SlideshowSettings {
    fn default() -> Self {
        Self {
            files: Vec::new(),
            transition: SlideTransition::Fade,
            slide_time_ms: 2000,
            transition_ms: 700,
            mode: SlideMode::Auto,
            playback: SlidePlayback::Loop,
            hide_when_done: false,
            width: 1920,
            height: 1080,
            behavior: SlideshowBehavior::AlwaysPlay,
        }
    }
}
