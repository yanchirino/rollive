use std::sync::Arc;

use crate::room::Room;

/// Called after every change to the room, with the new state.
pub type OnChange = Arc<dyn Fn(&Room) + Send + Sync>;
