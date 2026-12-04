use rollive_scene::{SceneCollection, SceneCommand, SceneId, TransitionKind};
use rollive_setup::{QuickTransitionId, Setup, StudioPrefs};

use super::error::{Result, ServiceError};
use super::service::SetupService;
use crate::preview::TransitionHandle;
use crate::transition::{ChosenTransition, TbarRelease, TransitionRequest, tbar_release, tbar_t};

/// Freezes the scene on air into the program snapshot when studio duplication is on.
fn retake(scenes: &mut SceneCollection, studio: StudioPrefs) -> Result<()> {
    if studio.scene_duplication {
        scenes.snapshot_program(studio.edit_properties)?;
    } else {
        scenes.clear_snapshot();
    }
    Ok(())
}

impl SetupService {
    /// Re-takes the scene on air, without a transition, after the take options changed.
    pub(super) fn refresh_snapshot(&mut self) -> Result<()> {
        let studio = self.prefs.studio;
        let Some(session) = self.session.as_mut() else {
            return Ok(());
        };
        let scenes = &mut session.setup.scenes;
        if scenes.program_snapshot.is_none() {
            return Ok(());
        }
        retake(scenes, studio)
    }

    /// A take arriving while a transition is still running leaves the setup untouched.
    fn unless_transitioning(
        &mut self,
        transitioning: bool,
        take: impl FnOnce(&mut Self) -> Result<Setup>,
    ) -> Result<Setup> {
        if transitioning {
            self.require_active()
        } else {
            take(self)
        }
    }

    pub fn apply_during(&mut self, command: SceneCommand, transitioning: bool) -> Result<Setup> {
        match command {
            SceneCommand::Take { scene } => {
                self.unless_transitioning(transitioning, |service| service.take(scene, None))
            }
            command => self.apply(command),
        }
    }

    /// Studio-mode take: the program may get a private copy of the scene, and the scene that
    /// left program is cued in the preview once the transition ends (at once for a cut).
    fn take(&mut self, scene: SceneId, chosen: Option<&ChosenTransition>) -> Result<Setup> {
        self.take_unsaved(scene, chosen)?;
        self.persist()
    }

    fn take_unsaved(&mut self, scene: SceneId, chosen: Option<&ChosenTransition>) -> Result<()> {
        let studio = self.prefs.studio;
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        let scenes = &mut session.setup.scenes;
        let old = scenes.program;
        if old == scene && !studio.scene_duplication {
            return Ok(());
        }
        scenes.apply(SceneCommand::Take { scene })?;
        retake(scenes, studio)?;
        if studio.swap_scenes && old != scene {
            let cut = chosen.map_or_else(
                || ChosenTransition::choose(&session.setup, Some(scene), None).kind,
                |c| c.kind.clone(),
            ) == TransitionKind::Cut;
            let scenes = &mut session.setup.scenes;
            if cut {
                scenes.set_preview(Some(old))?;
            } else {
                session.pending_swap = Some(old);
            }
        }
        Ok(())
    }

    /// Runs a quick transition: the preview goes on air with its own transition and duration,
    /// or, for one to black, the program goes to black and back to its scene when run again.
    pub fn quick_transition(
        &mut self,
        id: QuickTransitionId,
        transition: &TransitionHandle,
    ) -> Result<Setup> {
        self.unless_transitioning(transition.transitioning(), |service| {
            service.run_quick(id, transition)
        })
    }

    fn run_quick(&mut self, id: QuickTransitionId, transition: &TransitionHandle) -> Result<Setup> {
        let setup = self.active().ok_or(ServiceError::NoActiveSetup)?;
        let quick = *setup
            .transitions
            .quick(id)
            .ok_or(rollive_setup::SetupError::TransitionNotFound)?;
        let scenes = &setup.scenes;
        let target = if self.prefs.studio_mode {
            scenes.preview.unwrap_or(scenes.program)
        } else {
            scenes.program
        };
        if quick.to_black {
            let black = !scenes.black;
            let to = (!black).then_some(scenes.program);
            transition.request_transition(TransitionRequest::Use(ChosenTransition::choose(
                setup,
                to,
                Some(&quick),
            )));
            let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
            session.setup.scenes.black = black;
            return self.persist();
        }
        if target == scenes.program && !scenes.black {
            return self.persist();
        }
        let chosen = ChosenTransition::choose(setup, Some(target), Some(&quick));
        transition.request_transition(TransitionRequest::Use(chosen.clone()));
        let taken = if self.prefs.studio_mode {
            self.take(target, Some(&chosen))
        } else {
            self.apply(SceneCommand::SetProgram { scene: target })
        };
        if taken.is_err() {
            transition.take_request();
        }
        taken
    }

    /// Moves the T-bar to `position` of [`crate::transition::TBAR_STEPS`]: the first move takes
    /// the preview on air by hand, later ones scrub the transition.
    pub fn move_tbar(&mut self, position: u32, transition: &TransitionHandle) -> Result<Setup> {
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        if session.tbar_from.is_some() {
            transition.set_manual(Some(tbar_t(position)));
            return self.require_active();
        }
        let scenes = &session.setup.scenes;
        let Some(target) = scenes.preview.filter(|p| *p != scenes.program) else {
            return self.require_active();
        };
        session.tbar_from = Some(scenes.program);
        let chosen = ChosenTransition::manual(&session.setup, target);
        transition.set_manual(Some(tbar_t(position)));
        transition.request_transition(TransitionRequest::Manual(chosen.clone()));
        self.take_unsaved(target, Some(&chosen))?;
        self.publish();
        self.require_active()
    }

    /// Lets go of the T-bar at `position`: near the end the transition completes, near the
    /// start the program goes back to where it was, in between it stays put.
    pub fn release_tbar(&mut self, position: u32, transition: &TransitionHandle) -> Result<Setup> {
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        let Some(from) = session.tbar_from else {
            return self.persist();
        };
        match tbar_release(position) {
            TbarRelease::Hold => {
                transition.set_manual(Some(tbar_t(position)));
                return self.persist();
            }
            TbarRelease::Complete => transition.set_manual(None),
            TbarRelease::Cancel => {
                transition.request_transition(TransitionRequest::Cancel);
                transition.set_manual(None);
                session.pending_swap = None;
                let studio = self.prefs.studio;
                let scenes = &mut session.setup.scenes;
                scenes.set_program(from)?;
                retake(scenes, studio)?;
            }
        }
        if let Some(session) = self.session.as_mut() {
            session.tbar_from = None;
        }
        self.persist()
    }

    /// Applies the swap a take left pending; `None` when there was nothing to do.
    pub fn finish_transition(&mut self) -> Result<Option<Setup>> {
        let session = self.session.as_mut().ok_or(ServiceError::NoActiveSetup)?;
        let Some(old) = session.pending_swap.take() else {
            return Ok(None);
        };
        let scenes = &mut session.setup.scenes;
        if old == scenes.program || scenes.scene(old).is_err() {
            return Ok(None);
        }
        scenes.set_preview(Some(old))?;
        self.persist().map(Some)
    }
}
