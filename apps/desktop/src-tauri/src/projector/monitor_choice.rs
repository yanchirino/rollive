use rollive_setup::MonitorId;

/// The display a saved projector goes back to: the one with its name, else the one at its
/// position; `None` opens it in a window.
pub fn monitor_choice(saved: &MonitorId, available: &[MonitorId]) -> Option<usize> {
    available
        .iter()
        .position(|m| !saved.name.is_empty() && m.name == saved.name)
        .or_else(|| {
            available
                .iter()
                .position(|m| (m.x, m.y) == (saved.x, saved.y))
        })
}
