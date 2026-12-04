use serde::{Deserialize, Serialize};

use crate::deinterlace::Deinterlace;
use crate::extension_config::ExtensionConfig;
use crate::filter::Filter;
use crate::filter_id::FilterId;
use crate::filter_kind::FilterKind;
use crate::source_id::SourceId;
use crate::source_kind::SourceKind;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Source {
    pub id: SourceId,
    pub name: String,
    pub kind: SourceKind,
    /// Applied top to bottom before the source is composed.
    #[serde(default)]
    pub filters: Vec<Filter>,
    /// Only frame-delivering video sources use it; it runs before the filters.
    #[serde(default)]
    pub deinterlace: Deinterlace,
}

impl Source {
    pub fn new(name: &str, kind: SourceKind) -> Self {
        Self {
            id: SourceId::new(),
            name: name.into(),
            kind,
            filters: Vec::new(),
            deinterlace: Deinterlace::default(),
        }
    }

    /// How long its enabled async delays hold this source's frames and audio back.
    pub fn async_delay_ms(&self) -> u32 {
        self.filters
            .iter()
            .filter(|f| f.enabled)
            .map(|f| match f.kind {
                FilterKind::AsyncDelay { ms } => ms,
                _ => 0,
            })
            .fold(0, u32::saturating_add)
    }

    /// The enabled extension filters, in the order they run.
    pub fn extension_filters(&self) -> Vec<(FilterId, ExtensionConfig)> {
        self.filters
            .iter()
            .filter(|f| f.enabled)
            .filter_map(|f| match &f.kind {
                FilterKind::Extension(config) => Some((f.id, config.clone())),
                _ => None,
            })
            .collect()
    }
}
