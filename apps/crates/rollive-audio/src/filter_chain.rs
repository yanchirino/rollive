use rollive_scene::{Filter, FilterId, FilterKind};

use crate::audio_filter::{AudioFilter, Sidechains};
use crate::tap::Tap;

/// A source's enabled audio filters in order; a filter keeps its state until its settings change.
#[derive(Debug, Default)]
pub struct FilterChain {
    filters: Vec<(FilterId, FilterKind, AudioFilter)>,
}

impl FilterChain {
    pub fn sync(&mut self, filters: &[Filter], rate: u32) {
        let mut previous = std::mem::take(&mut self.filters);
        self.filters = filters
            .iter()
            .filter(|f| f.enabled)
            .filter_map(|f| {
                let kept = previous
                    .iter()
                    .position(|(_, kind, _)| *kind == f.kind)
                    .map(|index| previous.remove(index).2);
                kept.or_else(|| AudioFilter::new(&f.kind, rate))
                    .map(|p| (f.id, f.kind.clone(), p))
            })
            .collect();
    }

    pub fn process(&mut self, stereo: &mut [f32], sidechains: Sidechains) {
        for (_, _, filter) in &mut self.filters {
            filter.process(stereo, sidechains);
        }
    }

    /// Each enabled monitor filter's copy from the last [`Self::process`].
    pub fn taps(&self) -> impl Iterator<Item = Tap<'_>> {
        self.filters.iter().filter_map(|(id, kind, filter)| {
            let FilterKind::Monitor { device, .. } = kind else {
                return None;
            };
            Some(Tap {
                filter: *id,
                device,
                stereo: filter.tap()?,
            })
        })
    }

    pub fn len(&self) -> usize {
        self.filters.len()
    }

    pub fn is_empty(&self) -> bool {
        self.filters.is_empty()
    }
}
