use crate::collection::{SceneCollection, move_in};
use crate::error::{Result, SceneError};
use crate::filter::Filter;
use crate::filter_id::FilterId;
use crate::filter_kind::FilterKind;
use crate::filter_preset::FilterPreset;
use crate::filter_type::FilterType;
use crate::source_id::SourceId;

impl SceneCollection {
    fn filters_mut(&mut self, id: SourceId) -> Result<&mut Vec<Filter>> {
        Ok(&mut self.source_mut(id)?.filters)
    }

    /// Appends a filter with neutral settings; returns its id.
    pub fn add_filter(&mut self, source: SourceId, kind: FilterType) -> Result<FilterId> {
        self.push_filter(source, FilterKind::neutral(kind))
    }

    pub fn push_filter(&mut self, source: SourceId, kind: FilterKind) -> Result<FilterId> {
        let filter = Filter::new(kind);
        let id = filter.id;
        self.filters_mut(source)?.push(filter);
        Ok(id)
    }

    pub fn apply_preset(&mut self, source: SourceId, preset: FilterPreset) -> Result<()> {
        let filters = self.filters_mut(source)?;
        filters.retain(|f| !f.kind.is_audio());
        filters.extend(preset.filters().into_iter().map(Filter::new));
        Ok(())
    }

    pub fn update_filter(&mut self, source: SourceId, filter: Filter) -> Result<()> {
        let slot = self
            .filters_mut(source)?
            .iter_mut()
            .find(|f| f.id == filter.id)
            .ok_or(SceneError::FilterNotFound)?;
        *slot = filter;
        Ok(())
    }

    pub fn remove_filter(&mut self, source: SourceId, filter: FilterId) -> Result<()> {
        let filters = self.filters_mut(source)?;
        let before = filters.len();
        filters.retain(|f| f.id != filter);
        if filters.len() == before {
            return Err(SceneError::FilterNotFound);
        }
        Ok(())
    }

    pub fn move_filter(&mut self, source: SourceId, from: usize, to: usize) -> Result<()> {
        move_in(self.filters_mut(source)?, from, to)
    }
}
