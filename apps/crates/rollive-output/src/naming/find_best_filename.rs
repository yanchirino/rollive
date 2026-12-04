use std::path::Path;

use super::numbered::numbered;
use crate::paths::{in_progress_path, with_extension};

const FIRST_COPY: u32 = 2;

/// `name`, or its first numbered copy, such that neither the finished file nor one still being
/// written exists in `dir`; nothing is ever overwritten.
pub fn find_best_filename(dir: &Path, name: &str, extension: &str, allow_spaces: bool) -> String {
    let taken = |candidate: &str| {
        with_extension(dir, candidate, extension).exists()
            || in_progress_path(dir, candidate, extension).exists()
    };
    if !taken(name) {
        return name.to_string();
    }
    (FIRST_COPY..=u32::MAX)
        .map(|n| numbered(name, n, allow_spaces))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| name.to_string())
}
