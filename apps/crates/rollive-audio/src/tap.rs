use rollive_scene::FilterId;

/// Audio a monitor filter copied this tick, already scaled by its volume, and where it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tap<'a> {
    pub filter: FilterId,
    pub device: &'a str,
    pub stereo: &'a [f32],
}
