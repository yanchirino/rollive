use std::sync::Arc;

use crate::remote_action::RemoteAction;
use crate::remote_state::RemoteState;

/// Runs an action in the studio.
pub type Handler = Arc<dyn Fn(RemoteAction) -> Result<(), String> + Send + Sync>;
/// Reads the studio's current state.
pub type StateSource = Arc<dyn Fn() -> RemoteState + Send + Sync>;
