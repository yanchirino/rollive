use rollive_scene::Programs;
use rollive_setup::{History, Setup};

const UNDO_LIMIT: usize = 5000;

#[derive(Debug)]
pub struct Session {
    pub setup: Setup,
    pub history: History,
    /// The scenes on air before the last take, cued in the previews when its transition ends.
    pub pending_swap: Option<Programs>,
    /// The scenes the T-bar is taking the programs away from, while it is held.
    pub tbar_from: Option<Programs>,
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
