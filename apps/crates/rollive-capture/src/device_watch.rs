use std::time::Duration;

/// A changed system default is followed quickly; a lost or failing device is retried calmly.
const DEFAULT_CHANGED: Duration = Duration::from_millis(300);
const DEVICE_LOST: Duration = Duration::from_millis(2000);

/// What the supervisor of an audio device should do next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Watch {
    Keep,
    ReopenAfter(Duration),
}

/// Decides whether to reopen an audio device: after it failed, or, when it follows the system
/// default, once the default is another device than the one open.
pub fn watch(
    follows_default: bool,
    opened: &str,
    current_default: Option<&str>,
    failed: bool,
) -> Watch {
    if failed {
        Watch::ReopenAfter(DEVICE_LOST)
    } else if follows_default && current_default != Some(opened) {
        Watch::ReopenAfter(DEFAULT_CHANGED)
    } else {
        Watch::Keep
    }
}
