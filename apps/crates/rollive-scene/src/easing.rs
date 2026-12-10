use serde::{Deserialize, Serialize};

use crate::easing_function::EasingFunction;
use crate::easing_kind::EasingKind;

/// How a motion's progress accelerates and slows down.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, schemars::JsonSchema,
)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", default)]
pub struct Easing {
    pub kind: EasingKind,
    pub function: EasingFunction,
}

impl Easing {
    pub const CUBIC_IN_OUT: Self = Self {
        kind: EasingKind::InOut,
        function: EasingFunction::Cubic,
    };

    /// The eased progress for `t`, clamped to `[0, 1]`; elastic, bounce and back may overshoot.
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        let ease = |t| self.function.ease_in(t);
        match self.kind {
            EasingKind::None => t,
            EasingKind::In => ease(t),
            EasingKind::Out => 1.0 - ease(1.0 - t),
            EasingKind::InOut if t < 0.5 => ease(2.0 * t) / 2.0,
            EasingKind::InOut => 1.0 - ease(2.0 - 2.0 * t) / 2.0,
        }
    }
}
