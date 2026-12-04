use rollive_render::TransitionEffect;
use rollive_scene::{Easing, MatteLayout, SourceId, TransitionKind};

use super::curves::smoothstep;
use super::transition_frame::TransitionFrame;

const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const RIGHT_HALF: [f32; 4] = [0.5, 0.0, 0.5, 1.0];
const BOTTOM_HALF: [f32; 4] = [0.0, 0.5, 1.0, 0.5];

/// The textures a stinger draws from: its own clip and, for a separate matte file, the matte's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StingerTextures {
    pub clip: SourceId,
    pub matte: SourceId,
}

/// The GPU pass for `frame`; `None` for a cut and for a stinger without a matte, which show
/// one scene at a time, and for a move, which draws its items straight onto the program.
pub fn effect(frame: &TransitionFrame, textures: StingerTextures) -> Option<TransitionEffect> {
    let t = frame.t;
    let scale = |(x, y): (f32, f32), by: f32| (x * by, y * by);
    match &frame.kind {
        TransitionKind::Cut | TransitionKind::Move(_) => None,
        TransitionKind::Fade => Some(TransitionEffect::Fade { t }),
        TransitionKind::Swipe(settings) => {
            let eased = Easing::CUBIC_IN_OUT.apply(t);
            let (dir, by) = if settings.swipe_in {
                (scale(settings.direction.vector(), -1.0), 1.0 - eased)
            } else {
                (settings.direction.vector(), eased)
            };
            Some(TransitionEffect::Swipe {
                offset: scale(dir, by),
                incoming_on_top: settings.swipe_in,
            })
        }
        TransitionKind::Slide(settings) => {
            let eased = Easing::CUBIC_IN_OUT.apply(t);
            let dir = settings.direction.vector();
            Some(TransitionEffect::Slide {
                outgoing: scale(dir, eased),
                incoming: scale(dir, 1.0 - eased),
            })
        }
        TransitionKind::FadeToColor(settings) => {
            let switch = settings.switch_fraction();
            let incoming = t >= switch;
            let amount = if incoming {
                1.0 - smoothstep(switch, 1.0, t)
            } else {
                smoothstep(0.0, switch, t)
            };
            Some(TransitionEffect::FadeToColor {
                rgba: settings.rgba,
                amount,
                incoming,
            })
        }
        TransitionKind::LumaWipe(settings) => Some(TransitionEffect::LumaWipe {
            image: settings.image,
            progress: t,
            softness: settings.softness,
            invert: settings.invert,
        }),
        TransitionKind::Stinger(settings) => {
            let matte = settings.matte.as_ref()?;
            let (source, region) = match matte.layout {
                MatteLayout::Horizontal => (textures.clip, RIGHT_HALF),
                MatteLayout::Vertical => (textures.clip, BOTTOM_HALF),
                MatteLayout::SeparateFile => (textures.matte, WHOLE),
                MatteLayout::Mask => (textures.clip, WHOLE),
            };
            Some(TransitionEffect::Matte {
                matte: source,
                region,
                invert: matte.invert,
            })
        }
    }
}
