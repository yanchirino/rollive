use super::stinger_clip::StingerClip;

/// A running transition's stinger clip.
#[derive(Debug)]
pub enum StingerState {
    /// The transition is not a stinger.
    None,
    Playing(Box<StingerClip>),
    /// The file is missing or unreadable: the switch happens without an overlay.
    Unreadable,
}
