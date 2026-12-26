use rollive_output::LinkStatus;
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DestinationLink {
    pub id: Uuid,
    /// Whether it streams the vertical canvas, fixed until the stream stops.
    pub vertical: bool,
    #[serde(flatten)]
    pub link: LinkStatus,
}
