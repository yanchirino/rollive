use super::transition_effect::TransitionEffect;

/// One transition's WGSL program; every program shares the full-screen pass and the colour
/// helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransitionShader {
    Fade,
    Swipe,
    Slide,
    FadeToColor,
    LumaWipe,
    StingerMatte,
}

macro_rules! program {
    ($file:literal) => {
        concat!(
            include_str!("shaders/fullscreen.wgsl"),
            include_str!("shaders/color.wgsl"),
            include_str!("shaders/transitions/common.wgsl"),
            include_str!(concat!("shaders/transitions/", $file))
        )
    };
}

impl TransitionShader {
    pub const fn source(self) -> &'static str {
        match self {
            Self::Fade => program!("fade.wgsl"),
            Self::Swipe => program!("swipe.wgsl"),
            Self::Slide => program!("slide.wgsl"),
            Self::FadeToColor => program!("fade_to_color.wgsl"),
            Self::LumaWipe => program!("luma_wipe.wgsl"),
            Self::StingerMatte => program!("stinger_matte.wgsl"),
        }
    }

    pub fn of(effect: &TransitionEffect) -> Self {
        match effect {
            TransitionEffect::Fade { .. } => Self::Fade,
            TransitionEffect::Swipe { .. } => Self::Swipe,
            TransitionEffect::Slide { .. } => Self::Slide,
            TransitionEffect::FadeToColor { .. } => Self::FadeToColor,
            TransitionEffect::LumaWipe { .. } => Self::LumaWipe,
            TransitionEffect::Matte { .. } => Self::StingerMatte,
        }
    }
}
