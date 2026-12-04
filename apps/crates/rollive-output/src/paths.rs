use std::path::{Path, PathBuf};

/// Marks a file still being written (playable fragments, safe to recover) before its extension.
pub(crate) const IN_PROGRESS_MARK: &str = ".recording";
const EXTENSION_SEPARATOR: char = '.';

pub fn with_extension(dir: &Path, name: &str, extension: &str) -> PathBuf {
    dir.join(format!("{name}{EXTENSION_SEPARATOR}{extension}"))
}

pub fn in_progress_path(dir: &Path, name: &str, extension: &str) -> PathBuf {
    dir.join(format!(
        "{name}{IN_PROGRESS_MARK}{EXTENSION_SEPARATOR}{extension}"
    ))
}

/// Whether `path` names a file still being written.
pub fn is_in_progress(path: &Path) -> bool {
    path.file_stem()
        .and_then(|s| s.to_str())
        .is_some_and(|stem| stem.ends_with(IN_PROGRESS_MARK))
}

/// Final file for an in-progress one: `x.recording.mov` → `x.mov`.
pub fn final_path(in_progress: &Path) -> PathBuf {
    let stem = in_progress
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let stem = stem.strip_suffix(IN_PROGRESS_MARK).unwrap_or(stem);
    match in_progress.extension().and_then(|e| e.to_str()) {
        Some(extension) => {
            in_progress.with_file_name(format!("{stem}{EXTENSION_SEPARATOR}{extension}"))
        }
        None => in_progress.with_file_name(stem),
    }
}
