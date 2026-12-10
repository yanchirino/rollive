use std::sync::Mutex;

use rollive_setup::Platform;

use super::actions::ChatActions;
use super::readers::{ChatTarget, chat_targets};
use crate::setups::support::SetupState;
use crate::shared::lock;

pub type ActionsState = Mutex<ChatActions>;

pub(crate) fn targets(setups: &SetupState, platform: Platform) -> Vec<ChatTarget> {
    let streamed = lock(setups).streamed();
    chat_targets(&streamed)
        .into_iter()
        .filter(|t| t.platform == platform)
        .collect()
}
