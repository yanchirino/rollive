use super::chosen_transition::ChosenTransition;

/// How far an automatic switch is after `elapsed_ms`; `None` once it is over and for a cut.
/// A stinger lasts `stinger_ms`, its clip's length, whatever duration was chosen.
#[allow(clippy::cast_precision_loss, reason = "transitions last seconds")]
pub fn progress(
    chosen: &ChosenTransition,
    stinger_ms: Option<u64>,
    elapsed_ms: u64,
) -> Option<f32> {
    if !chosen.kind.manual() && !chosen.kind.fixed() {
        return None;
    }
    let duration = if chosen.kind.fixed() {
        stinger_ms?
    } else {
        u64::from(chosen.duration_ms)
    };
    (elapsed_ms < duration).then_some(elapsed_ms as f32 / duration as f32)
}
