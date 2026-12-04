/// Steps of the T-bar's travel.
pub const TBAR_STEPS: u32 = 1024;
/// Releasing within this many steps of an end snaps to it.
const SNAP: u32 = TBAR_STEPS / 10;
const MIN_T: f32 = 0.01;
/// How hard the transition is pulled toward the T-bar each second, as a factor of the distance.
pub const TBAR_TORQUE: f32 = 8.0;
/// The slowest the transition follows the T-bar, in transition per second.
pub const TBAR_MIN_SPEED: f32 = 0.05;
const MAX_T: f32 = 0.99;

/// What releasing the T-bar does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TbarRelease {
    Complete,
    Cancel,
    /// Leaves the transition where it is.
    Hold,
}

/// Where the transition stands with the T-bar at `position`, kept off both ends while held.
#[allow(clippy::cast_precision_loss, reason = "positions fit in 1024 steps")]
pub fn tbar_t(position: u32) -> f32 {
    (position.min(TBAR_STEPS) as f32 / TBAR_STEPS as f32).clamp(MIN_T, MAX_T)
}

pub fn tbar_release(position: u32) -> TbarRelease {
    let position = position.min(TBAR_STEPS);
    if TBAR_STEPS - position <= SNAP {
        TbarRelease::Complete
    } else if position <= SNAP {
        TbarRelease::Cancel
    } else {
        TbarRelease::Hold
    }
}
