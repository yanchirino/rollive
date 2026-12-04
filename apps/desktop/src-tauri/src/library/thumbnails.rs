use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

pub const THUMBNAIL_WIDTH: u32 = 320;
const EXTENSION: &str = "png";

/// Cache file for a recording's thumbnail; changes whenever the recording file changes.
pub fn thumbnail_path(cache: &Path, recording: &str, modified_ms: i64) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    recording.hash(&mut hasher);
    modified_ms.hash(&mut hasher);
    cache.join(format!("{:016x}.{EXTENSION}", hasher.finish()))
}
