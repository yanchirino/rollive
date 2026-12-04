/// What a written track carries, which decides its handler and media header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    Video,
    Audio,
    Chapters,
}

impl TrackKind {
    pub const fn handler(self) -> &'static [u8; 4] {
        match self {
            Self::Video => b"vide",
            Self::Audio => b"soun",
            Self::Chapters => b"text",
        }
    }

    pub const fn default_name(self) -> &'static str {
        match self {
            Self::Video => "VideoHandler",
            Self::Audio => "SoundHandler",
            Self::Chapters => "ChapterHandler",
        }
    }
}
