use std::time::{Duration, Instant};

use super::history_action::HistoryAction;
use super::setup_snapshot::SetupSnapshot;

/// Repeated steps of one action closer together than this collapse into the first one.
pub const MERGE_WINDOW: Duration = Duration::from_secs(3);

/// Snapshot-based undo/redo of a setup; repeated steps of one action, such as dragging one
/// slider, undo in one step.
#[derive(Debug, Clone)]
pub struct History {
    past: Vec<SetupSnapshot>,
    future: Vec<SetupSnapshot>,
    limit: usize,
    repeating: Option<(HistoryAction, Instant)>,
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self {
            past: Vec::new(),
            future: Vec::new(),
            limit,
            repeating: None,
        }
    }

    /// Records a step that `repeat` names when it is repeatable: repeating the last step's
    /// action within [`MERGE_WINDOW`] keeps the state from before the first one.
    pub fn record_step(
        &mut self,
        before: SetupSnapshot,
        repeat: Option<HistoryAction>,
        at: Instant,
    ) {
        let merges = match (&self.repeating, &repeat) {
            (Some((last, since)), Some(action)) => {
                last == action && at.saturating_duration_since(*since) < MERGE_WINDOW
            }
            _ => false,
        };
        if merges && !self.past.is_empty() {
            self.future.clear();
        } else {
            self.push(before);
        }
        self.repeating = repeat.map(|action| (action, at));
    }

    fn push(&mut self, before: SetupSnapshot) {
        if self.past.len() >= self.limit {
            self.past.remove(0);
        }
        self.past.push(before);
        self.future.clear();
    }

    /// The state before the latest step, if any.
    pub fn last(&self) -> Option<&SetupSnapshot> {
        self.past.last()
    }

    pub fn undo(&mut self, current: SetupSnapshot) -> Option<SetupSnapshot> {
        let previous = self.past.pop()?;
        self.future.push(current);
        self.repeating = None;
        Some(previous)
    }

    pub fn redo(&mut self, current: SetupSnapshot) -> Option<SetupSnapshot> {
        let next = self.future.pop()?;
        self.past.push(current);
        self.repeating = None;
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}
