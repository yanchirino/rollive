use std::time::Instant;

use rollive_render::{Compositor, Draw};
use rollive_scene::{MatteLayout, MovePlan, SceneId, TransitionKind};
use rollive_setup::OutputCanvas;

use super::stinger_fit::StingerFit;
use super::switch_canvases::SwitchCanvases;
use super::switch_step::SwitchStep;
use crate::transition::{ActiveTransition, effect};

/// One canvas's share of a transition: the scenes it switches between.
#[derive(Debug)]
pub struct SwitchedCanvas {
    pub canvas: OutputCanvas,
    pub from: Option<SceneId>,
    pub to: Option<SceneId>,
    pub moves: Option<MovePlan>,
}

/// A transition and the canvases it runs on in step; canvases that switch at the same moment
/// share one.
#[derive(Debug)]
pub struct RunningSwitch {
    pub active: ActiveTransition,
    pub canvases: Vec<SwitchedCanvas>,
}

impl RunningSwitch {
    pub fn moves_main(&self) -> bool {
        self.canvases.iter().any(|c| c.canvas == OutputCanvas::Main)
    }

    /// Where every canvas stands at `now`; `None` once the transition is over.
    pub fn steps(
        &mut self,
        now: Instant,
        manual: Option<f32>,
    ) -> Option<Vec<(OutputCanvas, SwitchStep)>> {
        let frame = self.active.frame(now, manual)?;
        let step = |switched: &SwitchedCanvas| SwitchStep {
            from: switched.from,
            to: switched.to,
            moved: switched.moves.as_ref().map(|plan| plan.frame(frame.t)),
            frame: frame.clone(),
        };
        Some(self.canvases.iter().map(|c| (c.canvas, step(c))).collect())
    }

    /// Puts the stinger's pictures up, blends each canvas's two scenes and lays the stinger over
    /// them. `sizes` gives the canvas sizes, the main one's first.
    pub fn finish(
        &mut self,
        compositor: &mut Compositor,
        step: &SwitchStep,
        sizes: [(u32, u32); 2],
        now: Instant,
    ) {
        let textures = self.active.textures;
        let (clip, matte) = self.active.stinger_pictures(now);
        if let Some(clip) = clip {
            clip.apply(compositor, textures.clip);
        }
        if let Some(matte) = matte {
            matte.apply(compositor, textures.matte);
        }
        let effect = effect(&step.frame, textures);
        for switched in &self.canvases {
            let on = SwitchCanvases::from(switched.canvas);
            let size = match switched.canvas {
                OutputCanvas::Main => sizes[0],
                OutputCanvas::Vertical => sizes[1],
            };
            let fit = StingerFit::new(size, sizes[0]);
            if let Some(effect) = &effect {
                let effect = fit.crop(*effect);
                compositor.transition(on.program, on.outgoing, on.incoming, &effect);
            }
            let TransitionKind::Stinger(settings) = &step.frame.kind else {
                continue;
            };
            let layout = settings.matte.as_ref().map(|m| m.layout);
            if layout != Some(MatteLayout::Mask) {
                let rect = fit.clip_rect(layout);
                compositor.overlay(on.program, &[Draw::stretched(textures.clip, rect)]);
            }
        }
    }
}
