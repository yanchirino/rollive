use std::f32::consts::FRAC_PI_4;

use rollive_scene::{Easing, EasingFunction, EasingKind};

const FUNCTIONS: [EasingFunction; 10] = [
    EasingFunction::Quadratic,
    EasingFunction::Cubic,
    EasingFunction::Quartic,
    EasingFunction::Quintic,
    EasingFunction::Sine,
    EasingFunction::Circular,
    EasingFunction::Exponential,
    EasingFunction::Elastic,
    EasingFunction::Bounce,
    EasingFunction::Back,
];
const KINDS: [EasingKind; 4] = [
    EasingKind::None,
    EasingKind::In,
    EasingKind::Out,
    EasingKind::InOut,
];

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

fn eased(kind: EasingKind, function: EasingFunction, t: f32) -> f32 {
    Easing { kind, function }.apply(t)
}

#[test]
fn the_default_is_the_cubic_in_out_curve() {
    let easing = Easing::default();
    assert_eq!(easing, Easing::CUBIC_IN_OUT);
    for (t, expected) in [
        (0.0, 0.0),
        (0.25, 0.0625),
        (0.5, 0.5),
        (0.75, 0.9375),
        (1.0, 1.0),
    ] {
        assert!(close(easing.apply(t), expected));
    }
}

#[test]
fn every_curve_starts_at_zero_and_ends_at_one() {
    for function in FUNCTIONS {
        for kind in KINDS {
            assert!(
                close(eased(kind, function, 0.0), 0.0),
                "{kind:?} {function:?}"
            );
            assert!(
                close(eased(kind, function, 1.0), 1.0),
                "{kind:?} {function:?}"
            );
            assert!(close(eased(kind, function, -1.0), 0.0));
            assert!(close(eased(kind, function, 2.0), 1.0));
        }
    }
}

#[test]
fn out_mirrors_in_and_in_out_joins_both_halves() {
    for function in FUNCTIONS {
        for t in [0.1, 0.3, 0.6, 0.9] {
            let ease_in = eased(EasingKind::In, function, t);
            let ease_out = eased(EasingKind::Out, function, 1.0 - t);
            assert!(close(ease_out, 1.0 - ease_in), "{function:?} {t}");
        }
        assert!(close(eased(EasingKind::InOut, function, 0.5), 0.5));
        let half_in = eased(EasingKind::In, function, 0.4);
        assert!(close(
            eased(EasingKind::InOut, function, 0.2),
            half_in / 2.0
        ));
    }
}

#[test]
fn curves_follow_their_formulas() {
    assert!(close(
        eased(EasingKind::None, EasingFunction::Bounce, 0.3),
        0.3
    ));
    assert!(close(
        eased(EasingKind::In, EasingFunction::Quadratic, 0.5),
        0.25
    ));
    assert!(close(
        eased(EasingKind::In, EasingFunction::Quartic, 0.5),
        0.0625
    ));
    assert!(close(
        eased(EasingKind::In, EasingFunction::Quintic, 0.5),
        0.03125
    ));
    assert!(close(
        eased(EasingKind::Out, EasingFunction::Sine, 0.5),
        FRAC_PI_4.sin()
    ));
    assert!(close(
        eased(EasingKind::In, EasingFunction::Circular, 0.6),
        0.2
    ));
    assert!(close(
        eased(EasingKind::In, EasingFunction::Exponential, 0.5),
        0.03125
    ));
    assert!(close(
        eased(EasingKind::Out, EasingFunction::Bounce, 0.2),
        0.3025
    ));
    assert!(close(
        eased(EasingKind::Out, EasingFunction::Bounce, 0.5),
        0.718_75
    ));
    assert!(close(
        eased(EasingKind::Out, EasingFunction::Bounce, 0.8),
        0.912_244
    ));
    assert!(close(
        eased(EasingKind::Out, EasingFunction::Bounce, 0.95),
        0.973
    ));
    assert!(eased(EasingKind::In, EasingFunction::Back, 0.3) < 0.0);
    assert!(eased(EasingKind::Out, EasingFunction::Elastic, 0.2) > 1.0);
}
