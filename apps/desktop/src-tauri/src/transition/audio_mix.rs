use rollive_scene::{AudioFadeStyle, Easing, TransitionKind, lerp};

use super::curves::smoothstep;

/// The gains of the leaving and the incoming scene `t` into a transition; a stinger fades
/// around its `point`.
pub fn audio_mix(kind: &TransitionKind, t: f32, point: f32) -> (f32, f32) {
    match kind {
        TransitionKind::Cut => (0.0, 1.0),
        TransitionKind::Fade | TransitionKind::LumaWipe(_) | TransitionKind::Move(_) => {
            (1.0 - t, t)
        }
        TransitionKind::Swipe(_) | TransitionKind::Slide(_) => {
            let eased = Easing::CUBIC_IN_OUT.apply(t);
            (1.0 - eased, eased)
        }
        TransitionKind::FadeToColor(settings) => {
            let switch = settings.switch_fraction();
            (
                lerp(1.0 - t, 0.0, smoothstep(0.0, switch, t)),
                lerp(0.0, t, smoothstep(switch, 1.0, t)),
            )
        }
        TransitionKind::Stinger(settings) => match settings.audio_fade {
            AudioFadeStyle::CrossFade => (1.0 - t, t),
            AudioFadeStyle::FadeOutFadeIn => {
                let point = point.clamp(f32::EPSILON, 1.0 - f32::EPSILON);
                let fade = |t: f32, mul: f32| (t * mul).min(1.0);
                (
                    1.0 - fade(t, 1.0 / point),
                    1.0 - fade(1.0 - t, 1.0 / (1.0 - point)),
                )
            }
        },
    }
}
