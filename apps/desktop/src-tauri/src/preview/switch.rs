use std::time::Instant;

use rollive_render::{Canvas, Compositor, Draw, Rect};
use rollive_scene::{
    MatteLayout, MovePlan, SceneId, SourceSize, StingerSettings, TransitionId, TransitionKind,
};
use rollive_setup::Setup;

use super::switch_step::SwitchStep;
use super::transition_handle::TransitionHandle;
use crate::transition::{
    ActiveTransition, ChosenTransition, StingerClip, TransitionAudio, TransitionMode,
    TransitionRequest, effect,
};

/// Tracks what the program shows and the transition between the old and the new picture.
#[derive(Debug, Default)]
pub struct Switch {
    started: bool,
    shown: Option<SceneId>,
    active: Option<ActiveTransition>,
    moves: Option<MovePlan>,
    /// The preloaded stinger's settings and its clip, `None` when it could not be opened.
    preloaded: Option<(StingerSettings, Option<StingerClip>)>,
    unreadable: Option<TransitionId>,
}

impl Switch {
    /// Moves along the switch on air; `sizes` gives the sources' pixel sizes when a move
    /// transition starts.
    pub fn advance(
        &mut self,
        setup: &Setup,
        control: &TransitionHandle,
        now: Instant,
        sizes: impl FnOnce() -> Vec<SourceSize>,
    ) -> Option<SwitchStep> {
        self.preload(setup, now);
        let target = setup.scenes.on_air();
        if self.started && self.shown != target {
            let shown = self.shown;
            match control.take_request() {
                Some(TransitionRequest::Cancel) => {
                    self.active = None;
                    self.moves = None;
                }
                request => {
                    let (chosen, mode) = match request {
                        Some(TransitionRequest::Use(chosen)) => {
                            (chosen, TransitionMode::Auto { started: now })
                        }
                        Some(TransitionRequest::Manual(chosen)) => (chosen, TransitionMode::Manual),
                        _ => (
                            ChosenTransition::choose(setup, target, None),
                            TransitionMode::Auto { started: now },
                        ),
                    };
                    let id = chosen.id;
                    self.moves = match &chosen.kind {
                        TransitionKind::Move(settings) => Some(MovePlan::new(
                            &setup.scenes,
                            (shown, target),
                            setup.video.base(),
                            &sizes(),
                            *settings,
                        )),
                        _ => None,
                    };
                    let active = ActiveTransition::start(
                        (shown, target),
                        chosen,
                        mode,
                        self.preloaded_clip(),
                        now,
                    );
                    if active.unreadable() {
                        self.unreadable = id;
                    }
                    self.active = Some(active);
                }
            }
        }
        self.started = true;
        self.shown = target;
        let manual = control.manual();
        let moves = &self.moves;
        let step = self.active.as_mut().and_then(|active| {
            let frame = active.frame(now, manual)?;
            Some(SwitchStep {
                from: active.from,
                to: active.to,
                moved: moves.as_ref().map(|plan| plan.frame(frame.t)),
                frame,
            })
        });
        if step.is_none() {
            self.active = None;
            self.moves = None;
        }
        step
    }

    /// The stinger found unreadable on the last switch, once.
    pub fn take_unreadable(&mut self) -> Option<TransitionId> {
        self.unreadable.take()
    }

    /// A copy of the preloaded stinger sharing its memory, or the stinger itself while it is
    /// still decoding.
    fn preloaded_clip(&mut self) -> Option<StingerClip> {
        let (_, clip) = self.preloaded.as_mut()?;
        if let Some(shared) = clip.as_mut().and_then(StingerClip::share) {
            return Some(shared);
        }
        self.preloaded.take().and_then(|(_, clip)| clip)
    }

    /// Keeps the current transition's stinger decoded in memory while it asks to be preloaded.
    fn preload(&mut self, setup: &Setup, now: Instant) {
        let wanted = match &setup.transitions.current().kind {
            TransitionKind::Stinger(settings) if settings.preload => Some(settings),
            _ => None,
        };
        let Some(settings) = wanted else {
            self.preloaded = None;
            return;
        };
        if self
            .preloaded
            .as_ref()
            .is_none_or(|(kept, _)| kept != settings)
        {
            self.preloaded = Some((settings.clone(), StingerClip::open(settings, now)));
        }
    }

    /// Puts the stinger's pictures up, blends the two scenes into the program and lays the
    /// stinger over it.
    pub fn finish(
        &mut self,
        compositor: &mut Compositor,
        step: Option<&SwitchStep>,
        canvas: (u32, u32),
        now: Instant,
    ) {
        let (Some(step), Some(active)) = (step, self.active.as_mut()) else {
            return;
        };
        let textures = active.textures;
        let (clip, matte) = active.stinger_pictures(now);
        if let Some(clip) = clip {
            clip.apply(compositor, textures.clip);
        }
        if let Some(matte) = matte {
            matte.apply(compositor, textures.matte);
        }
        if let Some(effect) = effect(&step.frame, textures) {
            compositor.transition(Canvas::Program, Canvas::Outgoing, Canvas::Incoming, &effect);
        }
        let TransitionKind::Stinger(settings) = &step.frame.kind else {
            return;
        };
        let layout = settings.matte.as_ref().map(|m| m.layout);
        if layout == Some(MatteLayout::Mask) {
            return;
        }
        // Side-by-side and stacked mattes are drawn twice as large so only the picture half
        // lands on the canvas.
        let (wide, tall) = layout.map_or((1, 1), MatteLayout::factors);
        #[allow(
            clippy::cast_precision_loss,
            reason = "canvas sizes are far below 2^24"
        )]
        let whole = Rect {
            x: 0.0,
            y: 0.0,
            width: (canvas.0 * wide) as f32,
            height: (canvas.1 * tall) as f32,
        };
        compositor.overlay(Canvas::Program, &[Draw::stretched(textures.clip, whole)]);
    }

    /// Tells the mixer both scenes' gains and hands it the stinger's sound.
    pub fn publish_audio(
        &mut self,
        transition: &TransitionHandle,
        step: Option<&SwitchStep>,
        now: Instant,
    ) {
        let (Some(step), Some(active)) = (step, self.active.as_mut()) else {
            transition.set_transition_audio(None);
            return;
        };
        let stinger = match &step.frame.kind {
            TransitionKind::Stinger(settings) => Some((active.textures.clip, settings.monitoring)),
            _ => None,
        };
        transition.set_transition_audio(Some(TransitionAudio {
            from: step.from,
            to: step.to,
            gains: active.gains(&step.frame),
            stinger,
        }));
        transition.push_stinger_audio(&active.stinger_audio(now));
    }
}
