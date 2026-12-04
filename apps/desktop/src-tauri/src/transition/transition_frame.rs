use rollive_scene::TransitionKind;

use super::stinger_frame::StingerFrame;

/// What the program shows at one instant of a scene switch: `t` runs from 0 to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct TransitionFrame {
    pub kind: TransitionKind,
    pub t: f32,
    pub stinger: Option<StingerFrame>,
}

impl TransitionFrame {
    /// A stinger without a track matte shows one scene at a time, swapping at its point.
    pub fn shows_incoming_only(&self) -> Option<bool> {
        match (&self.kind, self.stinger) {
            (TransitionKind::Stinger(settings), Some(stinger)) if settings.matte.is_none() => {
                Some(self.t >= stinger.point)
            }
            _ => None,
        }
    }
}
