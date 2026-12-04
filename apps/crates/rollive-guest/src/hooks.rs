use crate::answerer::Answerer;
use crate::on_change::OnChange;
use crate::on_chat::OnChat;

/// How the server reaches back into the studio.
#[derive(Clone)]
pub struct Hooks {
    pub answer: Answerer,
    pub changed: OnChange,
    pub chat: OnChat,
}

impl std::fmt::Debug for Hooks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hooks").finish_non_exhaustive()
    }
}
