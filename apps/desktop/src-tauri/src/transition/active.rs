use std::time::Instant;

use rollive_scene::{SceneId, SourceId, TransitionKind};

use super::audio_mix::audio_mix;
use super::chosen_transition::ChosenTransition;
use super::effect::StingerTextures;
use super::progress::progress;
use super::stinger_clip::StingerClip;
use super::stinger_frame::StingerFrame;
use super::stinger_state::StingerState;
use super::tbar::{TBAR_MIN_SPEED, TBAR_TORQUE};
use super::torque::torque;
use super::transition_frame::TransitionFrame;
use super::transition_mode::TransitionMode;
use crate::media::MediaFrame;

/// A scene switch in flight, from `from` to `to`; `None` is black.
#[derive(Debug)]
pub struct ActiveTransition {
    pub from: Option<SceneId>,
    pub to: Option<SceneId>,
    /// Texture slots the stinger clip and its separate matte are uploaded to.
    pub textures: StingerTextures,
    chosen: ChosenTransition,
    mode: TransitionMode,
    stinger: StingerState,
    /// Where a manual transition stands as it eases toward the T-bar.
    manual_t: f32,
    ticked: Instant,
}

impl ActiveTransition {
    /// Starts `chosen`; a stinger plays `preloaded` when it holds the same clip, and is marked
    /// unreadable when its file cannot be opened.
    pub fn start(
        (from, to): (Option<SceneId>, Option<SceneId>),
        chosen: ChosenTransition,
        mode: TransitionMode,
        preloaded: Option<StingerClip>,
        now: Instant,
    ) -> Self {
        let stinger = match &chosen.kind {
            TransitionKind::Stinger(settings) => {
                let clip = preloaded
                    .filter(|clip| clip.settings() == settings)
                    .or_else(|| StingerClip::open(settings, now));
                match clip {
                    Some(mut clip) => {
                        clip.play(now);
                        StingerState::Playing(Box::new(clip))
                    }
                    None => StingerState::Unreadable,
                }
            }
            _ => StingerState::None,
        };
        Self {
            from,
            to,
            textures: StingerTextures {
                clip: SourceId::new(),
                matte: SourceId::new(),
            },
            chosen,
            mode,
            stinger,
            manual_t: 0.0,
            ticked: now,
        }
    }

    pub fn unreadable(&self) -> bool {
        matches!(self.stinger, StingerState::Unreadable)
    }

    fn clip(&self) -> Option<&StingerClip> {
        match &self.stinger {
            StingerState::Playing(clip) => Some(clip),
            _ => None,
        }
    }

    /// Where the switch stands; `None` once it is over. A manual one eases toward `manual`, the
    /// T-bar, and ends when the T-bar lets go of it.
    pub fn frame(&mut self, now: Instant, manual: Option<f32>) -> Option<TransitionFrame> {
        let seconds = now.saturating_duration_since(self.ticked).as_secs_f32();
        self.ticked = now;
        if self.unreadable() {
            return None;
        }
        let (t, at_ms) = match self.mode {
            TransitionMode::Manual => {
                let target = manual.filter(|t| *t < 1.0)?;
                self.manual_t = torque(self.manual_t, target, TBAR_TORQUE, TBAR_MIN_SPEED, seconds);
                (self.manual_t, 0)
            }
            TransitionMode::Auto { started } => {
                let elapsed = u64::try_from(now.duration_since(started).as_millis()).unwrap_or(0);
                let length = self.clip().map(StingerClip::duration_ms);
                (progress(&self.chosen, length, elapsed)?, elapsed)
            }
        };
        let stinger = self.clip().map(|clip| StingerFrame {
            at_ms,
            point: clip.point(),
        });
        Some(TransitionFrame {
            kind: self.chosen.kind.clone(),
            t,
            stinger,
        })
    }

    /// The gains of the leaving and the incoming scene at `frame`.
    pub fn gains(&self, frame: &TransitionFrame) -> (f32, f32) {
        let point = frame.stinger.map_or(0.5, |s| s.point);
        audio_mix(&frame.kind, frame.t, point)
    }

    /// The stinger's clip and matte picture changes due at `now`.
    pub fn stinger_pictures(&mut self, now: Instant) -> (Option<MediaFrame>, Option<MediaFrame>) {
        match &mut self.stinger {
            StingerState::Playing(clip) => clip.pictures(now),
            _ => (None, None),
        }
    }

    /// The stinger's sound since the last call.
    pub fn stinger_audio(&mut self, now: Instant) -> Vec<f32> {
        match &mut self.stinger {
            StingerState::Playing(clip) => clip.audio(now),
            _ => Vec::new(),
        }
    }
}
