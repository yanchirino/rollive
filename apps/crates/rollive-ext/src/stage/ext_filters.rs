use std::collections::{HashMap, HashSet};
use std::time::Duration;

use rollive_media::Frame;
use rollive_scene::{FilterId, SourceId};

use super::chain::Chain;
use super::lookup::Lookup;
use super::raw_frame::RawFrame;
use super::runner::Runner;

/// Runs extension filters on sources' pixels before upload. The unfiltered picture is kept so a
/// still source shows a changed chain without waiting for a new frame.
#[derive(Debug, Default)]
pub struct ExtFilters {
    runners: HashMap<FilterId, Runner>,
    raw: HashMap<SourceId, RawFrame>,
}

impl ExtFilters {
    /// `frame` after `chain`; a filter that is missing or fails passes the picture through.
    pub fn process(
        &mut self,
        source: SourceId,
        chain: Chain,
        frame: Frame,
        lookup: Lookup,
        now: Duration,
    ) -> Frame {
        if chain.is_empty() {
            self.raw.remove(&source);
            return frame;
        }
        let filtered = self.run(&chain, &frame, lookup, now);
        self.raw.insert(source, RawFrame { frame, chain });
        filtered
    }

    /// Pictures to upload again because their source's chain is no longer the one they went
    /// through; `chains` lists every source that has extension filters now.
    pub fn refresh(
        &mut self,
        chains: &HashMap<SourceId, Chain>,
        lookup: Lookup,
        now: Duration,
    ) -> Vec<(SourceId, Frame)> {
        let alive: HashSet<FilterId> = chains.values().flatten().map(|(id, _)| *id).collect();
        self.runners.retain(|id, _| alive.contains(id));
        let stale: Vec<SourceId> = self
            .raw
            .iter()
            .filter(|(id, raw)| chains.get(id) != Some(&raw.chain))
            .map(|(id, _)| *id)
            .collect();
        stale
            .into_iter()
            .filter_map(|id| {
                let raw = self.raw.remove(&id)?;
                let chain = chains.get(&id).cloned().unwrap_or_default();
                Some((id, self.process(id, chain, raw.frame, lookup, now)))
            })
            .collect()
    }

    fn run(&mut self, chain: &Chain, frame: &Frame, lookup: Lookup, now: Duration) -> Frame {
        let mut current: Option<Frame> = None;
        for (id, config) in chain {
            let Some(extension) = lookup(&config.extension) else {
                continue;
            };
            let input = current.as_ref().unwrap_or(frame);
            let runner = self.runners.entry(*id).or_default();
            if let Some(out) = runner.run(&extension, |i| i.filter(&config.properties, input, now))
            {
                current = Some(out);
            }
        }
        current.unwrap_or_else(|| frame.clone())
    }
}
