use rollive_scene::{
    DEFAULT_TRANSITION_MS, MoveSettings, TRANSITION_DURATION_RANGE, TransitionId, TransitionKind,
    clamp_to,
};
use serde::{Deserialize, Serialize};

use crate::error::{Result, SetupError};
use crate::quick_transition::QuickTransition;
use crate::quick_transition_id::QuickTransitionId;
use crate::transition::Transition;

/// A setup's named transitions, the one scene switches use and its duration, and saved quick
/// actions that may still have keyboard shortcuts.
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
        let movement = Transition::new("", TransitionKind::Move(MoveSettings::default()));
        let fade = Transition::new("", TransitionKind::Fade);
        let quick = vec![
            QuickTransition::new(TransitionId::INSTANT_CUT, false),
            QuickTransition::new(fade.id, false),
            QuickTransition::new(fade.id, true),
        ];
        Self {
            current: fade.id,
            list: vec![movement, fade],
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

    /// The setup's protected Move or Fade transition.
    pub fn built_in(&self, kind: &TransitionKind) -> Option<&Transition> {
        self.list.iter().find(|t| {
            t.kind.is_built_in() && std::mem::discriminant(&t.kind) == std::mem::discriminant(kind)
        })
    }

    /// Whether `id` is the protected Move or Fade instance for this setup.
    pub fn is_default(&self, id: TransitionId) -> bool {
        [
            TransitionKind::Move(MoveSettings::default()),
            TransitionKind::Fade,
        ]
        .iter()
        .any(|kind| {
            self.built_in(kind)
                .is_some_and(|transition| transition.id == id)
        })
    }

    pub fn quick(&self, id: QuickTransitionId) -> Option<&QuickTransition> {
        self.quick.iter().find(|q| q.id == id)
    }

    /// Adds a kind if its protected default instance is not already present.
    pub fn add(&mut self, name: &str, kind: TransitionKind) -> Result<TransitionId> {
        if kind.is_built_in() && self.built_in(&kind).is_some() {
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

    /// Changes settings without replacing a unique kind or making another one.
    pub fn configure(&mut self, id: TransitionId, kind: TransitionKind) -> Result<()> {
        let old_kind = self
            .get(id)
            .ok_or(SetupError::TransitionNotFound)?
            .kind
            .clone();
        let is_default = self.is_default(id);
        let unique_conflict = kind.is_built_in()
            && std::mem::discriminant(&old_kind) != std::mem::discriminant(&kind)
            && self
                .built_in(&kind)
                .is_some_and(|transition| transition.id != id);
        if (is_default && std::mem::discriminant(&old_kind) != std::mem::discriminant(&kind))
            || unique_conflict
        {
            return Err(SetupError::BuiltInTransition);
        }
        self.get_mut(id)?.kind = kind;
        Ok(())
    }

    /// Removes a transition, retargets its quick actions, and falls back to Fade when current.
    pub fn remove(&mut self, id: TransitionId) -> Result<()> {
        let removed = self.get(id).ok_or(SetupError::TransitionNotFound)?;
        if self.is_default(id) {
            return Err(SetupError::BuiltInTransition);
        }
        let removed_kind = removed.kind.clone();
        let fade = self.built_in(&TransitionKind::Fade).map(|t| t.id);
        let fallback = fade.or_else(|| self.list.first().map(|t| t.id));
        self.list.retain(|t| t.id != id);
        let quick_target = if matches!(removed_kind, TransitionKind::Cut) {
            TransitionId::INSTANT_CUT
        } else {
            fallback.unwrap_or(TransitionId::INSTANT_CUT)
        };
        for quick in &mut self.quick {
            if quick.transition == id {
                quick.transition = quick_target;
            }
        }
        if self.current == id {
            self.current = fallback.unwrap_or_else(|| self.current().id);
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
        self.check_quick_target(transition)?;
        let quick = QuickTransition {
            duration_ms: valid_duration(duration_ms)?,
            ..QuickTransition::new(transition, false)
        };
        self.quick.push(quick);
        Ok(quick)
    }

    pub fn update_quick(&mut self, quick: QuickTransition) -> Result<()> {
        self.check_quick_target(quick.transition)?;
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

    fn check_quick_target(&self, id: TransitionId) -> Result<()> {
        if id == TransitionId::INSTANT_CUT || self.get(id).is_some() {
            Ok(())
        } else {
            Err(SetupError::TransitionNotFound)
        }
    }

    /// Restores missing defaults, a missing current transition and out-of-range durations.
    #[must_use]
    pub fn normalized(mut self) -> Self {
        for kind in [
            TransitionKind::Fade,
            TransitionKind::Move(MoveSettings::default()),
        ] {
            if self.built_in(&kind).is_none() {
                self.list.insert(0, Transition::new("", kind));
            }
        }
        if self.get(self.current).is_none() {
            self.current = self.current().id;
        }
        self.duration_ms = clamp_to(self.duration_ms, &TRANSITION_DURATION_RANGE);
        let fallback = self.built_in(&TransitionKind::Fade).map(|t| t.id);
        let valid_ids = self
            .list
            .iter()
            .map(|transition| transition.id)
            .collect::<std::collections::HashSet<_>>();
        for quick in &mut self.quick {
            if quick.transition != TransitionId::INSTANT_CUT
                && !valid_ids.contains(&quick.transition)
                && let Some(fallback) = fallback
            {
                quick.transition = fallback;
            }
        }
        if !self.quick.iter().any(|quick| quick.to_black)
            && let Some(fade) = fallback
        {
            self.quick.push(QuickTransition::new(fade, true));
        }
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
