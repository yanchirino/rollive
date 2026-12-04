use std::env;
use std::path::{Path, PathBuf};

#[cfg(windows)]
const BINARY: &str = "cloudflared.exe";
#[cfg(not(windows))]
const BINARY: &str = "cloudflared";

/// The `cloudflared` bundled in one of `bundled` (resources, then the app binary's folder),
/// else one on `PATH`.
pub fn find_cloudflared(bundled: &[&Path], path: Option<&std::ffi::OsStr>) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = bundled.iter().map(|dir| dir.join(BINARY)).collect();
    if let Some(path) = path {
        candidates.extend(env::split_paths(path).map(|dir| dir.join(BINARY)));
    }
    candidates.into_iter().find(|candidate| candidate.is_file())
}
