use std::fs;
use std::path::Path;

use image::ImageFormat;
use serde::{Deserialize, Serialize};

use crate::thumbnail_issue::ThumbnailIssue;

pub const MAX_BYTES: u32 = 2 * 1024 * 1024;
pub const MIN_WIDTH: u32 = 640;
pub const MIN_HEIGHT: u32 = 360;
/// How far from 16:9 an image may be, in percent, before YouTube would letterbox it.
const RATIO_TOLERANCE_PERCENT: u64 = 1;

/// An image file checked against YouTube's thumbnail limits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Thumbnail {
    pub width: u32,
    pub height: u32,
    pub bytes: u32,
    pub issue: Option<ThumbnailIssue>,
}

impl Thumbnail {
    pub fn check(path: &Path) -> Self {
        let Ok(data) = fs::read(path) else {
            return Self::unreadable(0);
        };
        let bytes = u32::try_from(data.len()).unwrap_or(u32::MAX);
        let Ok(format) = image::guess_format(&data) else {
            return Self::unreadable(bytes);
        };
        let Ok((width, height)) =
            image::ImageReader::with_format(std::io::Cursor::new(&data), format).into_dimensions()
        else {
            return Self::unreadable(bytes);
        };
        let issue = if mime(format).is_none() {
            Some(ThumbnailIssue::Format)
        } else if bytes > MAX_BYTES {
            Some(ThumbnailIssue::TooHeavy)
        } else if width < MIN_WIDTH || height < MIN_HEIGHT {
            Some(ThumbnailIssue::TooSmall)
        } else if !widescreen(width, height) {
            Some(ThumbnailIssue::NotWidescreen)
        } else {
            None
        };
        Self {
            width,
            height,
            bytes,
            issue,
        }
    }

    fn unreadable(bytes: u32) -> Self {
        Self {
            width: 0,
            height: 0,
            bytes,
            issue: Some(ThumbnailIssue::Unreadable),
        }
    }
}

/// The file's bytes and content type, once it passes every limit.
pub(crate) fn upload(path: &Path) -> Result<(Vec<u8>, &'static str), ThumbnailIssue> {
    if let Some(issue) = Thumbnail::check(path).issue {
        return Err(issue);
    }
    let data = fs::read(path).map_err(|_| ThumbnailIssue::Unreadable)?;
    let format = image::guess_format(&data).map_err(|_| ThumbnailIssue::Unreadable)?;
    let content_type = mime(format).ok_or(ThumbnailIssue::Format)?;
    Ok((data, content_type))
}

fn mime(format: ImageFormat) -> Option<&'static str> {
    match format {
        ImageFormat::Jpeg => Some("image/jpeg"),
        ImageFormat::Png => Some("image/png"),
        _ => None,
    }
}

fn widescreen(width: u32, height: u32) -> bool {
    let (wide, tall) = (u64::from(width) * 9, u64::from(height) * 16);
    wide.abs_diff(tall) * 100 <= wide * RATIO_TOLERANCE_PERCENT
}
