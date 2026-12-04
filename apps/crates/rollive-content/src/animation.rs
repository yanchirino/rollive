use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use image::AnimationDecoder;
use image::codecs::gif::GifDecoder;
use rollive_media::Frame;

use crate::error::ContentError;
use crate::image_file::load_image;

const GIF_EXTENSION: &str = "gif";
/// Browsers hold frames that claim no delay for this long, and so does playback here.
const MIN_DELAY_MS: u32 = 10;

/// An image's pictures with how long each shows; still images have one that never changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Animation {
    pub frames: Vec<(Frame, u32)>,
}

impl Animation {
    /// Decodes every frame of an animated GIF, or the one picture of any other image.
    pub fn load(path: &Path) -> Result<Self, ContentError> {
        let is_gif = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case(GIF_EXTENSION));
        if !is_gif {
            return Ok(Self {
                frames: vec![(load_image(path)?, 0)],
            });
        }
        let decoder = GifDecoder::new(BufReader::new(File::open(path)?))?;
        let frames = decoder
            .into_frames()
            .collect_frames()?
            .into_iter()
            .map(|frame| {
                let (numerator, denominator) = frame.delay().numer_denom_ms();
                let delay = (numerator / denominator.max(1)).max(MIN_DELAY_MS);
                let buffer = frame.into_buffer();
                let picture = Frame {
                    width: buffer.width(),
                    height: buffer.height(),
                    rgba: buffer.into_raw(),
                };
                (picture, delay)
            })
            .collect::<Vec<_>>();
        if frames.is_empty() {
            return Ok(Self {
                frames: vec![(load_image(path)?, 0)],
            });
        }
        Ok(Self { frames })
    }

    pub fn is_animated(&self) -> bool {
        self.frames.len() > 1
    }

    /// The frame showing `ms` after the animation started, looping forever.
    pub fn frame_at(&self, ms: u64) -> usize {
        let total: u64 = self.frames.iter().map(|(_, d)| u64::from(*d)).sum();
        if total == 0 {
            return 0;
        }
        let mut at = ms % total;
        for (index, (_, delay)) in self.frames.iter().enumerate() {
            if at < u64::from(*delay) {
                return index;
            }
            at -= u64::from(*delay);
        }
        0
    }
}
