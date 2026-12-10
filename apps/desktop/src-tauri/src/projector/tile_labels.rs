use rollive_setup::MultiviewTile;
use serde::Deserialize;

/// The names the multiview prints under the preview and program cells, in the interface language.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, schemars::JsonSchema)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TileLabels {
    pub preview: String,
    pub program: String,
}

impl TileLabels {
    pub fn of(&self, tile: MultiviewTile) -> Option<&str> {
        let label = match tile {
            MultiviewTile::Preview => &self.preview,
            MultiviewTile::Program => &self.program,
            MultiviewTile::Scene { .. } => return None,
        };
        (!label.is_empty()).then_some(label.as_str())
    }
}
