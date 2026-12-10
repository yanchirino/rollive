use serde::{Deserialize, Serialize};

use crate::clamp_to::clamp_to;

/// Where a media source reads from. Network inputs reconnect every `reconnect_delay_sec` while
/// down; `buffering_mb` is the read-ahead the demuxer may hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum MediaInput {
    LocalFile {
        path: String,
    },
    Network {
        url: String,
        /// Demuxer name; empty lets the input be probed.
        #[serde(default)]
        format: String,
        #[serde(default = "default_buffering_mb")]
        buffering_mb: u32,
        #[serde(default = "default_reconnect_delay_sec")]
        reconnect_delay_sec: u32,
        #[serde(default)]
        seekable: bool,
        /// Space-separated `key=value` demuxer and decoder options.
        #[serde(default)]
        ffmpeg_options: String,
    },
}

const BUFFERING_MB_RANGE: std::ops::RangeInclusive<u32> = 0..=16;
const RECONNECT_DELAY_SEC_RANGE: std::ops::RangeInclusive<u32> = 1..=60;
const DEFAULT_BUFFERING_MB: u32 = 2;
const DEFAULT_RECONNECT_DELAY_SEC: u32 = 10;

fn default_buffering_mb() -> u32 {
    DEFAULT_BUFFERING_MB
}

fn default_reconnect_delay_sec() -> u32 {
    DEFAULT_RECONNECT_DELAY_SEC
}

impl MediaInput {
    pub fn local(path: &str) -> Self {
        Self::LocalFile { path: path.into() }
    }

    /// A network input with the default buffer and reconnect delay.
    pub fn network(url: &str) -> Self {
        Self::Network {
            url: url.into(),
            format: String::new(),
            buffering_mb: DEFAULT_BUFFERING_MB,
            reconnect_delay_sec: DEFAULT_RECONNECT_DELAY_SEC,
            seekable: false,
            ffmpeg_options: String::new(),
        }
    }

    pub fn is_local(&self) -> bool {
        matches!(self, Self::LocalFile { .. })
    }

    /// A zero reconnect delay means the default one, like an unset value.
    pub(crate) fn sanitized(self) -> Self {
        match self {
            Self::Network {
                url,
                format,
                buffering_mb,
                reconnect_delay_sec,
                seekable,
                ffmpeg_options,
            } => Self::Network {
                url,
                format,
                buffering_mb: buffering_mb.min(*BUFFERING_MB_RANGE.end()),
                reconnect_delay_sec: if reconnect_delay_sec == 0 {
                    DEFAULT_RECONNECT_DELAY_SEC
                } else {
                    clamp_to(reconnect_delay_sec, &RECONNECT_DELAY_SEC_RANGE)
                },
                seekable,
                ffmpeg_options,
            },
            local @ Self::LocalFile { .. } => local,
        }
    }
}

impl Default for MediaInput {
    fn default() -> Self {
        Self::local("")
    }
}
