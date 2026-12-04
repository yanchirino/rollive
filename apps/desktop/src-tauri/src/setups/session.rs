use rollive_scene::SceneId;
use rollive_setup::{History, Setup};

const UNDO_LIMIT: usize = 5000;

#[derive(Debug)]
pub struct Session {
    pub setup: Setup,
    pub history: History,
    /// The scene that left program on the last take, cued in the preview when its transition ends.
    pub pending_swap: Option<SceneId>,
    /// The scene the T-bar is taking the program away from, while it is held.
    pub tbar_from: Option<SceneId>,
}

impl Session {
    pub fn new(setup: Setup) -> Self {
        Self {
            setup,
            history: History::new(UNDO_LIMIT),
            pending_swap: None,
            tbar_from: None,
        }
    }
}
