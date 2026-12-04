use std::collections::HashMap;
use std::time::Duration;

use rollive_media::Frame;
use rollive_scene::{ExtensionConfig, SourceId};

use super::chain::Chain;
use crate::runtime::LoadedExtension;

/// What the extension stage works on for one render tick: the enabled extensions, every
/// source's filter chain, the extension sources shown and the pictures waiting for filters.
#[derive(Debug, Default)]
pub struct ExtJob {
    pub extensions: HashMap<String, LoadedExtension>,
    pub chains: HashMap<SourceId, Chain>,
    pub sources: Vec<(SourceId, ExtensionConfig)>,
    pub uploads: Vec<(SourceId, Frame)>,
    pub now: Duration,
}

impl ExtJob {
    /// Takes `newer`'s state; a picture of `self` survives only when `newer` has none for its
    /// source.
    pub(crate) fn absorb(&mut self, newer: Self) {
        self.uploads
            .retain(|(id, _)| !newer.uploads.iter().any(|(newer_id, _)| newer_id == id));
        self.uploads.extend(newer.uploads);
        self.extensions = newer.extensions;
        self.chains = newer.chains;
        self.sources = newer.sources;
        self.now = newer.now;
    }
}
