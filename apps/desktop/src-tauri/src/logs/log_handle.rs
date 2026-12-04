use std::path::{Path, PathBuf};

use rollive_setup::LogLevel;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Registry, fmt, reload};

use super::level_filter::level_filter;

const FILE_PREFIX: &str = "rollive.log";

/// Daily log files in `dir`; the level can change without restarting.
pub struct LogHandle {
    dir: PathBuf,
    reload: reload::Handle<LevelFilter, Registry>,
    _guard: WorkerGuard,
}

impl std::fmt::Debug for LogHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LogHandle")
            .field("dir", &self.dir)
            .finish_non_exhaustive()
    }
}

impl LogHandle {
    /// Installs the global subscriber; fails if one is already installed.
    pub fn init(
        dir: &Path,
        level: LogLevel,
    ) -> Result<Self, tracing_subscriber::util::TryInitError> {
        let (writer, guard) =
            tracing_appender::non_blocking(tracing_appender::rolling::daily(dir, FILE_PREFIX));
        let (filter, reload) = reload::Layer::new(level_filter(level));
        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().with_writer(writer).with_ansi(false))
            .try_init()?;
        Ok(Self {
            dir: dir.to_path_buf(),
            reload,
            _guard: guard,
        })
    }

    pub fn set_level(&self, level: LogLevel) {
        let _ = self.reload.modify(|filter| *filter = level_filter(level));
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}
