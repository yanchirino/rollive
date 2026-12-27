use std::time::Instant;

use rollive_render::Compositor;
use rollive_scene::{MovePlan, SceneId, SourceSize, StingerSettings, TransitionId, TransitionKind};
use rollive_setup::{OutputCanvas, Setup};

use super::running_switch::{RunningSwitch, SwitchedCanvas};
use super::switch_step::SwitchStep;
use super::switch_steps::SwitchSteps;
use super::transition_handle::TransitionHandle;
use crate::transition::{
    ActiveTransition, ChosenTransition, StingerClip, TransitionAudio, TransitionMode,
    TransitionRequest,
};

/// The scene each existing canvas shows; `None` for black.
type Shown = Vec<(OutputCanvas, Option<SceneId>)>;

fn shown(setup: &Setup) -> Shown {
    let scenes = &setup.scenes;
    let vertical = scenes
        .vertical
        .map(|_| (OutputCanvas::Vertical, scenes.vertical_on_air()));
    [(OutputCanvas::Main, scenes.on_air())]
        .into_iter()
        .chain(vertical)
        .collect()
}

/// A canvas that switched, with the scenes it left and shows now.
type Change = (OutputCanvas, Option<SceneId>, Option<SceneId>);

fn changes(before: &Shown, now: &Shown) -> Vec<Change> {
    now.iter()
        .filter_map(|(canvas, to)| {
            let (_, from) = before.iter().find(|(c, _)| c == canvas)?;
            (from != to).then_some((*canvas, *from, *to))
        })
        .collect()
}

/// Tracks what both canvases show and the transitions between their old and new pictures.
#[derive(Debug, Default)]
pub struct Switch {
    shown: Shown,
    running: Vec<RunningSwitch>,
    /// The preloaded stinger's settings and its clip, `None` when it could not be opened.
    preloaded: Option<(StingerSettings, Option<StingerClip>)>,
    unreadable: Option<TransitionId>,
}

impl Switch {
    /// Moves along the switches on air; `sizes` gives the sources' pixel sizes when a move
    /// transition starts.
    pub fn advance(
        &mut self,
        setup: &Setup,
        control: &TransitionHandle,
        now: Instant,
        sizes: impl FnOnce() -> Vec<SourceSize>,
    ) -> SwitchSteps {
        self.preload(setup, now);
        let target = shown(setup);
        let changes = changes(&self.shown, &target);
        self.shown = target;
        if !changes.is_empty() {
            for running in &mut self.running {
                running
                    .canvases
                    .retain(|c| changes.iter().all(|(canvas, ..)| *canvas != c.canvas));
            }
            self.start(setup, changes, control.take_request(), now, sizes);
        }
        let manual = control.manual();
        let upright_gone = setup.scenes.vertical.is_none();
        let mut steps = SwitchSteps::default();
        self.running.retain_mut(|running| {
            if running.canvases.is_empty() || (upright_gone && !running.moves_main()) {
                return false;
            }
            let Some(moved) = running.steps(now, manual) else {
                return false;
            };
            for (canvas, step) in moved {
                match canvas {
                    OutputCanvas::Main => steps.main = Some(step),
                    OutputCanvas::Vertical => steps.vertical = Some(step),
                }
            }
            true
        });
        steps
    }

    fn start(
        &mut self,
        setup: &Setup,
        changes: Vec<Change>,
        request: Option<TransitionRequest>,
        now: Instant,
        sizes: impl FnOnce() -> Vec<SourceSize>,
    ) {
        let (chosen, mode) = match request {
            Some(TransitionRequest::Cancel) => return,
            Some(TransitionRequest::Use(chosen)) => (chosen, TransitionMode::Auto { started: now }),
            Some(TransitionRequest::Manual(chosen)) => (chosen, TransitionMode::Manual),
            None => (
                ChosenTransition::choose(setup, changes[0].2, None),
                TransitionMode::Auto { started: now },
            ),
        };
        let moving = match &chosen.kind {
            TransitionKind::Move(settings) => Some((*settings, sizes())),
            _ => None,
        };
        let canvases = changes
            .into_iter()
            .map(|(canvas, from, to)| SwitchedCanvas {
                canvas,
                from,
                to,
                moves: moving.as_ref().map(|(settings, sizes)| {
                    let size = setup.canvas_size(canvas);
                    MovePlan::new(&setup.scenes, (from, to), size, sizes, *settings)
                }),
            })
            .collect();
        let id = chosen.id;
        let active = ActiveTransition::start(chosen, mode, self.preloaded_clip(), now);
        if active.unreadable() {
            self.unreadable = id;
        }
        self.running.push(RunningSwitch { active, canvases });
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

    /// Blends every running switch's scenes into the programs it runs on.
    pub fn finish(
        &mut self,
        compositor: &mut Compositor,
        steps: &SwitchSteps,
        setup: &Setup,
        now: Instant,
    ) {
        let sizes = [OutputCanvas::Main, OutputCanvas::Vertical].map(|c| setup.canvas_size(c));
        for running in &mut self.running {
            let step = running.canvases.first().and_then(|c| steps.get(c.canvas));
            if let Some(step) = step {
                running.finish(compositor, step, sizes, now);
            }
        }
    }

    /// Tells the mixer both main scenes' gains and hands it the stinger's sound.
    pub fn publish_audio(
        &mut self,
        transition: &TransitionHandle,
        step: Option<&SwitchStep>,
        now: Instant,
    ) {
        let main = self.running.iter_mut().find(|r| r.moves_main());
        let (Some(step), Some(RunningSwitch { active, .. })) = (step, main) else {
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
