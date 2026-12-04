use rollive_setup::ColorSettings;

/// The pictures an encoder reads: their size and the colour conversion behind their planes.
/// Encoders with equal keys read the same picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PictureKey {
    pub size: (u32, u32),
    pub color: ColorSettings,
}
