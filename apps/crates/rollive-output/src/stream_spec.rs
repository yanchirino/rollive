use ffmpeg_next::Rational;
use ffmpeg_next::codec::Parameters;

use crate::track::Track;

/// What a muxer needs to declare one stream; `Send`, unlike the encoder it comes from.
#[derive(Clone)]
pub struct StreamSpec {
    pub track: Track,
    pub parameters: Parameters,
    pub time_base: Rational,
    /// Track name written into the container when set.
    pub title: Option<String>,
}

pub(crate) fn has_video(specs: &[StreamSpec]) -> bool {
    specs.iter().any(|s| s.track == Track::Video)
}

impl std::fmt::Debug for StreamSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StreamSpec")
            .field("track", &self.track)
            .field("time_base", &self.time_base)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}
