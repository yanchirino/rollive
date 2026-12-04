use super::chosen_transition::ChosenTransition;

/// How the next program change should play, set just before the change is made.
#[derive(Debug, Clone, PartialEq)]
pub enum TransitionRequest {
    /// A quick transition's own transition and duration.
    Use(ChosenTransition),
    /// Scrubbed by the T-bar.
    Manual(ChosenTransition),
    /// The T-bar went back: the program returns without a transition.
    Cancel,
}
