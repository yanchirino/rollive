use serde::{Deserialize, Serialize};

use crate::fade_to_color_settings::FadeToColorSettings;
use crate::luma_wipe_settings::LumaWipeSettings;
use crate::move_settings::MoveSettings;
use crate::slide_settings::SlideSettings;
use crate::stinger_settings::StingerSettings;
use crate::swipe_settings::SwipeSettings;

/// Each kind of transition with its own settings.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TransitionKind {
    Cut,
    #[default]
    Fade,
    Swipe(SwipeSettings),
    Slide(SlideSettings),
    Stinger(StingerSettings),
    FadeToColor(FadeToColorSettings),
    LumaWipe(LumaWipeSettings),
    Move(MoveSettings),
}

impl TransitionKind {
    /// Move and fade exist once in every setup and keep their kind.
    pub fn is_built_in(&self) -> bool {
        matches!(self, Self::Move(_) | Self::Fade)
    }

    /// Cut and stinger cannot be scrubbed by hand.
    pub fn manual(&self) -> bool {
        !matches!(self, Self::Cut | Self::Stinger(_))
    }

    /// The stinger's length decides the duration instead of the chosen one.
    pub fn fixed(&self) -> bool {
        matches!(self, Self::Stinger(_))
    }
}
