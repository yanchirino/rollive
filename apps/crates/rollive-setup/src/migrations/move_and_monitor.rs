use serde_json::Value;

/// Version 13 only adds the move transition and the monitor filter: nothing saved changes, the
/// bump makes older builds refuse files that may use them.
pub fn move_and_monitor(_: &mut Value) {}
