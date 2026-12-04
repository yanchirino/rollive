use rollive_scene::{
    DEFAULT_TRANSITION_MS, TRANSITION_DURATION_RANGE, TransitionId, TransitionKind, clamp_to,
};
use serde::{Deserialize, Serialize};

use crate::error::{Result, SetupError};
use crate::quick_transition::QuickTransition;
use crate::quick_transition_id::QuickTransitionId;
use crate::transition::Transition;

/// A setup's named transitions, the one scene switches use and its duration, and the quick
/// transitions of studio mode.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Transitions {
    pub list: Vec<Transition>,
    pub current: TransitionId,
    pub duration_ms: u32,
    pub quick: Vec<QuickTransition>,
}

impl Default for Transitions {
    fn default() -> Self {
        let cut = Transition::new("", TransitionKind::Cut);
        let fade = Transition::new("", TransitionKind::Fade);
        let quick = vec![
            QuickTransition::new(cut.id, false),
            QuickTransition::new(fade.id, false),
            QuickTransition::new(fade.id, true),
        ];
        Self {
            current: fade.id,
            list: vec![cut, fade],
            duration_ms: DEFAULT_TRANSITION_MS,
            quick,
        }
    }
}

impl Transitions {
    pub fn get(&self, id: TransitionId) -> Option<&Transition> {
        self.list.iter().find(|t| t.id == id)
    }

    fn get_mut(&mut self, id: TransitionId) -> Result<&mut Transition> {
        self.list
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(SetupError::TransitionNotFound)
    }

    /// The transition scene switches use, falling back to the fade.
    pub fn current(&self) -> &Transition {
        self.get(self.current)
            .or_else(|| self.built_in(&TransitionKind::Fade))
            .unwrap_or(&self.list[0])
    }

    /// The setup's own cut or fade.
    pub fn built_in(&self, kind: &TransitionKind) -> Option<&Transition> {
        self.list.iter().find(|t| {
            t.kind.is_built_in() && std::mem::discriminant(&t.kind) == std::mem::discriminant(kind)
        })
    }

    pub fn quick(&self, id: QuickTransitionId) -> Option<&QuickTransition> {
        self.quick.iter().find(|q| q.id == id)
    }

    /// Adds a transition of any kind but cut and fade, which exist once.
    pub fn add(&mut self, name: &str, kind: TransitionKind) -> Result<TransitionId> {
        if kind.is_built_in() {
            return Err(SetupError::BuiltInTransition);
        }
        let transition = Transition::new(name, kind);
        let id = transition.id;
        self.list.push(transition);
        Ok(id)
    }

    pub fn rename(&mut self, id: TransitionId, name: &str) -> Result<()> {
        self.get_mut(id)?.name = name.into();
        Ok(())
    }

    /// Changes a transition's settings; cut and fade keep theirs and nothing becomes either.
    pub fn configure(&mut self, id: TransitionId, kind: TransitionKind) -> Result<()> {
        let transition = self.get_mut(id)?;
        if transition.kind.is_built_in() || kind.is_built_in() {
            return Err(SetupError::BuiltInTransition);
        }
        transition.kind = kind;
        Ok(())
    }

    /// Removes a transition and the quick transitions using it; the current one falls back to
    /// the fade.
    pub fn remove(&mut self, id: TransitionId) -> Result<()> {
        if self
            .get(id)
            .ok_or(SetupError::TransitionNotFound)?
            .kind
            .is_built_in()
        {
            return Err(SetupError::BuiltInTransition);
        }
        self.list.retain(|t| t.id != id);
        self.quick.retain(|q| q.transition != id);
        if self.current == id {
            self.current = self.current().id;
        }
        Ok(())
    }

    pub fn set_current(&mut self, id: TransitionId) -> Result<()> {
        self.get(id).ok_or(SetupError::TransitionNotFound)?;
        self.current = id;
        Ok(())
    }

    pub fn set_duration(&mut self, ms: u32) -> Result<()> {
        self.duration_ms = valid_duration(ms)?;
        Ok(())
    }

    pub fn add_quick(
        &mut self,
        transition: TransitionId,
        duration_ms: u32,
    ) -> Result<QuickTransition> {
        self.get(transition).ok_or(SetupError::TransitionNotFound)?;
        let quick = QuickTransition {
            duration_ms: valid_duration(duration_ms)?,
            ..QuickTransition::new(transition, false)
        };
        self.quick.push(quick);
        Ok(quick)
    }

    pub fn update_quick(&mut self, quick: QuickTransition) -> Result<()> {
        self.get(quick.transition)
            .ok_or(SetupError::TransitionNotFound)?;
        valid_duration(quick.duration_ms)?;
        let slot = self
            .quick
            .iter_mut()
            .find(|q| q.id == quick.id)
            .ok_or(SetupError::TransitionNotFound)?;
        *slot = quick;
        Ok(())
    }

    pub fn remove_quick(&mut self, id: QuickTransitionId) -> Result<()> {
        let before = self.quick.len();
        self.quick.retain(|q| q.id != id);
        if self.quick.len() == before {
            return Err(SetupError::TransitionNotFound);
        }
        Ok(())
    }

    /// Puts back a missing cut or fade, a missing current transition and durations out of
    /// range, as files edited by hand may have them.
    #[must_use]
    pub fn normalized(mut self) -> Self {
        for kind in [TransitionKind::Fade, TransitionKind::Cut] {
            if self.built_in(&kind).is_none() {
                self.list.insert(0, Transition::new("", kind));
            }
        }
        if self.get(self.current).is_none() {
            self.current = self.current().id;
        }
        self.duration_ms = clamp_to(self.duration_ms, &TRANSITION_DURATION_RANGE);
        let ids: Vec<TransitionId> = self.list.iter().map(|t| t.id).collect();
        self.quick.retain(|q| ids.contains(&q.transition));
        for quick in &mut self.quick {
            quick.duration_ms = clamp_to(quick.duration_ms, &TRANSITION_DURATION_RANGE);
        }
        self
    }
}

fn valid_duration(ms: u32) -> Result<u32> {
    if TRANSITION_DURATION_RANGE.contains(&ms) {
        Ok(ms)
    } else {
        Err(SetupError::DurationOutOfRange(ms))
    }
}
