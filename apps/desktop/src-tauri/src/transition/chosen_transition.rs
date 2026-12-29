use rollive_scene::{SceneId, TransitionId, TransitionKind};
use rollive_setup::{QuickTransition, Setup, Transition};

/// The transition a switch runs and for how long.
#[derive(Debug, Clone, PartialEq)]
pub struct ChosenTransition {
    pub id: Option<TransitionId>,
    pub kind: TransitionKind,
    pub duration_ms: u32,
}

impl ChosenTransition {
    pub fn of(transition: &Transition, duration_ms: u32) -> Self {
        Self {
            id: Some(transition.id),
            kind: transition.kind.clone(),
            duration_ms,
        }
    }

    /// A switch to `to` (black when `None`): a quick transition's own, else the scene's
    /// override, else the current transition.
    pub fn choose(setup: &Setup, to: Option<SceneId>, quick: Option<&QuickTransition>) -> Self {
        let transitions = &setup.transitions;
        if let Some(quick) = quick
            && quick.transition == TransitionId::INSTANT_CUT
        {
            return Self {
                id: None,
                kind: TransitionKind::Cut,
                duration_ms: quick.duration_ms,
            };
        }
        if let Some(quick) = quick
            && let Some(transition) = transitions.get(quick.transition)
        {
            return Self::of(transition, quick.duration_ms);
        }
        let scene = to.and_then(|id| setup.scenes.scene(id).ok());
        if let Some(over) = scene.and_then(|s| s.transition)
            && let Some(transition) = transitions.get(over.id)
        {
            return Self::of(transition, over.duration_ms);
        }
        Self::of(transitions.current(), transitions.duration_ms)
    }

    /// What the T-bar scrubs towards `to`: the scene's override, else the current transition,
    /// else the fade, skipping any that cannot be scrubbed.
    pub fn manual(setup: &Setup, to: SceneId) -> Self {
        let transitions = &setup.transitions;
        let over = setup
            .scenes
            .scene(to)
            .ok()
            .and_then(|s| s.transition)
            .and_then(|o| Some(Self::of(transitions.get(o.id)?, o.duration_ms)));
        let current = Self::of(transitions.current(), transitions.duration_ms);
        let fade = transitions
            .built_in(&TransitionKind::Fade)
            .map(|fade| Self::of(fade, transitions.duration_ms));
        over.into_iter()
            .chain([current])
            .chain(fade)
            .find(|c| c.kind.manual())
            .unwrap_or(Self {
                id: None,
                kind: TransitionKind::Fade,
                duration_ms: transitions.duration_ms,
            })
    }
}
