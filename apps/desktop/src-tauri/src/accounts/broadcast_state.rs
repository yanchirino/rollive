use std::sync::Mutex;

/// The YouTube broadcast created for the running stream; `None` until it is announced.
pub type BroadcastState = Mutex<Option<String>>;
