use rollive_setup::Setup;

use super::replay_job::ReplayJob;
use crate::encoding::recording_request;

/// What the replay buffer should run with for `setup`, or `None` when it is off; it reads the
/// recording's encoders and tracks.
pub fn replay_target(setup: &Setup) -> Option<ReplayJob> {
    let replay = &setup.recording.replay;
    (replay.enabled && replay.seconds > 0).then(|| ReplayJob {
        request: recording_request(setup),
        seconds: replay.seconds,
        megabytes: replay.megabytes,
    })
}
