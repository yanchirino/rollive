use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const MAX_AGE: Duration = Duration::from_secs(10);

/// Free space of the recordings folder, read again only when stale or for another folder.
#[derive(Debug, Default)]
pub struct DiskFreeCache {
    last: Option<(PathBuf, Instant, u64)>,
}

impl DiskFreeCache {
    pub fn free_bytes(&mut self, dir: &Path, now: Instant, read: impl FnOnce(&Path) -> u64) -> u64 {
        match &self.last {
            Some((cached, at, free))
                if cached == dir && now.saturating_duration_since(*at) < MAX_AGE =>
            {
                *free
            }
            _ => {
                let free = read(dir);
                self.last = Some((dir.to_path_buf(), now, free));
                free
            }
        }
    }
}
