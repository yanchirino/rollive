use rollive_scene::{ExtensionConfig, FilterId};

/// A source's extension filters, in order.
pub type Chain = Vec<(FilterId, ExtensionConfig)>;
