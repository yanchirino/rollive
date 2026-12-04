use rollive_scene::{LumaImage, SourceId};

/// One frame of a two-scene transition, its curves already applied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TransitionEffect {
    Fade {
        t: f32,
    },
    /// The leaving picture moved by `offset`; with `incoming_on_top` the roles swap so the
    /// incoming one moves in over the leaving one.
    Swipe {
        offset: (f32, f32),
        incoming_on_top: bool,
    },
    /// Both pictures moved: the leaving one out by `outgoing`, the incoming one still
    /// `incoming` away from its place.
    Slide {
        outgoing: (f32, f32),
        incoming: (f32, f32),
    },
    /// `amount` of the packed `0xRRGGBBAA` colour over the leaving scene, or over the incoming
    /// one once past the switch point.
    FadeToColor {
        rgba: u32,
        amount: f32,
        incoming: bool,
    },
    LumaWipe {
        image: LumaImage,
        progress: f32,
        softness: f32,
        invert: bool,
    },
    /// The scenes blended by the brightness of `matte`'s texture inside `region`, given as
    /// offset and size in texture coordinates.
    Matte {
        matte: SourceId,
        region: [f32; 4],
        invert: bool,
    },
}
