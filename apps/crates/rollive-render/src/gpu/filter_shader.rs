/// One filter's WGSL program; every program shares the full-screen pass and the colour helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilterShader {
    ColorCorrection,
    ChromaKey,
    ColorKey,
    LumaKey,
    Lut,
    CropPad,
    Scale,
    Sharpen,
    ImageMask,
    Scroll,
    Deinterlace,
    HdrTonemap,
    SdrOnHdr,
}

macro_rules! program {
    ($($file:literal),+) => {
        concat!(
            include_str!("shaders/fullscreen.wgsl"),
            include_str!("shaders/pass.wgsl"),
            include_str!("shaders/color.wgsl"),
            $(include_str!(concat!("shaders/", $file))),+
        )
    };
}

impl FilterShader {
    pub const fn source(self) -> &'static str {
        match self {
            Self::ColorCorrection => program!("color_correction.wgsl"),
            Self::ChromaKey => program!("key_adjust.wgsl", "chroma_key.wgsl"),
            Self::ColorKey => program!("key_adjust.wgsl", "color_key.wgsl"),
            Self::LumaKey => program!("luma_key.wgsl"),
            Self::Lut => program!("lut.wgsl"),
            Self::CropPad => program!("crop_pad.wgsl"),
            Self::Scale => program!("scale_kernels.wgsl", "scale.wgsl"),
            Self::Sharpen => program!("sharpen.wgsl"),
            Self::ImageMask => program!("image_mask.wgsl"),
            Self::Scroll => program!("scroll.wgsl"),
            Self::Deinterlace => program!("deinterlace.wgsl"),
            Self::HdrTonemap => program!("hdr.wgsl", "hdr_tonemap.wgsl"),
            Self::SdrOnHdr => program!("sdr_on_hdr.wgsl"),
        }
    }
}
