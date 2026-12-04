use rollive_scene::LumaImage;

macro_rules! wipe {
    ($stem:literal) => {
        include_bytes!(concat!("../../assets/luma_wipes/", $stem, ".png"))
    };
}

/// The bundled greyscale PNG behind each luma wipe.
pub fn luma_png(image: LumaImage) -> &'static [u8] {
    match image {
        LumaImage::BarndoorBotleft => wipe!("barndoor-botleft"),
        LumaImage::BarndoorH => wipe!("barndoor-h"),
        LumaImage::BarndoorTopleft => wipe!("barndoor-topleft"),
        LumaImage::BarndoorV => wipe!("barndoor-v"),
        LumaImage::BlindsH => wipe!("blinds-h"),
        LumaImage::BoxBotleft => wipe!("box-botleft"),
        LumaImage::BoxBotright => wipe!("box-botright"),
        LumaImage::BoxTopleft => wipe!("box-topleft"),
        LumaImage::BoxTopright => wipe!("box-topright"),
        LumaImage::Burst => wipe!("burst"),
        LumaImage::CheckerboardSmall => wipe!("checkerboard-small"),
        LumaImage::Circles => wipe!("circles"),
        LumaImage::Clock => wipe!("clock"),
        LumaImage::Cloud => wipe!("cloud"),
        LumaImage::Curtain => wipe!("curtain"),
        LumaImage::Fan => wipe!("fan"),
        LumaImage::Fractal => wipe!("fractal"),
        LumaImage::Iris => wipe!("iris"),
        LumaImage::LinearH => wipe!("linear-h"),
        LumaImage::LinearTopleft => wipe!("linear-topleft"),
        LumaImage::LinearTopright => wipe!("linear-topright"),
        LumaImage::LinearV => wipe!("linear-v"),
        LumaImage::ParallelZigzagH => wipe!("parallel-zigzag-h"),
        LumaImage::ParallelZigzagV => wipe!("parallel-zigzag-v"),
        LumaImage::Sinus9 => wipe!("sinus9"),
        LumaImage::Spiral => wipe!("spiral"),
        LumaImage::Square => wipe!("square"),
        LumaImage::Squares => wipe!("squares"),
        LumaImage::Stripes => wipe!("stripes"),
        LumaImage::StripsH => wipe!("strips-h"),
        LumaImage::StripsV => wipe!("strips-v"),
        LumaImage::Watercolor => wipe!("watercolor"),
        LumaImage::ZigzagH => wipe!("zigzag-h"),
        LumaImage::ZigzagV => wipe!("zigzag-v"),
    }
}
